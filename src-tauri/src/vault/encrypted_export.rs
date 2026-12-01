//! Native encrypted export uses a disposable database and never adopts output credentials.
use super::{helpers, VaultSession, XmlExportScope};
use chrono::{SubsecRound, Utc};
use keepass::db::EntryId;

impl VaultSession {
    pub(crate) fn export_scoped_kdbx_content(
        &self,
        scope: &XmlExportScope,
        include_parent_groups: bool,
        output_key: Option<(&str, Option<&[u8]>)>,
    ) -> Result<Vec<u8>, String> {
        let db = self.require_db()?;
        let (password, keyfile) = output_key.unwrap_or((
            self.password.as_deref().unwrap_or_default(),
            self.keyfile.as_deref(),
        ));
        let key = helpers::build_database_key(password, keyfile)
            .map_err(|_| "EXPORT_KEY_INVALID".to_owned())?;
        let invalid = || "EXPORT_SCOPE_INVALID".to_owned();
        let mut subset = match scope {
            XmlExportScope::All {} => db.clone_export_database(),
            XmlExportScope::Group { uuid } => {
                let id = helpers::resolve_group_id(db, uuid).map_err(|_| invalid())?;
                if id == db.root().id() {
                    db.clone_export_database()
                } else {
                    db.clone_export_subset(Some(id), None, include_parent_groups)
                }
            }
            XmlExportScope::Entries { uuids } => {
                if uuids.is_empty() || uuids.len() > 4096 {
                    return Err(invalid());
                }
                let ids = uuids
                    .iter()
                    .map(|id| uuid::Uuid::parse_str(id).map(EntryId::from_uuid))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_| invalid())?;
                db.clone_export_subset(None, Some(&ids), include_parent_groups)
            }
        }
        .map_err(|_| invalid())?;
        // The locked writer emits KDBX4.1. Preserve the loaded cipher, KDF,
        // compression and modeled data, changing only the copy's outer version.
        subset.config.version = keepass::config::DatabaseConfig::default().version;
        if output_key.is_some() {
            subset.meta.master_key_changed = Some(Utc::now().naive_utc().trunc_subsecs(0));
        }
        subset
            .export_owned_kdbx(key)
            .map_err(|_| "EXPORT_KDBX_FAILED".to_owned())
    }

    /// File locations only; provider credentials and database contents are never copied.
    pub(super) fn export_reserved_paths(&self) -> Vec<std::path::PathBuf> {
        if !self.is_open() {
            return Vec::new();
        }
        if let Some(remote) = &self.remote {
            if remote.mode == super::RemoteMode::SaveLocal {
                return vec![remote
                    .local_dir
                    .join(crate::remote::backup::remote_key_basename(&remote.key))];
            }
            return Vec::new();
        }
        self.path
            .as_deref()
            .filter(|path| !super::file_io::is_document_uri(std::path::Path::new(path)))
            .map(std::path::PathBuf::from)
            .into_iter()
            .collect()
    }
}
