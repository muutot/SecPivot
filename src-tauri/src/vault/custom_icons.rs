//! Metadata-only custom icon management; mutations publish one private candidate.
use super::{EntryQuickEditResult, VaultSession};
use keepass::db::{CustomIconId, Icon, Times};
use keepass::Database;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use uuid::Uuid;

pub(crate) const MAX_CUSTOM_ICONS: usize = 512;
pub(crate) const MAX_ICON_NAME_BYTES: usize = 4096;
const MAX_STEPS: usize = 2_000_000;
#[path = "custom_icon_images.rs"]
mod images;
#[path = "custom_icon_metafiles.rs"]
mod metafiles;
pub(crate) const MAX_ICON_INPUT_BYTES: usize = images::MAX_INPUT_BYTES;

pub(crate) struct PreparedCustomIcon {
    name: Option<String>,
    png: Vec<u8>,
}

pub(crate) struct CustomIconImageSource {
    pub(crate) name: Option<String>,
    pub(crate) bytes: Vec<u8>,
}

pub(crate) type CustomIconPreviewInput = (String, zeroize::Zeroizing<Vec<u8>>);

pub(crate) fn encode_custom_icon_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    images::export_png(bytes)
}

pub(crate) fn encode_custom_icon_preview(bytes: &[u8]) -> Result<Vec<u8>, String> {
    images::preview_png(bytes)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomIconImportResult {
    pub uuids: Vec<String>,
    pub state: super::VaultState,
}

pub(crate) fn prepare_custom_icon(
    bytes: &[u8],
    name: Option<&str>,
) -> Result<PreparedCustomIcon, String> {
    if name.is_some_and(|name| name.len() > MAX_ICON_NAME_BYTES || name.contains('\0')) {
        return Err("图标名称无效；未导入任何内容".into());
    }
    Ok(PreparedCustomIcon {
        name: name.filter(|name| !name.is_empty()).map(str::to_owned),
        png: images::import_png(bytes)?,
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomIconCatalogRow {
    pub uuid: String,
    pub name: Option<String>,
    pub last_modification_time: Option<String>,
    pub current_references: usize,
    pub historical_references: usize,
    pub group_references: usize,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomIconCatalog {
    pub token: String,
    pub revision: u64,
    pub icons: Vec<CustomIconCatalogRow>,
}

struct IconBudget {
    deadline: Instant,
    remaining: usize,
    records: usize,
}

impl IconBudget {
    fn new(db: &Database) -> Result<Self, String> {
        if db.has_pending_history() {
            return Err("历史操作尚未结束；未读取或修改图标目录".into());
        }
        if db.num_groups() > 100_000
            || db.num_entries() > 100_000
            || db.num_custom_icons() > MAX_CUSTOM_ICONS
        {
            return Err("图标管理对象过多；未修改任何内容".into());
        }
        Ok(Self {
            deadline: Instant::now() + Duration::from_secs(5),
            remaining: MAX_STEPS,
            records: 0,
        })
    }

    fn charge(&mut self, steps: usize) -> Result<(), String> {
        self.remaining = self
            .remaining
            .checked_sub(steps)
            .ok_or("图标管理处理量超限；未修改任何内容")?;
        if Instant::now() >= self.deadline {
            return Err("图标管理分析超时；未修改任何内容".into());
        }
        Ok(())
    }
}

/// Count actual stored records, including recycle-bin and recursively nested
/// histories. The dependency's flat reverse owners are not authoritative here.
fn catalog(db: &Database, budget: &mut IconBudget) -> Result<Vec<CustomIconCatalogRow>, String> {
    let mut rows = Vec::with_capacity(db.num_custom_icons());
    let mut positions = HashMap::new();
    let mut image_bytes = 0usize;
    for icon in db.iter_all_custom_icons() {
        budget.charge(1)?;
        image_bytes = image_bytes
            .checked_add(icon.data.len())
            .ok_or("图标数据过多")?;
        if icon.data.len() > 3 * 1024 * 1024
            || image_bytes > 12 * 1024 * 1024
            || icon
                .name
                .as_ref()
                .is_some_and(|name| name.len() > MAX_ICON_NAME_BYTES || name.contains('\0'))
        {
            return Err("图标数据超限或名称无效；未修改任何内容".into());
        }
        positions.insert(icon.id(), rows.len());
        rows.push(CustomIconCatalogRow {
            uuid: icon.id().to_string(),
            name: icon.name.clone(),
            last_modification_time: icon
                .last_modification_time
                .map(|date| date.and_utc().to_rfc3339()),
            current_references: 0,
            historical_references: 0,
            group_references: 0,
        });
    }
    for group in db.iter_all_groups() {
        budget.charge(1)?;
        budget.records += 1;
        if let Some(Icon::Custom(id)) = group.icon() {
            let index = positions.get(id).ok_or("分组引用的自定义图标不存在")?;
            rows[*index].group_references += 1;
        }
    }
    for entry in db.iter_all_entries() {
        let mut pending = vec![(&*entry, false)];
        while let Some((version, historical)) = pending.pop() {
            budget.charge(1)?;
            budget.records += 1;
            if let Some(Icon::Custom(id)) = version.icon() {
                let index = positions.get(id).ok_or("条目引用的自定义图标不存在")?;
                if historical {
                    rows[*index].historical_references += 1;
                } else {
                    rows[*index].current_references += 1;
                }
            }
            if let Some(history) = &version.history {
                if pending.len().saturating_add(history.get_entries().len()) > MAX_STEPS {
                    return Err("图标历史处理量超限；未修改任何内容".into());
                }
                pending.extend(history.get_entries().iter().map(|version| (version, true)));
            }
        }
    }
    budget.charge(1)?;
    // Renderer supplies the display order. UUID order makes this DTO stable
    // without applying culture-dependent sorting or modifying stored names.
    rows.sort_by(|left, right| left.uuid.cmp(&right.uuid));
    Ok(rows)
}

fn find_icon(db: &Database, uuid: &str) -> Result<CustomIconId, String> {
    if uuid.len() > 36 {
        return Err("自定义图标来源无效".into());
    }
    let id = Uuid::parse_str(uuid).map_err(|_| "自定义图标来源无效")?;
    db.iter_all_custom_icons()
        .find(|icon| icon.id().uuid() == id)
        .map(|icon| icon.id())
        .ok_or_else(|| "自定义图标不存在；未修改任何内容".into())
}

fn effective_name(name: &str) -> Result<&str, String> {
    if name.len() > MAX_ICON_NAME_BYTES || name.contains('\0') {
        return Err("图标名称无效；未修改任何内容".into());
    }
    // Official label editing treats Unicode decimal digits as an unnamed icon.
    // .NET's $ also permits one final LF; preserve that exact boundary.
    static NUMBER: OnceLock<Result<regex::Regex, regex::Error>> = OnceLock::new();
    let number = NUMBER
        .get_or_init(|| regex::Regex::new(r"\A\p{Nd}+\n?\z"))
        .as_ref()
        .map_err(|_| "图标名称规则不可用")?;
    Ok(if number.is_match(name) { "" } else { name })
}

impl VaultSession {
    pub(crate) fn import_custom_icons(
        &mut self,
        icons: Vec<PreparedCustomIcon>,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<CustomIconImportResult, String> {
        self.check_entry_quick_edit_origin(revision, lifetime)?;
        let db = self.require_db()?;
        let mut budget = IconBudget::new(db)?;
        if icons.len() > 64 || db.num_custom_icons().saturating_add(icons.len()) > MAX_CUSTOM_ICONS
        {
            return Err("图标导入数量超限；未导入任何内容".into());
        }
        if icons.is_empty() {
            return Ok(CustomIconImportResult {
                uuids: Vec::new(),
                state: self.snapshot_without_icons()?,
            });
        }
        catalog(db, &mut budget)?;
        let mut candidate = db.clone();
        let mut uuids = Vec::with_capacity(icons.len());
        for prepared in icons {
            budget.charge(1)?;
            let mut icon = candidate.create_custom_icon(prepared.png);
            icon.name = prepared.name;
            uuids.push(icon.id().to_string());
        }
        catalog(&candidate, &mut budget)?;
        Ok(CustomIconImportResult {
            uuids,
            state: self.publish_entry_candidate_snapshot(candidate, true)?,
        })
    }

    /// Copy only selected bounded images/labels; decode outside session locks.
    pub(crate) fn custom_icon_export_inputs(
        &self,
        uuids: &[String],
        revision: u64,
        lifetime: Uuid,
    ) -> Result<Vec<CustomIconImageSource>, String> {
        if self.custom_icon_catalog_origin(revision)? != lifetime {
            return Err("数据库已改变，请重新打开图标管理".into());
        }
        let db = self.require_db()?;
        if uuids.len() > MAX_CUSTOM_ICONS {
            return Err("图标选择量超限".into());
        }
        let mut budget = IconBudget::new(db)?;
        catalog(db, &mut budget)?;
        let mut seen = HashSet::new();
        let mut images = Vec::new();
        for uuid in uuids {
            budget.charge(db.num_custom_icons().saturating_add(1))?;
            let id = find_icon(db, uuid)?;
            if !seen.insert(id) {
                continue;
            }
            let icon = db.custom_icon(id).ok_or("自定义图标不存在")?;
            images.push(CustomIconImageSource {
                name: icon.name.clone(),
                bytes: icon.data.clone(),
            });
        }
        Ok(images)
    }

    /// Copy bounded raw images only; decoding occurs after this lock is released.
    pub(crate) fn custom_icon_preview_inputs(
        &self,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<Vec<CustomIconPreviewInput>, String> {
        if self.custom_icon_catalog_origin(revision)? != lifetime {
            return Err("数据库已改变，请重新打开图标选择器".into());
        }
        let db = self.require_db()?;
        if db.num_custom_icons() > MAX_CUSTOM_ICONS {
            return Err("图标数量超限".into());
        }
        let mut total = 0usize;
        let mut inputs = Vec::with_capacity(db.num_custom_icons());
        for icon in db.iter_all_custom_icons() {
            total = total.checked_add(icon.data.len()).ok_or("图标数据过多")?;
            if icon.data.len() > 3 * 1024 * 1024 || total > 12 * 1024 * 1024 {
                return Err("图标数据超限".into());
            }
            inputs.push((
                icon.id().to_string(),
                zeroize::Zeroizing::new(icon.data.clone()),
            ));
        }
        inputs.sort_by(|left, right| left.0.cmp(&right.0));
        Ok(inputs)
    }

    pub(crate) fn custom_icon_catalog_origin(&self, revision: u64) -> Result<Uuid, String> {
        self.require_db()?;
        if self.revision != revision || self.history_lifetime.is_nil() {
            return Err("数据库已改变，请重新打开图标管理".into());
        }
        Ok(self.history_lifetime)
    }

    pub(crate) fn get_custom_icon_catalog(
        &self,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<CustomIconCatalog, String> {
        if self.custom_icon_catalog_origin(revision)? != lifetime {
            return Err("数据库已改变，请重新打开图标管理".into());
        }
        let db = self.require_db()?;
        let mut budget = IconBudget::new(db)?;
        let icons = catalog(db, &mut budget)?;
        Ok(CustomIconCatalog {
            token: lifetime.to_string(),
            revision,
            icons,
        })
    }

    pub(crate) fn rename_custom_icon(
        &mut self,
        uuid: &str,
        name: &str,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, lifetime)?;
        let name = effective_name(name)?;
        let db = self.require_db()?;
        let mut budget = IconBudget::new(db)?;
        let id = find_icon(db, uuid)?;
        let original = db.custom_icon(id).ok_or("自定义图标不存在")?;
        if original.name.as_deref().unwrap_or("") == name {
            return Ok(EntryQuickEditResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        // Preflight all metadata before a full-icon snapshot can be published.
        catalog(db, &mut budget)?;
        let mut candidate = db.clone();
        let mut icon = candidate.custom_icon_mut(id).ok_or("自定义图标不存在")?;
        icon.name = Some(name.to_owned());
        icon.last_modification_time = Some(Times::now());
        budget.charge(1)?;
        Ok(EntryQuickEditResult {
            changed: 1,
            state: self.publish_entry_candidate_snapshot(candidate, true)?,
        })
    }

    pub(crate) fn delete_custom_icons(
        &mut self,
        uuids: &[String],
        revision: u64,
        lifetime: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, lifetime)?;
        if uuids.len() > MAX_CUSTOM_ICONS {
            return Err("图标选择量超限；未修改任何内容".into());
        }
        let db = self.require_db()?;
        let mut budget = IconBudget::new(db)?;
        let mut targets = Vec::new();
        let mut seen = HashSet::new();
        for uuid in uuids {
            let id = find_icon(db, uuid)?;
            if seen.insert(id) {
                targets.push(id);
            }
        }
        if targets.is_empty() {
            return Ok(EntryQuickEditResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        catalog(db, &mut budget)?;
        // Raw remove visits every stored owner for each target. Bound the
        // complete work before cloning; no partial candidate is ever published.
        let removal_steps = budget
            .records
            .checked_mul(targets.len())
            .ok_or("图标处理量超限")?;
        budget.charge(removal_steps)?;
        let mut candidate = db.clone();
        let now = Times::now();
        for id in &targets {
            budget.charge(1)?;
            candidate
                .custom_icon_mut(*id)
                .ok_or("自定义图标不存在")?
                .remove();
            candidate.deleted_objects.insert(id.uuid(), Some(now));
        }
        budget.charge(1)?;
        Ok(EntryQuickEditResult {
            changed: targets.len(),
            state: self.publish_entry_candidate_snapshot(candidate, true)?,
        })
    }
}
