//! Conservative cleanup of omitted RPC-created fields without claiming user data.
use super::{
    LinkedFieldSet, LinkedFieldTarget, FIELD_KPRPC_CONFIG, FIELD_RPC_OWNED_FIELDS, RESERVED_FIELDS,
};
use crate::crypto::primitives::sha256_bytes;
use keepass::db::{EntryMut, EntryRef, Value};
use serde::{Deserialize, Serialize};
#[cfg(desktop)]
use std::collections::BTreeMap;
use std::collections::HashSet;
use zeroize::{Zeroize, Zeroizing};

const MAX_MANIFEST_BYTES: usize = 262_144;
const MAX_OWNED_FIELDS: usize = 1024;
const MAX_NAME_BYTES: usize = 4096;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct OwnedField {
    name: String,
    hash: [u8; 32],
    protected: bool,
}
impl Drop for OwnedField {
    fn drop(&mut self) {
        self.hash.zeroize();
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u8,
    fields: Vec<OwnedField>,
}

enum ManifestWrite {
    #[cfg(desktop)]
    Keep,
    Clear,
    Set(Zeroizing<String>),
}

#[cfg(desktop)]
pub(super) struct RpcFieldPlan {
    remove: Vec<String>,
    fields: Vec<(String, String)>,
    manifest: ManifestWrite,
}

fn cleanup_eligible(name: &str) -> bool {
    let key = name.trim();
    !key.is_empty()
        && name.len() <= MAX_NAME_BYTES
        && !name.contains('\0')
        && !RESERVED_FIELDS.contains(&key)
        && key != FIELD_KPRPC_CONFIG
        && !key.starts_with("SecPivot.")
        && !super::otp_fields::is_otp_secret_field(key)
        && !matches!(
            key,
            "HmacOtp-Counter" | "TimeOtp-Length" | "TimeOtp-Period" | "TimeOtp-Algorithm"
        )
}

fn linked_field_used(links: Option<&LinkedFieldSet>, name: &str) -> bool {
    links.is_some_and(|links| {
        links.links.iter().any(|link| {
            link.name == name
                || match &link.target {
                    LinkedFieldTarget::Field { name: target } => target == name,
                    LinkedFieldTarget::BitwardenFullName { fields } => {
                        fields.iter().any(|field| field == name)
                    }
                }
        })
    })
}

fn read_manifest(entry: Option<&EntryRef<'_>>) -> Result<Manifest, ()> {
    let Some(value) = entry.and_then(|entry| entry.fields.get(FIELD_RPC_OWNED_FIELDS)) else {
        return Ok(Manifest {
            version: 1,
            fields: Vec::new(),
        });
    };
    // Unknown/foreign/unprotected metadata never grants ownership or gets replaced.
    if !value.is_protected() || value.get().len() > MAX_MANIFEST_BYTES {
        return Err(());
    }
    let manifest: Manifest = serde_json::from_str(value.get()).map_err(|_| ())?;
    if manifest.version != 1 || manifest.fields.len() > MAX_OWNED_FIELDS {
        return Err(());
    }
    let mut names = HashSet::new();
    if manifest
        .fields
        .iter()
        .any(|field| !cleanup_eligible(&field.name) || !names.insert(&field.name))
    {
        return Err(());
    }
    drop(names);
    Ok(manifest)
}

fn matches_owned(entry: &EntryRef<'_>, owned: &OwnedField) -> bool {
    entry.fields.get(&owned.name).is_some_and(|value| {
        if value.is_protected() != owned.protected {
            return false;
        }
        let mut hash = sha256_bytes(value.get().as_bytes());
        let matches = hash == owned.hash;
        hash.zeroize();
        matches
    })
}

/// Plan before entry creation/tracking so serialization failure cannot partly replay.
#[cfg(desktop)]
pub(super) fn prepare(
    entry: Option<&EntryRef<'_>>,
    fields: Vec<(String, String)>,
    links: Option<&LinkedFieldSet>,
) -> Result<RpcFieldPlan, String> {
    let Ok(previous) = read_manifest(entry) else {
        return Ok(RpcFieldPlan {
            remove: Vec::new(),
            fields,
            manifest: ManifestWrite::Keep,
        });
    };
    let incoming: BTreeMap<_, _> = fields
        .iter()
        .map(|(name, value)| (name.as_str(), value))
        .collect();
    let mut remove = Vec::new();
    if let Some(entry) = entry {
        for owned in &previous.fields {
            if !incoming.contains_key(owned.name.as_str())
                && !linked_field_used(links, &owned.name)
                && matches_owned(entry, owned)
            {
                remove.push(owned.name.clone());
            }
        }
    }
    let mut owned = Vec::new();
    for (name, value) in incoming {
        if !cleanup_eligible(name) || linked_field_used(links, name) {
            continue;
        }
        let created = entry.is_none_or(|entry| !entry.fields.contains_key(name));
        let retained = entry.is_some_and(|entry| {
            previous
                .fields
                .iter()
                .any(|old| old.name == name && matches_owned(entry, old))
        });
        // An explicit replacement keeps existing RPC write semantics, but never
        // adopts a pre-existing user field or a field modified outside RPC.
        if created || retained {
            owned.push(OwnedField {
                name: name.to_owned(),
                hash: sha256_bytes(value.as_bytes()),
                protected: false,
            });
        }
    }
    let manifest = encode_manifest(owned)?;
    Ok(RpcFieldPlan {
        remove,
        fields,
        manifest,
    })
}

#[cfg(desktop)]
pub(super) fn apply(
    entry: &mut EntryMut<'_>,
    plan: RpcFieldPlan,
    links: &mut Option<LinkedFieldSet>,
) {
    for name in plan.remove {
        entry.fields.remove(&name);
    }
    for (name, value) in plan.fields {
        if let Some(links) = links.as_mut() {
            links.links.retain(|link| link.name != name);
        }
        entry.set(name, Value::unprotected(value));
    }
    apply_manifest(entry, plan.manifest);
}

fn apply_manifest(entry: &mut EntryMut<'_>, manifest: ManifestWrite) {
    match manifest {
        #[cfg(desktop)]
        ManifestWrite::Keep => {}
        ManifestWrite::Clear => {
            entry.fields.remove(FIELD_RPC_OWNED_FIELDS);
        }
        ManifestWrite::Set(mut encoded) => entry.set(
            FIELD_RPC_OWNED_FIELDS,
            Value::protected(std::mem::take(&mut *encoded)),
        ),
    }
}

fn encode_manifest(fields: Vec<OwnedField>) -> Result<ManifestWrite, String> {
    if fields.is_empty() || fields.len() > MAX_OWNED_FIELDS {
        return Ok(ManifestWrite::Clear);
    }
    let encoded = Zeroizing::new(
        serde_json::to_string(&Manifest { version: 1, fields })
            .map_err(|_| "RPC 字段归属记录无效；未修改任何内容".to_owned())?,
    );
    Ok(if encoded.len() > MAX_MANIFEST_BYTES {
        ManifestWrite::Clear
    } else {
        ManifestWrite::Set(encoded)
    })
}

/// Retire ownership inside the caller's existing user-edit transaction.
/// This also prevents value/protection A-to-B-to-A from re-adopting a user field.
pub(super) fn forget_changed(entry: &mut EntryMut<'_>) {
    let Ok(mut manifest) = read_manifest(Some(&entry.as_ref())) else {
        return;
    };
    let previous = manifest.fields.len();
    let links = super::linked_fields::read(&entry.as_ref()).ok().flatten();
    manifest.fields.retain(|owned| {
        matches_owned(&entry.as_ref(), owned) && !linked_field_used(links.as_ref(), &owned.name)
    });
    if manifest.fields.len() == previous {
        return;
    }
    // A recognized record that cannot be rewritten loses all claims safely.
    apply_manifest(
        entry,
        encode_manifest(manifest.fields).unwrap_or(ManifestWrite::Clear),
    );
}
