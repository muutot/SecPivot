//! Group CRUD IPC commands (extracted from commands.rs).

use super::custom_icons::{capture_icon_origin, reserve_icon_worker};
use super::with_vault_session;
use crate::config::ConfigStore;
use crate::vault::{
    AutoTypeSequenceSuggestions, EntryIconSelection, EntryQuickEditOffer, EntryQuickEditResult,
    GroupAutoTypeInput, GroupDuplicationResult, GroupExpansionResult, GroupInput,
    GroupPropertiesOffer, GroupPropertiesPatch, GroupReorder, GroupSort, MutationDelta,
    VaultSession, VaultSessions, VaultState,
};
use std::sync::Mutex;
use tauri::Manager;
#[tauri::command]
pub(crate) fn add_group(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    input: GroupInput,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.add_group(&input),
    )
}

#[tauri::command]
pub(crate) fn rename_group(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    name: String,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.rename_group(&uuid, &name),
    )
}

/// Move/reorder within the explicitly originating open database.
#[tauri::command]
pub(crate) fn move_group(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    parent_uuid: String,
    before_uuid: Option<String>,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.move_group(&uuid, &parent_uuid, before_uuid.as_deref()),
    )
}

/// Capture the exact source before queueing, then rearrange under the source lock.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn reorder_group(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    movement: GroupReorder,
    expected_revision: u64,
    token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuid.is_empty() || uuid.len() > 36 {
        return Err("分组来源无效；未修改任何内容".into());
    }
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        true,
    )?;
    let permit = reserve_icon_worker().map_err(|_| "分组操作正在进行，请稍后重试")?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        origin.with_target(&app, |target, lifetime| {
            target.reorder_group(&uuid, movement, expected_revision, lifetime)
        })
    })
    .await
    .map_err(|_| "分组排序任务异常；未发布任何修改")?
}

/// Resolve the recorded destination natively after caller/source admission.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn move_group_previous_parent(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    expected_revision: u64,
    token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuid.is_empty() || uuid.len() > 36 {
        return Err("分组来源无效；未修改任何内容".into());
    }
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        true,
    )?;
    let permit = reserve_icon_worker().map_err(|_| "分组操作正在进行，请稍后重试")?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        origin.with_target(&app, |target, lifetime| {
            target.move_group_previous_parent(&uuid, expected_revision, lifetime)
        })
    })
    .await
    .map_err(|_| "分组移动任务异常；未发布任何修改")?
}

/// Sort ordinary siblings on one source-bound candidate, preserving all metadata.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn sort_groups(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    scope: GroupSort,
    expected_revision: u64,
    token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuid.is_empty() || uuid.len() > 36 {
        return Err("分组排序来源无效；未修改任何内容".into());
    }
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        true,
    )?;
    let permit = reserve_icon_worker().map_err(|_| "分组操作正在进行，请稍后重试")?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        origin.with_target(&app, |target, lifetime| {
            target.sort_groups(&uuid, scope, expected_revision, lifetime)
        })
    })
    .await
    .map_err(|_| "分组排序任务异常；未发布任何修改")?
}

/// Copy a complete ordinary subtree under the captured source and saved options.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn duplicate_group(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    expected_revision: u64,
    token: String,
) -> Result<GroupDuplicationResult, String> {
    if uuid.is_empty() || uuid.len() > 36 {
        return Err("分组复制来源无效；未修改任何内容".into());
    }
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        true,
    )?;
    let permit = reserve_icon_worker().map_err(|_| "分组操作正在进行，请稍后重试")?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        origin.with_target(&app, |target, lifetime| {
            // Read the real persisted configuration after final source admission.
            let settings = app.state::<ConfigStore>().get()?;
            let suffix = if settings.general.language == "en" {
                "Copy"
            } else {
                "副本"
            };
            target.duplicate_group(
                &uuid,
                &settings.database.duplication,
                suffix,
                expected_revision,
                lifetime,
            )
        })
    })
    .await
    .map_err(|_| "分组复制任务异常；未发布任何修改")?
}

#[tauri::command]
pub(crate) fn set_group_icon(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    icon: Option<u32>,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.set_group_icon(&uuid, icon),
    )
}

/// Select a group icon through the same source-bound queue as icon management.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn set_group_icon_selection(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    selection: Option<EntryIconSelection>,
    expected_revision: u64,
    token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuid.len() > 36 {
        return Err("分组来源无效；未修改任何内容".into());
    }
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        true,
    )?;
    let permit = reserve_icon_worker()?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        origin.with_target(&app, |target, lifetime| {
            target.set_group_icon_selection(&uuid, selection.as_ref(), expected_revision, lifetime)
        })
    })
    .await
    .map_err(|_| "分组图标任务异常；未发布任何修改")?
}

/// Read raw properties from the caller-owned current database, including root.
#[tauri::command]
pub(crate) async fn get_group_properties(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    expected_revision: u64,
) -> Result<GroupPropertiesOffer, String> {
    if uuid.len() > 36 {
        return Err("分组来源无效".into());
    }
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        None,
        false,
    )?;
    let permit = reserve_icon_worker()?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        origin.with_target(&app, |target, lifetime| {
            target.group_properties_offer(&uuid, expected_revision, lifetime)
        })
    })
    .await
    .map_err(|_| "分组属性读取任务异常")?
}

/// Read sequence suggestions from the complete originating database, without execution.
#[tauri::command]
pub(crate) async fn get_auto_type_sequence_suggestions(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    group_uuid: String,
    expected_revision: u64,
) -> Result<AutoTypeSequenceSuggestions, String> {
    if group_uuid.len() > 36 {
        return Err("自动填充序列来源无效".into());
    }
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        None,
        false,
    )?;
    let permit = reserve_icon_worker()?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        origin.with_target(&app, |target, lifetime| {
            target.auto_type_sequence_suggestions(&group_uuid, expected_revision, lifetime)
        })
    })
    .await
    .map_err(|_| "自动填充序列建议读取任务异常")?
}

/// Publish one validated group-property candidate; caller cancellation is owned.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn update_group_properties(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    patch: GroupPropertiesPatch,
    expected_revision: u64,
    token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuid.len() > 36 {
        return Err("分组来源无效；未修改任何内容".into());
    }
    crate::vault::group_properties::validate_group_properties_patch(&patch)?;
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        true,
    )?;
    let permit = reserve_icon_worker()?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        origin.with_target(&app, |target, lifetime| {
            target.update_group_properties(&uuid, &patch, expected_revision, lifetime)
        })
    })
    .await
    .map_err(|_| "分组属性修改任务异常；未发布任何修改")?
}

/// Update group metadata: `notes`/`tags` absent = keep, empty string = clear;
/// `enableSearching` absent = keep, present = set.
#[tauri::command]
pub(crate) fn update_group_meta(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    notes: Option<String>,
    tags: Option<String>,
    enable_searching: Option<bool>,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.update_group_meta(&uuid, notes, tags, enable_searching),
    )
}

#[tauri::command]
pub(crate) fn set_group_expanded(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    expanded: bool,
) -> Result<MutationDelta, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.set_groups_expanded_delta(&[uuid], expanded),
    )
}

/// Nonsecret display-state origin; read-only sessions can expand their trees.
#[tauri::command]
pub(crate) fn group_expansion_offer(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    expected_revision: u64,
) -> Result<EntryQuickEditOffer, String> {
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        None,
        false,
    )?;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&origin.session_id),
        |target| {
            origin.ensure_target(target, vaults.inner())?;
            target.group_expansion_offer(expected_revision)
        },
    )
}

/// Resolve the whole subtree under the captured source instead of trusting renderer IDs.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn set_group_subtree_expanded(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    expanded: bool,
    expected_revision: u64,
    token: String,
) -> Result<GroupExpansionResult, String> {
    if uuid.is_empty() || uuid.len() > 36 {
        return Err("分组展开来源无效；未修改任何内容".into());
    }
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        false,
    )?;
    let permit = reserve_icon_worker().map_err(|_| "分组操作正在进行，请稍后重试")?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        origin.with_target(&app, |target, lifetime| {
            target.set_group_subtree_expanded(&uuid, expanded, expected_revision, lifetime)
        })
    })
    .await
    .map_err(|_| "分组展开任务异常；未发布任何修改")?
}

#[tauri::command]
pub(crate) fn set_groups_expanded(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuids: Vec<String>,
    expanded: bool,
) -> Result<MutationDelta, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.set_groups_expanded_delta(&uuids, expanded),
    )
}

/// Update a group's Auto-Type settings.
#[tauri::command]
pub(crate) fn update_group_autotype(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    input: GroupAutoTypeInput,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.update_group_autotype(&uuid, &input),
    )
}

#[tauri::command]
pub(crate) fn update_db_meta(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    name: Option<String>,
    description: Option<String>,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.update_db_meta(name, description),
    )
}

#[tauri::command]
pub(crate) fn delete_group(
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    permanent: Option<bool>,
) -> Result<VaultState, String> {
    let collapse = config.get()?.database.recycle_bin_collapse;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.delete_group_with_policy(&uuid, permanent.unwrap_or(false), collapse),
    )
}

#[tauri::command]
pub(crate) fn restore_group(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.restore_group(&uuid),
    )
}

#[tauri::command]
pub(crate) fn empty_recycle_bin(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.empty_recycle_bin(),
    )
}
