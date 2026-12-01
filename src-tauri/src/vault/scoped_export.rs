//! Explicit export scope: prepare native content without changing the live database.
use super::{helpers::resolve_group_id, VaultSession};
use keepass::db::EntryId;
use serde::Deserialize;
use zeroize::Zeroize;

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum XmlExportScope {
    All {},
    Group { uuid: String },
    Entries { uuids: Vec<String> },
}

impl VaultSession {
    pub(crate) fn export_scoped_xml_content(
        &self,
        scope: &XmlExportScope,
        include_parent_groups: bool,
    ) -> Result<String, String> {
        let db = self.require_db()?;
        let invalid = || "导出范围无效或已失效；未导出任何内容。".to_owned();
        let subset = match scope {
            XmlExportScope::All {} => return self.export_xml_content(),
            XmlExportScope::Group { uuid } => {
                let id = resolve_group_id(db, uuid).map_err(|_| invalid())?;
                if id == db.root().id() {
                    return self.export_xml_content();
                }
                db.clone_export_subset(Some(id), None, include_parent_groups)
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
        let bytes = subset
            .export_subset_plain_xml()
            .map_err(|_| "无法导出 XML：内容、日期或附件无法完整表示，原值已保留。".to_owned())?;
        String::from_utf8(bytes).map_err(|error| {
            error.into_bytes().zeroize();
            "无法导出 XML：编码无效。".to_owned()
        })
    }
}
