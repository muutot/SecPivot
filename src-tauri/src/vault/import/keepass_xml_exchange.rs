//! Entry-only PlainXml extensions preserve native kinds without changing XML export.
use super::{decode, flag, id, read_tree, source_text, write_node, Node, INVALID, MAX_BYTES};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use keepass::db::{AttachmentId, CustomDataValue, Database, EntryId, EntryMut, EntryRef, Value};
use std::collections::HashMap;
use uuid::Uuid;
use zeroize::Zeroizing;

struct Annotations {
    kinds: HashMap<String, &'static str>,
    binaries: HashMap<String, bool>,
    history: Vec<Annotations>,
}

fn annotations(
    entry: &EntryRef<'_>,
    depth: usize,
    count: &mut usize,
) -> Result<Annotations, String> {
    *count += 1;
    if depth > 60 || *count > 20480 {
        return Err("条目交换历史超限".into());
    }
    let kinds = entry
        .custom_data
        .iter()
        .filter_map(|(key, item)| match &item.value {
            Some(CustomDataValue::String(_)) => None,
            Some(CustomDataValue::Binary(_)) => Some((key.clone(), "Binary")),
            None => Some((key.clone(), "None")),
        })
        .collect();
    let binaries = entry
        .attachments_named()
        .map(|(name, attachment)| (name.to_owned(), attachment.data.is_protected()))
        .collect();
    let mut history = Vec::new();
    for index in 0..entry.history.as_ref().map_or(0, |h| h.get_entries().len()) {
        let old = entry.historical(index).ok_or(INVALID)?;
        history.push(annotations(&old, depth + 1, count)?);
    }
    Ok(Annotations {
        kinds,
        binaries,
        history,
    })
}

fn annotate_entry(
    node: &mut Node,
    annotations: &Annotations,
    owner: Uuid,
    historical: bool,
) -> Result<(), String> {
    // Historical versions belong to their current owner in official exchange.
    // Stored legacy history UUIDs never become independent pasted identities.
    node.put("UUID", STANDARD.encode(owner.as_bytes()));
    if let Some(data) = node.one_mut("CustomData") {
        for item in &mut data.children {
            let key = item.required("Key")?.leaf()?;
            if let Some(kind) = annotations.kinds.get(key) {
                item.attrs
                    .insert("SecPivotType".into(), Zeroizing::new((*kind).into()));
            }
        }
    }
    for binary in node.children.iter_mut().filter(|n| n.name == "Binary") {
        let key = binary.required("Key")?.leaf()?;
        let protected = *annotations.binaries.get(key).ok_or(INVALID)?;
        binary.one_mut("Value").ok_or(INVALID)?.attrs.insert(
            "SecPivotProtected".into(),
            Zeroizing::new(if protected { "True" } else { "False" }.into()),
        );
    }
    let old = node.one_mut("History");
    let count = old.as_ref().map_or(0, |h| h.children.len());
    if count != annotations.history.len() {
        return Err(INVALID.into());
    }
    if let Some(old) = old {
        // Official KeePass has one history context. Nested native history is
        // carried as a distinct extension node that its reader can skip.
        if historical && !old.children.is_empty() {
            old.name = "SecPivotHistory".into();
        }
        for (node, annotations) in old.children.iter_mut().zip(&annotations.history) {
            annotate_entry(node, annotations, owner, true)?;
        }
    }
    Ok(())
}

/// Use the complete existing serializer, retaining only selected entry resources.
/// Fresh default metadata prevents unrelated database metadata entering a copy.
pub(crate) fn build_entries_exchange_document(
    db: &Database,
    ids: &[EntryId],
) -> Result<Vec<u8>, String> {
    if ids.is_empty()
        || ids.len() > 4096
        || ids.iter().collect::<std::collections::HashSet<_>>().len() != ids.len()
    {
        return Err("条目交换选择为空、重复或超限".into());
    }
    let mut subset = db
        .clone_export_subset(None, Some(ids), false)
        .map_err(|_| "条目交换选择或资源无效")?;
    let mut shapes = HashMap::new();
    let mut count = 0;
    for entry in subset.root().entries() {
        shapes.insert(entry.id().uuid(), annotations(&entry, 0, &mut count)?);
    }
    let defaults = Database::new();
    subset.meta = defaults.meta;
    subset.config = defaults.config;
    let document = Zeroizing::new(
        subset
            .export_subset_plain_xml()
            .map_err(|_| "条目交换 XML 序列化失败")?,
    );
    let text = source_text(&document)?;
    let mut tree = read_tree(&text, false)?;
    let group = tree
        .one_mut("Root")
        .ok_or(INVALID)?
        .one_mut("Group")
        .ok_or(INVALID)?;
    let mut entries = HashMap::new();
    let mut children = Vec::new();
    for mut child in std::mem::take(&mut group.children) {
        if child.name == "Entry" {
            let uuid = id(child.required("UUID")?.leaf()?)?;
            annotate_entry(&mut child, shapes.get(&uuid).ok_or(INVALID)?, uuid, false)?;
            if entries.insert(uuid, child).is_some() {
                return Err(INVALID.into());
            }
        } else {
            children.push(child);
        }
    }
    // KeePass writes the supplied selection order, rather than database order.
    for id in ids {
        children.push(entries.remove(&id.uuid()).ok_or(INVALID)?);
    }
    if !entries.is_empty() {
        return Err(INVALID.into());
    }
    group.children = children;
    let mut output = Zeroizing::new(Vec::new());
    write_node(&tree, &mut quick_xml::Writer::new(&mut output))?;
    if output.len() > MAX_BYTES {
        return Err("剪贴板数据过大".into());
    }
    Ok(std::mem::take(&mut *output))
}

enum NativeKind {
    Binary(Zeroizing<Vec<u8>>),
    None,
}

pub(super) struct NativeExtensions {
    kinds: HashMap<String, NativeKind>,
    binaries: HashMap<String, bool>,
    history: Vec<NativeExtensions>,
}

pub(super) fn restore_nested_history_names(node: &mut Node, parent: &str) -> Result<(), String> {
    if node.one("History").is_some() && node.one("SecPivotHistory").is_some() {
        return Err(INVALID.into());
    }
    if node.name == "SecPivotHistory" {
        if parent != "Entry" {
            return Err(INVALID.into());
        }
        node.name = "History".into();
    }
    let name = node.name.clone();
    for child in &mut node.children {
        restore_nested_history_names(child, &name)?;
    }
    Ok(())
}

fn read_entry(node: &Node, remaining: &mut usize) -> Result<NativeExtensions, String> {
    let mut kinds = HashMap::new();
    if let Some(data) = node.one("CustomData") {
        for item in &data.children {
            if let Some(kind) = item.attrs.get("SecPivotType") {
                let key = item.required("Key")?.leaf()?.to_owned();
                let text = item.required("Value")?.leaf()?;
                let value = match kind.as_str() {
                    "Binary" => {
                        let bytes = decode(text)?;
                        *remaining = remaining.checked_sub(bytes.len()).ok_or(INVALID)?;
                        NativeKind::Binary(bytes)
                    }
                    "None" if text.is_empty() => NativeKind::None,
                    _ => return Err(INVALID.into()),
                };
                if kinds.insert(key, value).is_some() {
                    return Err(INVALID.into());
                }
            }
        }
    }
    let mut binaries = HashMap::new();
    for binary in node.children.iter().filter(|n| n.name == "Binary") {
        let key = binary.required("Key")?.leaf()?.to_owned();
        let value = binary.required("Value")?;
        let protected = if value.attrs.contains_key("SecPivotProtected") {
            flag(value.attrs.get("SecPivotProtected"))?
        } else {
            true
        };
        if binaries.insert(key, protected).is_some() {
            return Err(INVALID.into());
        }
    }
    let mut history = Vec::new();
    if let Some(old) = node.one("History") {
        for entry in &old.children {
            if entry.name != "Entry" {
                return Err(INVALID.into());
            }
            history.push(read_entry(entry, remaining)?);
        }
    }
    Ok(NativeExtensions {
        kinds,
        binaries,
        history,
    })
}

pub(super) fn read_extensions(tree: &Node) -> Result<HashMap<Uuid, NativeExtensions>, String> {
    let group = tree.required("Root")?.required("Group")?;
    // Clipboard exchange admits only the root's direct entries. The final
    // selection boundary independently refuses a source group tree.
    let mut extensions = HashMap::new();
    let mut remaining = MAX_BYTES;
    for entry in group.children.iter().filter(|n| n.name == "Entry") {
        let uuid = id(entry.required("UUID")?.leaf()?)?;
        if extensions
            .insert(uuid, read_entry(entry, &mut remaining)?)
            .is_some()
        {
            return Err(INVALID.into());
        }
    }
    Ok(extensions)
}

fn restore_entry(
    entry: &mut EntryMut<'_>,
    extensions: NativeExtensions,
    binaries: &mut HashMap<AttachmentId, bool>,
) -> Result<(), String> {
    for (key, kind) in extensions.kinds {
        let item = entry.custom_data.get_mut(&key).ok_or(INVALID)?;
        item.value = match kind {
            NativeKind::Binary(mut bytes) => {
                Some(CustomDataValue::Binary(std::mem::take(&mut *bytes)))
            }
            NativeKind::None => None,
        };
    }
    for (name, protected) in extensions.binaries {
        let mut attachment = entry.attachment_by_name_mut(&name).ok_or(INVALID)?;
        if binaries
            .insert(attachment.id(), protected)
            .is_some_and(|old| old != protected)
        {
            return Err(INVALID.into());
        }
        if attachment.data.is_protected() != protected {
            let mut bytes = Zeroizing::new(attachment.data.get().clone());
            attachment.data = if protected {
                Value::protected(std::mem::take(&mut *bytes))
            } else {
                Value::unprotected(std::mem::take(&mut *bytes))
            };
        }
    }
    if entry.history.as_ref().map_or(0, |h| h.get_entries().len()) != extensions.history.len() {
        return Err(INVALID.into());
    }
    for (index, old) in extensions.history.into_iter().enumerate() {
        restore_entry(&mut entry.historical(index).ok_or(INVALID)?, old, binaries)?;
    }
    Ok(())
}

pub(super) fn restore_extensions(
    db: &mut Database,
    extensions: HashMap<Uuid, NativeExtensions>,
) -> Result<(), String> {
    let mut binaries = HashMap::new();
    for (uuid, extensions) in extensions {
        restore_entry(
            &mut db.entry_mut(EntryId::from_uuid(uuid)).ok_or(INVALID)?,
            extensions,
            &mut binaries,
        )?;
    }
    Ok(())
}
