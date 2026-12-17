//! XML (de)serialization for KeePass databases.
//!
//! This module provides types that mirror the ones in `crate::db`, but are tailored to closely fit
//! the XML structure of KeePass databases for easy `#[derive(Serialize, Deserialize)]`.
//!
//! See <https://keepass.info/help/download/KDBX_XML.xsd> for an XML schema.

pub mod custom_serde;
pub mod entry;
pub mod group;
pub mod meta;
pub mod tags;
pub mod times;
pub mod timestamp;

use serde::{Deserialize, Serialize, Serializer};

use base64::{engine::general_purpose as base64_engine, Engine as _};
use std::collections::{HashMap, HashSet};
use std::convert::TryFrom;
use thiserror::Error;
use uuid::Uuid;

#[cfg(feature = "save_kdbx4")]
use crate::db::PreservedXml;
use crate::{
    crypt::ciphers::Cipher,
    db::{EntryId, GroupId, PreservedXmlStep, Value},
    format::xml_db::{
        custom_serde::cs_opt_string, entry::UnprotectError, group::Group, meta::Meta,
        timestamp::Timestamp,
    },
};
#[cfg(feature = "save_kdbx4")]
use crate::{crypt::CryptographyError, db::DatabaseSaveError};

pub fn parse_xml(
    data: &[u8],
    header_attachments: &[Value<Vec<u8>>],
    inner_decryptor: &mut dyn Cipher,
) -> Result<crate::db::Database, ParseXmlError> {
    let CapturedUnknownXml { entries, sanitized } =
        capture_unknown_xml(data).map_err(quick_xml::DeError::from)?;
    let kdbx: KeePassFile = quick_xml::de::from_reader(sanitized.as_slice())?;
    drop(sanitized);
    let mut db = kdbx.xml_to_db(inner_decryptor, header_attachments)?;
    apply_preserved_xml(&mut db, entries);
    Ok(db)
}

/// PlainXml CustomData values are text, even if they happen to be Base64.
/// Keep KDBX's legacy typed decoder isolated from this import boundary.
pub(crate) fn parse_plain_inner_xml(
    data: &[u8],
    header_attachments: &[Value<Vec<u8>>],
    inner_decryptor: &mut dyn Cipher,
) -> Result<crate::db::Database, ParseXmlError> {
    let CapturedUnknownXml { entries, sanitized } =
        capture_unknown_xml(data).map_err(quick_xml::DeError::from)?;
    let mut kdbx: KeePassFile = quick_xml::de::from_reader(sanitized.as_slice())?;
    drop(sanitized);
    fn entry_plain(entry: &mut entry::Entry) {
        if let Some(data) = &mut entry.custom_data {
            data.plaintext_strings();
        }
        if let Some(history) = &mut entry.history {
            for old in &mut history.entries {
                entry_plain(old);
            }
        }
    }
    fn group_plain(group: &mut Group) {
        if let Some(data) = &mut group.custom_data {
            data.plaintext_strings();
        }
        for child in &mut group.children {
            match child {
                group::GroupOrEntry::Group(child) => group_plain(child),
                group::GroupOrEntry::Entry(child) => entry_plain(child),
            }
        }
    }
    kdbx.meta.plaintext_custom_data();
    group_plain(&mut kdbx.root.group);
    let mut db = kdbx.xml_to_db(inner_decryptor, header_attachments)?;
    apply_preserved_xml(&mut db, entries);
    Ok(db)
}

/// Errors that can occur during parsing of the inner XML database of a KDBX file
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ParseXmlError {
    /// Errors related to XML deserialization or serialization.
    #[error("Error parsing XML inside KDBX: {0}")]
    Xml(#[from] quick_xml::DeError),

    /// Errors related to unprotecting entries, such as decryption failures or unsupported
    /// encryption methods.
    #[error("Error unprotecting entry: {0}")]
    Unprotect(#[from] UnprotectError),
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum XmlContext {
    Document,
    Meta,
    Root,
    Group,
    Entry,
    History,
    Times,
    StringField,
    BinaryField,
    AutoType,
    AutoTypeAssociation,
    CustomData,
    CustomDataItem,
    Binaries,
    Binary,
    CustomIcons,
    CustomIcon,
    MemoryProtection,
    DeletedObjects,
    DeletedObject,
    Scalar,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum XmlSelection {
    Structural,
    KeyedByKey,
    KeyedByUuid,
    Indexed,
}

#[derive(Clone, Copy)]
struct XmlChildSpec {
    context: XmlContext,
    selection: XmlSelection,
}

const fn xml_child(context: XmlContext, selection: XmlSelection) -> XmlChildSpec {
    XmlChildSpec { context, selection }
}

fn recognized_child(parent: XmlContext, name: &[u8]) -> Option<XmlChildSpec> {
    use XmlContext as C;
    use XmlSelection as S;

    match parent {
        C::Document => match name {
            b"Meta" => Some(xml_child(C::Meta, S::Structural)),
            b"Root" => Some(xml_child(C::Root, S::Structural)),
            _ => None,
        },
        C::Meta => match name {
            b"MemoryProtection" => Some(xml_child(C::MemoryProtection, S::Structural)),
            b"CustomIcons" => Some(xml_child(C::CustomIcons, S::Structural)),
            b"Binaries" => Some(xml_child(C::Binaries, S::Structural)),
            b"CustomData" => Some(xml_child(C::CustomData, S::Structural)),
            b"Generator"
            | b"DatabaseName"
            | b"DatabaseNameChanged"
            | b"DatabaseDescription"
            | b"DatabaseDescriptionChanged"
            | b"DefaultUserName"
            | b"DefaultUserNameChanged"
            | b"MaintenanceHistoryDays"
            | b"Color"
            | b"MasterKeyChanged"
            | b"MasterKeyChangeRec"
            | b"MasterKeyChangeForce"
            | b"MasterKeyChangeForceOnce"
            | b"RecycleBinEnabled"
            | b"RecycleBinUUID"
            | b"RecycleBinChanged"
            | b"EntryTemplatesGroup"
            | b"EntryTemplatesGroupChanged"
            | b"LastSelectedGroup"
            | b"LastTopVisibleGroup"
            | b"HistoryMaxItems"
            | b"HistoryMaxSize"
            | b"SettingsChanged" => Some(xml_child(C::Scalar, S::Structural)),
            _ => None,
        },
        C::Root => match name {
            b"Group" => Some(xml_child(C::Group, S::Structural)),
            b"DeletedObjects" => Some(xml_child(C::DeletedObjects, S::Structural)),
            _ => None,
        },
        C::Group => match name {
            b"Times" => Some(xml_child(C::Times, S::Structural)),
            b"CustomData" => Some(xml_child(C::CustomData, S::Structural)),
            b"Group" => Some(xml_child(C::Group, S::Structural)),
            b"Entry" => Some(xml_child(C::Entry, S::Structural)),
            b"UUID"
            | b"Name"
            | b"Notes"
            | b"Tags"
            | b"IconID"
            | b"CustomIconUUID"
            | b"IsExpanded"
            | b"DefaultAutoTypeSequence"
            | b"EnableAutoType"
            | b"EnableSearching"
            | b"LastTopVisibleEntry"
            | b"PreviousParentGroup" => Some(xml_child(C::Scalar, S::Structural)),
            _ => None,
        },
        C::Entry => match name {
            b"Times" => Some(xml_child(C::Times, S::Structural)),
            b"String" => Some(xml_child(C::StringField, S::KeyedByKey)),
            b"Binary" => Some(xml_child(C::BinaryField, S::KeyedByKey)),
            b"AutoType" => Some(xml_child(C::AutoType, S::Structural)),
            b"History" => Some(xml_child(C::History, S::Structural)),
            b"CustomData" => Some(xml_child(C::CustomData, S::Structural)),
            b"UUID"
            | b"IconID"
            | b"CustomIconUUID"
            | b"ForegroundColor"
            | b"BackgroundColor"
            | b"OverrideURL"
            | b"Tags"
            | b"QualityCheck"
            | b"PreviousParentGroup" => Some(xml_child(C::Scalar, S::Structural)),
            _ => None,
        },
        C::History => match name {
            b"Entry" => Some(xml_child(C::Entry, S::Structural)),
            _ => None,
        },
        C::Times => match name {
            b"CreationTime"
            | b"LastModificationTime"
            | b"LastAccessTime"
            | b"ExpiryTime"
            | b"Expires"
            | b"UsageCount"
            | b"LocationChanged" => Some(xml_child(C::Scalar, S::Structural)),
            _ => None,
        },
        C::StringField | C::BinaryField => match name {
            b"Key" | b"Value" => Some(xml_child(C::Scalar, S::Structural)),
            _ => None,
        },
        C::AutoType => match name {
            b"Association" => Some(xml_child(C::AutoTypeAssociation, S::Indexed)),
            b"Enabled" | b"DataTransferObfuscation" | b"DefaultSequence" => {
                Some(xml_child(C::Scalar, S::Structural))
            }
            _ => None,
        },
        C::AutoTypeAssociation => match name {
            b"Window" | b"KeystrokeSequence" => Some(xml_child(C::Scalar, S::Structural)),
            _ => None,
        },
        C::CustomData => match name {
            b"Item" => Some(xml_child(C::CustomDataItem, S::KeyedByKey)),
            _ => None,
        },
        C::CustomDataItem => match name {
            b"Key" | b"Value" | b"LastModificationTime" => {
                Some(xml_child(C::Scalar, S::Structural))
            }
            _ => None,
        },
        C::Binaries => match name {
            b"Binary" => Some(xml_child(C::Binary, S::Indexed)),
            _ => None,
        },
        C::Binary => None,
        C::CustomIcons => match name {
            b"Icon" => Some(xml_child(C::CustomIcon, S::KeyedByUuid)),
            _ => None,
        },
        C::CustomIcon => match name {
            b"UUID" | b"Data" | b"Name" | b"LastModificationTime" => {
                Some(xml_child(C::Scalar, S::Structural))
            }
            _ => None,
        },
        C::MemoryProtection => match name {
            b"ProtectTitle" | b"ProtectUserName" | b"ProtectPassword" | b"ProtectURL"
            | b"ProtectNotes" => Some(xml_child(C::Scalar, S::Structural)),
            _ => None,
        },
        C::DeletedObjects => match name {
            b"DeletedObject" => Some(xml_child(C::DeletedObject, S::KeyedByUuid)),
            _ => None,
        },
        C::DeletedObject => match name {
            b"UUID" | b"DeletionTime" => Some(xml_child(C::Scalar, S::Structural)),
            _ => None,
        },
        C::Scalar => None,
    }
}

struct ScanFrame {
    name: String,
    context: XmlContext,
    selection: XmlSelection,
    anchor_self: bool,
    anchor_index: usize,
    parent: Option<usize>,
    #[cfg_attr(not(feature = "save_kdbx4"), allow(dead_code))]
    start: usize,
    end: usize,
    close_start: Option<usize>,
    #[cfg_attr(not(feature = "save_kdbx4"), allow(dead_code))]
    empty: bool,
    ordinal: usize,
    identity_key: Option<zeroize::Zeroizing<Vec<u8>>>,
    identity_uuid: Option<Uuid>,
    text: zeroize::Zeroizing<Vec<u8>>,
    child_counts: HashMap<String, usize>,
    history_owner: Option<usize>,
    history_prefix: Vec<usize>,
}

#[derive(Clone, Copy)]
enum ScanAnchorKind {
    Document,
    Meta,
    Group,
    EntryCurrent,
    EntryHistory,
}

struct ScanAnchor {
    kind: ScanAnchorKind,
    uuid: Option<Uuid>,
    owner_anchor: Option<usize>,
    history_path: Vec<usize>,
}

struct PendingUnknown {
    parent_frame: usize,
    xml: zeroize::Zeroizing<Vec<u8>>,
}

struct ScannedXml {
    frames: Vec<ScanFrame>,
    anchors: Vec<ScanAnchor>,
    pending_unknown: Vec<PendingUnknown>,
    unknown_ranges: Vec<(usize, usize)>,
}

#[derive(Clone, Eq, Hash, PartialEq)]
enum XmlAnchorLocator {
    Document,
    Meta,
    Group(Uuid),
    EntryCurrent(Uuid),
    EntryHistory { owner: Uuid, path: Vec<usize> },
}

struct CapturedXmlEntry {
    anchor: XmlAnchorLocator,
    path: Vec<PreservedXmlStep>,
    xml: zeroize::Zeroizing<Vec<u8>>,
}

struct CapturedUnknownXml {
    entries: Vec<CapturedXmlEntry>,
    sanitized: zeroize::Zeroizing<Vec<u8>>,
}

fn xml_position(reader: &quick_xml::Reader<&[u8]>, input_len: usize) -> usize {
    usize::try_from(reader.buffer_position()).unwrap_or(input_len)
}

fn new_known_frame(
    frames: &mut Vec<ScanFrame>,
    anchors: &mut Vec<ScanAnchor>,
    stack: &[usize],
    name: String,
    spec: XmlChildSpec,
    start: usize,
    end: usize,
    empty: bool,
) -> usize {
    let parent = stack.last().copied();
    let ordinal = parent.map_or(0, |parent_index| {
        let count = frames
            .get_mut(parent_index)
            .and_then(|frame| frame.child_counts.get_mut(&name));
        if let Some(count) = count {
            let ordinal = *count;
            *count = count.saturating_add(1);
            ordinal
        } else {
            if let Some(frame) = frames.get_mut(parent_index) {
                frame.child_counts.insert(name.clone(), 1);
            }
            0
        }
    });
    let anchor_self = matches!(
        spec.context,
        XmlContext::Meta | XmlContext::Group | XmlContext::Entry
    );
    let parent_context = parent.and_then(|index| frames.get(index).map(|frame| frame.context));
    let anchor_index = if anchor_self {
        let anchor = match spec.context {
            XmlContext::Meta => ScanAnchor {
                kind: ScanAnchorKind::Meta,
                uuid: None,
                owner_anchor: None,
                history_path: Vec::new(),
            },
            XmlContext::Group => ScanAnchor {
                kind: ScanAnchorKind::Group,
                uuid: None,
                owner_anchor: None,
                history_path: Vec::new(),
            },
            XmlContext::Entry if parent_context == Some(XmlContext::History) => {
                let parent_frame = parent.and_then(|index| frames.get(index));
                let owner = parent_frame
                    .and_then(|frame| frame.history_owner)
                    .unwrap_or(usize::MAX);
                let mut path = parent_frame
                    .map(|frame| frame.history_prefix.clone())
                    .unwrap_or_default();
                path.push(ordinal);
                ScanAnchor {
                    kind: ScanAnchorKind::EntryHistory,
                    uuid: None,
                    owner_anchor: Some(owner),
                    history_path: path,
                }
            }
            XmlContext::Entry => ScanAnchor {
                kind: ScanAnchorKind::EntryCurrent,
                uuid: None,
                owner_anchor: None,
                history_path: Vec::new(),
            },
            _ => ScanAnchor {
                kind: ScanAnchorKind::Document,
                uuid: None,
                owner_anchor: None,
                history_path: Vec::new(),
            },
        };
        anchors.push(anchor);
        anchors.len().saturating_sub(1)
    } else {
        parent
            .and_then(|index| frames.get(index))
            .map_or(0, |frame| frame.anchor_index)
    };
    let history_owner = if spec.context == XmlContext::History {
        let current_anchor = anchors.get(anchor_index);
        Some(
            current_anchor
                .and_then(|anchor| anchor.owner_anchor)
                .unwrap_or(anchor_index),
        )
    } else {
        None
    };
    let history_prefix = if spec.context == XmlContext::History {
        anchors
            .get(anchor_index)
            .map(|anchor| anchor.history_path.clone())
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    frames.push(ScanFrame {
        name,
        context: spec.context,
        selection: spec.selection,
        anchor_self,
        anchor_index,
        parent,
        start,
        end,
        close_start: None,
        empty,
        ordinal,
        identity_key: None,
        identity_uuid: None,
        text: zeroize::Zeroizing::new(Vec::new()),
        child_counts: HashMap::new(),
        history_owner,
        history_prefix,
    });
    frames.len().saturating_sub(1)
}

fn finish_leaf(frames: &mut [ScanFrame], anchors: &mut [ScanAnchor], frame_index: usize) {
    let Some(frame) = frames.get(frame_index) else {
        return;
    };
    let Some(parent_index) = frame.parent else {
        return;
    };
    let Some(parent) = frames.get(parent_index) else {
        return;
    };
    let parent_context = parent.context;
    let parent_is_anchor = parent.anchor_self;
    let parent_anchor_index = parent.anchor_index;
    let name = frame.name.clone();
    let text = frame.text.clone();
    match name.as_str() {
        "UUID" if matches!(parent_context, XmlContext::Group | XmlContext::Entry) => {
            if parent_is_anchor {
                if let Some(anchor) = anchors.get_mut(parent_anchor_index) {
                    anchor.uuid = parse_preserved_uuid(text.as_slice());
                }
            }
        }
        "UUID"
            if matches!(
                parent_context,
                XmlContext::CustomIcon | XmlContext::DeletedObject
            ) =>
        {
            if let Some(parent) = frames.get_mut(parent_index) {
                parent.identity_uuid = parse_preserved_uuid(text.as_slice());
            }
        }
        "Key"
            if matches!(
                parent_context,
                XmlContext::StringField | XmlContext::BinaryField | XmlContext::CustomDataItem
            ) =>
        {
            let key = preserved_key(text.as_slice());
            if let (Some(key), Some(parent)) = (key, frames.get_mut(parent_index)) {
                parent.identity_key = Some(key);
            }
        }
        _ => {}
    }
}

fn parse_preserved_uuid(text: &[u8]) -> Option<Uuid> {
    let text = std::str::from_utf8(text).ok()?;
    let text = text.trim_matches(|character| matches!(character, ' ' | '\t' | '\r' | '\n'));
    let bytes = base64_engine::STANDARD.decode(text).ok()?;
    Uuid::from_slice(&bytes).ok()
}

fn preserved_key(text: &[u8]) -> Option<zeroize::Zeroizing<Vec<u8>>> {
    let text = std::str::from_utf8(text).ok()?;
    Some(zeroize::Zeroizing::new(text.as_bytes().to_vec()))
}

fn xml_namespace_declarations(
    start: &quick_xml::events::BytesStart<'_>,
) -> Result<Vec<(String, String)>, quick_xml::Error> {
    let mut declarations = Vec::new();
    for attribute in start.attributes() {
        let attribute = attribute?;
        let key = attribute.key.as_ref();
        let prefix = if key == b"xmlns" {
            Some(String::new())
        } else {
            key.strip_prefix(b"xmlns:")
                .map(|prefix| String::from_utf8_lossy(prefix).into_owned())
        };
        if let Some(prefix) = prefix {
            declarations.push((
                prefix,
                attribute
                    .normalized_value(quick_xml::XmlVersion::Implicit1_0)?
                    .into_owned(),
            ));
        }
    }
    Ok(declarations)
}

fn qname_prefix(name: &[u8]) -> Option<&[u8]> {
    let colon = name.iter().position(|byte| *byte == b':')?;
    name.get(..colon)
}

fn scope_declares_prefix(scopes: &[Vec<(String, String)>], prefix: &str) -> bool {
    scopes
        .iter()
        .rev()
        .any(|scope| scope.iter().any(|(declared, _)| declared == prefix))
}

fn note_used_namespace(
    prefix: &str,
    scopes: &[Vec<(String, String)>],
    inherited: &HashMap<String, String>,
    required: &mut HashSet<String>,
) {
    if prefix == "xml" || prefix == "xmlns" {
        return;
    }
    if !scope_declares_prefix(scopes, prefix)
        && inherited.get(prefix).is_some_and(|value| !value.is_empty())
    {
        required.insert(prefix.to_owned());
    }
}

fn note_element_namespace_uses(
    start: &quick_xml::events::BytesStart<'_>,
    scopes: &[Vec<(String, String)>],
    inherited: &HashMap<String, String>,
    required: &mut HashSet<String>,
) -> Result<(), quick_xml::Error> {
    let name = start.name();
    let name = name.as_ref();
    if name.contains(&b':') {
        if let Some(prefix) = qname_prefix(name).and_then(|prefix| std::str::from_utf8(prefix).ok())
        {
            note_used_namespace(prefix, scopes, inherited, required);
        }
    } else if !scope_declares_prefix(scopes, "") {
        note_used_namespace("", scopes, inherited, required);
    }
    for attribute in start.attributes() {
        let attribute = attribute?;
        let key = attribute.key.as_ref();
        if key == b"xmlns" || key.starts_with(b"xmlns:") {
            continue;
        }
        if key.contains(&b':') {
            if let Some(prefix) =
                qname_prefix(key).and_then(|prefix| std::str::from_utf8(prefix).ok())
            {
                note_used_namespace(prefix, scopes, inherited, required);
            }
        }
    }
    Ok(())
}

fn required_inherited_namespaces(
    raw: &[u8],
    inherited: &HashMap<String, String>,
) -> Result<Vec<(String, String)>, quick_xml::Error> {
    use quick_xml::events::Event;

    let mut reader = quick_xml::Reader::from_reader(raw);
    let mut scopes: Vec<Vec<(String, String)>> = Vec::new();
    let mut required = HashSet::new();
    loop {
        match reader.read_event()? {
            Event::Start(start) => {
                let local = xml_namespace_declarations(&start)?;
                scopes.push(local);
                note_element_namespace_uses(&start, &scopes, inherited, &mut required)?;
            }
            Event::Empty(start) => {
                let local = xml_namespace_declarations(&start)?;
                scopes.push(local);
                note_element_namespace_uses(&start, &scopes, inherited, &mut required)?;
                scopes.pop();
            }
            Event::End(_) => {
                scopes.pop();
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let mut missing: Vec<_> = required
        .into_iter()
        .filter_map(|prefix| {
            inherited
                .get(&prefix)
                .filter(|value| !value.is_empty())
                .map(|value| (prefix, value.clone()))
        })
        .collect();
    missing.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(missing)
}

fn preserved_unknown_xml(
    data: &[u8],
    start: &quick_xml::events::BytesStart<'_>,
    start_position: usize,
    end_position: usize,
    empty: bool,
    namespace_stack: &[Vec<(String, String)>],
) -> Result<zeroize::Zeroizing<Vec<u8>>, quick_xml::Error> {
    let raw = data.get(start_position..end_position).unwrap_or_default();
    let mut inherited = HashMap::new();
    for scope in namespace_stack {
        for (prefix, value) in scope {
            inherited.insert(prefix.clone(), value.clone());
        }
    }
    let missing = required_inherited_namespaces(raw, &inherited)?;
    if missing.is_empty() {
        return Ok(zeroize::Zeroizing::new(raw.to_vec()));
    }
    let mut opening = zeroize::Zeroizing::new(Vec::with_capacity(start.len()));
    opening.extend_from_slice(&start[..]);
    for (prefix, value) in missing {
        let escaped = quick_xml::escape::escape(value.as_str());
        opening.push(b' ');
        if prefix.is_empty() {
            opening.extend_from_slice(b"xmlns=\"");
        } else {
            opening.extend_from_slice(b"xmlns:");
            opening.extend_from_slice(prefix.as_bytes());
            opening.extend_from_slice(b"=\"");
        }
        opening.extend_from_slice(escaped.as_bytes());
        opening.push(b'"');
    }
    let opening_len = start.len().saturating_add(if empty { 3 } else { 2 });
    let Some(tail) = raw.get(opening_len..) else {
        return Ok(zeroize::Zeroizing::new(raw.to_vec()));
    };
    let mut output = zeroize::Zeroizing::new(Vec::with_capacity(
        opening.len().saturating_add(tail.len()).saturating_add(3),
    ));
    output.push(b'<');
    output.extend_from_slice(opening.as_slice());
    if empty {
        output.extend_from_slice(b"/>");
    } else {
        output.push(b'>');
    }
    output.extend_from_slice(tail);
    Ok(output)
}

fn scan_xml(data: &[u8], capture_unknown: bool) -> Result<ScannedXml, quick_xml::Error> {
    use quick_xml::events::Event;

    let mut reader = quick_xml::Reader::from_reader(data);
    let mut frames = Vec::new();
    let mut anchors = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut namespace_stack: Vec<Vec<(String, String)>> = Vec::new();
    let mut pending_unknown = Vec::new();
    let mut unknown_ranges = Vec::new();

    loop {
        let event_start = xml_position(&reader, data.len());
        let event = reader.read_event()?;
        let event_end = xml_position(&reader, data.len());
        match event {
            Event::Start(start) => {
                let name = start.name();
                let name_bytes = name.as_ref();
                if stack.is_empty() && name_bytes == b"KeePassFile" {
                    let declarations = if capture_unknown {
                        xml_namespace_declarations(&start)?
                    } else {
                        Vec::new()
                    };
                    anchors.push(ScanAnchor {
                        kind: ScanAnchorKind::Document,
                        uuid: None,
                        owner_anchor: None,
                        history_path: Vec::new(),
                    });
                    frames.push(ScanFrame {
                        name: "KeePassFile".to_owned(),
                        context: XmlContext::Document,
                        selection: XmlSelection::Structural,
                        anchor_self: true,
                        anchor_index: 0,
                        parent: None,
                        start: event_start,
                        end: 0,
                        close_start: None,
                        empty: false,
                        ordinal: 0,
                        identity_key: None,
                        identity_uuid: None,
                        text: zeroize::Zeroizing::new(Vec::new()),
                        child_counts: HashMap::new(),
                        history_owner: None,
                        history_prefix: Vec::new(),
                    });
                    stack.push(0);
                    if capture_unknown {
                        namespace_stack.push(declarations);
                    }
                } else if let Some(parent_index) = stack.last().copied() {
                    let parent_context = frames
                        .get(parent_index)
                        .map(|frame| frame.context)
                        .unwrap_or(XmlContext::Scalar);
                    if let Some(spec) = recognized_child(parent_context, name_bytes) {
                        let declarations = if capture_unknown {
                            xml_namespace_declarations(&start)?
                        } else {
                            Vec::new()
                        };
                        let name = String::from_utf8_lossy(name_bytes).into_owned();
                        let frame_index = new_known_frame(
                            &mut frames,
                            &mut anchors,
                            &stack,
                            name,
                            spec,
                            event_start,
                            event_end,
                            false,
                        );
                        stack.push(frame_index);
                        if capture_unknown {
                            namespace_stack.push(declarations);
                        }
                    } else {
                        let mut depth = 1_usize;
                        loop {
                            match reader.read_event()? {
                                Event::Start(_) => depth = depth.saturating_add(1),
                                Event::End(_) => {
                                    depth = depth.saturating_sub(1);
                                    if depth == 0 {
                                        break;
                                    }
                                }
                                Event::Eof => break,
                                _ => {}
                            }
                        }
                        if capture_unknown {
                            let unknown_end = xml_position(&reader, data.len());
                            unknown_ranges.push((event_start, unknown_end));
                            if parent_context != XmlContext::Binary {
                                let xml = preserved_unknown_xml(
                                    data,
                                    &start,
                                    event_start,
                                    unknown_end,
                                    false,
                                    &namespace_stack,
                                )?;
                                pending_unknown.push(PendingUnknown {
                                    parent_frame: parent_index,
                                    xml,
                                });
                            }
                        }
                    }
                }
            }
            Event::Empty(start) => {
                let name = start.name();
                let name_bytes = name.as_ref();
                if let Some(parent_index) = stack.last().copied() {
                    let parent_context = frames
                        .get(parent_index)
                        .map(|frame| frame.context)
                        .unwrap_or(XmlContext::Scalar);
                    if let Some(spec) = recognized_child(parent_context, name_bytes) {
                        let name = String::from_utf8_lossy(name_bytes).into_owned();
                        let frame_index = new_known_frame(
                            &mut frames,
                            &mut anchors,
                            &stack,
                            name,
                            spec,
                            event_start,
                            event_end,
                            true,
                        );
                        if spec.context == XmlContext::Scalar {
                            finish_leaf(&mut frames, &mut anchors, frame_index);
                        }
                    } else if capture_unknown {
                        unknown_ranges.push((event_start, event_end));
                        if parent_context != XmlContext::Binary {
                            let xml = preserved_unknown_xml(
                                data,
                                &start,
                                event_start,
                                event_end,
                                true,
                                &namespace_stack,
                            )?;
                            pending_unknown.push(PendingUnknown {
                                parent_frame: parent_index,
                                xml,
                            });
                        }
                    }
                }
            }
            Event::End(_) => {
                if let Some(frame_index) = stack.pop() {
                    if capture_unknown {
                        namespace_stack.pop();
                    }
                    let is_leaf = if let Some(frame) = frames.get_mut(frame_index) {
                        frame.end = event_end;
                        frame.close_start = Some(event_start);
                        frame.context == XmlContext::Scalar
                    } else {
                        false
                    };
                    if is_leaf {
                        finish_leaf(&mut frames, &mut anchors, frame_index);
                    }
                }
            }
            Event::Text(text) => {
                if let Some(frame_index) = stack.last().copied() {
                    if frames
                        .get(frame_index)
                        .is_some_and(|frame| frame.context == XmlContext::Scalar)
                    {
                        let decoded = text.xml10_content()?;
                        let unescaped = quick_xml::escape::unescape(&decoded)?;
                        if let Some(frame) = frames.get_mut(frame_index) {
                            frame.text.extend_from_slice(unescaped.as_bytes());
                        }
                    }
                }
            }
            Event::CData(text) => {
                if let Some(frame_index) = stack.last().copied() {
                    if frames
                        .get(frame_index)
                        .is_some_and(|frame| frame.context == XmlContext::Scalar)
                    {
                        let decoded = text.xml10_content()?;
                        if let Some(frame) = frames.get_mut(frame_index) {
                            frame.text.extend_from_slice(decoded.as_bytes());
                        }
                    }
                }
            }
            Event::GeneralRef(reference) => {
                if let Some(frame_index) = stack.last().copied() {
                    if frames
                        .get(frame_index)
                        .is_some_and(|frame| frame.context == XmlContext::Scalar)
                    {
                        let resolved = reference.resolve_char_ref()?;
                        if let Some(frame) = frames.get_mut(frame_index) {
                            if let Some(character) = resolved {
                                let mut encoded = [0_u8; 4];
                                frame.text.extend_from_slice(
                                    character.encode_utf8(&mut encoded).as_bytes(),
                                );
                            } else {
                                let name = reference.xml10_content()?;
                                if let Some(entity) = quick_xml::escape::resolve_xml_entity(&name) {
                                    frame.text.extend_from_slice(entity.as_bytes());
                                }
                            }
                        }
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    Ok(ScannedXml {
        frames,
        anchors,
        pending_unknown,
        unknown_ranges,
    })
}

fn frame_step(frame: &ScanFrame) -> Option<PreservedXmlStep> {
    if frame.anchor_self {
        return None;
    }
    match frame.selection {
        XmlSelection::Structural => Some(PreservedXmlStep::Element(frame.name.clone())),
        XmlSelection::KeyedByKey => {
            if let Some(key) = &frame.identity_key {
                Some(PreservedXmlStep::Keyed(frame.name.clone(), key.clone()))
            } else {
                Some(PreservedXmlStep::Indexed(frame.name.clone(), frame.ordinal))
            }
        }
        XmlSelection::KeyedByUuid => {
            if let Some(uuid) = frame.identity_uuid {
                Some(PreservedXmlStep::Keyed(
                    frame.name.clone(),
                    zeroize::Zeroizing::new(uuid.as_bytes().to_vec()),
                ))
            } else {
                Some(PreservedXmlStep::Indexed(frame.name.clone(), frame.ordinal))
            }
        }
        XmlSelection::Indexed => Some(PreservedXmlStep::Indexed(frame.name.clone(), frame.ordinal)),
    }
}

fn resolved_anchor(scanned: &ScannedXml, anchor_index: usize) -> Option<XmlAnchorLocator> {
    let anchor = scanned.anchors.get(anchor_index)?;
    match anchor.kind {
        ScanAnchorKind::Document => Some(XmlAnchorLocator::Document),
        ScanAnchorKind::Meta => Some(XmlAnchorLocator::Meta),
        ScanAnchorKind::Group => anchor.uuid.map(XmlAnchorLocator::Group),
        ScanAnchorKind::EntryCurrent => anchor.uuid.map(XmlAnchorLocator::EntryCurrent),
        ScanAnchorKind::EntryHistory => {
            let owner_anchor = anchor.owner_anchor?;
            let owner = scanned.anchors.get(owner_anchor)?.uuid?;
            Some(XmlAnchorLocator::EntryHistory {
                owner,
                path: anchor.history_path.clone(),
            })
        }
    }
}

fn resolved_path(scanned: &ScannedXml, mut frame_index: usize) -> Vec<PreservedXmlStep> {
    let mut reverse = Vec::new();
    while let Some(frame) = scanned.frames.get(frame_index) {
        if frame.anchor_self {
            break;
        }
        if let Some(step) = frame_step(frame) {
            reverse.push(step);
        }
        let Some(parent) = frame.parent else {
            break;
        };
        frame_index = parent;
    }
    reverse.reverse();
    reverse
}

fn strip_unknown_xml(data: &[u8], ranges: &[(usize, usize)]) -> zeroize::Zeroizing<Vec<u8>> {
    let mut sanitized = zeroize::Zeroizing::new(Vec::with_capacity(data.len()));
    let mut cursor = 0_usize;
    for &(start, end) in ranges {
        let Some(prefix) = data.get(cursor..start) else {
            continue;
        };
        let Some(_removed) = data.get(start..end) else {
            continue;
        };
        sanitized.extend_from_slice(prefix);
        cursor = end;
    }
    if let Some(tail) = data.get(cursor..) {
        sanitized.extend_from_slice(tail);
    }
    sanitized
}

fn capture_unknown_xml(data: &[u8]) -> Result<CapturedUnknownXml, quick_xml::Error> {
    let mut scanned = scan_xml(data, true)?;
    let pending_unknown = std::mem::take(&mut scanned.pending_unknown);
    let unknown_ranges = std::mem::take(&mut scanned.unknown_ranges);
    let mut captured = Vec::new();
    for unknown in pending_unknown {
        let Some(parent) = scanned.frames.get(unknown.parent_frame) else {
            continue;
        };
        let Some(anchor) = resolved_anchor(&scanned, parent.anchor_index) else {
            continue;
        };
        let path = resolved_path(&scanned, unknown.parent_frame);
        captured.push(CapturedXmlEntry {
            anchor,
            path,
            xml: unknown.xml,
        });
    }
    Ok(CapturedUnknownXml {
        entries: captured,
        sanitized: strip_unknown_xml(data, &unknown_ranges),
    })
}

fn apply_preserved_xml(db: &mut crate::db::Database, entries: Vec<CapturedXmlEntry>) {
    for CapturedXmlEntry { anchor, path, xml } in entries {
        match anchor {
            XmlAnchorLocator::Document => db.preserved_xml.push(path, xml),
            XmlAnchorLocator::Meta => db.meta.preserved_xml.push(path, xml),
            XmlAnchorLocator::Group(uuid) => {
                if let Some(group) = db.groups.get_mut(&GroupId::from_uuid(uuid)) {
                    group.preserved_xml.push(path, xml);
                }
            }
            XmlAnchorLocator::EntryCurrent(uuid) => {
                if let Some(entry) = db.entries.get_mut(&EntryId::from_uuid(uuid)) {
                    entry.preserved_xml.push(path, xml);
                }
            }
            XmlAnchorLocator::EntryHistory {
                owner,
                path: history_path,
            } => {
                let mut entry = db.entries.get_mut(&EntryId::from_uuid(owner));
                for index in history_path {
                    entry = entry
                        .and_then(|entry| entry.history.as_mut())
                        .and_then(|history| history.entries.get_mut(index));
                }
                if let Some(entry) = entry {
                    entry.preserved_xml.push(path, xml);
                }
            }
        }
    }
}

/// Refuse a lossy tag serialization without changing the loaded database.
#[cfg(feature = "save_kdbx4")]
fn validate_tag_storage(db: &crate::db::Database) -> Result<(), DatabaseSaveError> {
    let validate = |tags: &[String]| -> Result<(), DatabaseSaveError> {
        if (tags.len() == 1 && tags[0].is_empty())
            || tags.iter().any(|tag| {
                tag.trim() != tag || tag.chars().any(|c| tags::TAG_DELIMITERS.contains(c))
            })
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Database contains tags that cannot round-trip in KDBX XML",
            )
            .into());
        }
        Ok(())
    };
    for group in db.groups.values() {
        validate(&group.tags)?;
    }
    let mut pending: Vec<&crate::db::Entry> = db.entries.values().collect();
    while let Some(entry) = pending.pop() {
        validate(&entry.tags)?;
        if let Some(history) = &entry.history {
            pending.extend(history.get_entries());
        }
    }
    Ok(())
}

#[cfg(feature = "save_kdbx4")]
fn collect_preserved_targets(db: &crate::db::Database) -> Vec<(XmlAnchorLocator, &PreservedXml)> {
    let mut targets = Vec::new();
    if !db.preserved_xml.is_empty() {
        targets.push((XmlAnchorLocator::Document, &db.preserved_xml));
    }
    if !db.meta.preserved_xml.is_empty() {
        targets.push((XmlAnchorLocator::Meta, &db.meta.preserved_xml));
    }
    for group in db.groups.values() {
        if !group.preserved_xml.is_empty() {
            targets.push((
                XmlAnchorLocator::Group(group.id().uuid()),
                &group.preserved_xml,
            ));
        }
    }
    for entry in db.entries.values() {
        let owner = entry.id().uuid();
        let mut pending = vec![(Vec::new(), entry)];
        while let Some((path, version)) = pending.pop() {
            if !version.preserved_xml.is_empty() {
                let anchor = if path.is_empty() {
                    XmlAnchorLocator::EntryCurrent(owner)
                } else {
                    XmlAnchorLocator::EntryHistory {
                        owner,
                        path: path.clone(),
                    }
                };
                targets.push((anchor, &version.preserved_xml));
            }
            if let Some(history) = &version.history {
                for (index, historical) in history.entries.iter().enumerate().rev() {
                    let mut child_path = path.clone();
                    child_path.push(index);
                    pending.push((child_path, historical));
                }
            }
        }
    }
    targets
}

#[cfg(feature = "save_kdbx4")]
#[derive(Default)]
struct MissingPreservedContainer {
    fragments: zeroize::Zeroizing<Vec<u8>>,
    children: std::collections::BTreeMap<String, MissingPreservedContainer>,
}

#[cfg(feature = "save_kdbx4")]
fn write_missing_preserved_container(
    name: &str,
    container: &MissingPreservedContainer,
    output: &mut zeroize::Zeroizing<Vec<u8>>,
) {
    output.extend_from_slice(b"<");
    output.extend_from_slice(name.as_bytes());
    output.extend_from_slice(b">");
    output.extend_from_slice(container.fragments.as_slice());
    for (child_name, child) in &container.children {
        write_missing_preserved_container(child_name, child, output);
    }
    output.extend_from_slice(b"</");
    output.extend_from_slice(name.as_bytes());
    output.extend_from_slice(b">");
}

#[cfg(feature = "save_kdbx4")]
fn missing_preserved_containers_are_structural(
    parent: XmlContext,
    missing: &[PreservedXmlStep],
) -> bool {
    let mut parent = parent;
    for step in missing {
        let PreservedXmlStep::Element(name) = step else {
            return false;
        };
        let Some(spec) = recognized_child(parent, name.as_bytes()) else {
            return false;
        };
        if matches!(
            spec.context,
            XmlContext::Document
                | XmlContext::Meta
                | XmlContext::Group
                | XmlContext::Entry
                | XmlContext::Scalar
        ) {
            return false;
        }
        parent = spec.context;
    }
    true
}

#[cfg(feature = "save_kdbx4")]
fn inject_preserved_xml(xml: &str, db: &crate::db::Database) -> Result<String, DatabaseSaveError> {
    let targets = collect_preserved_targets(db);
    if targets.is_empty() {
        return Ok(xml.to_owned());
    }
    let scanned = scan_xml(xml.as_bytes(), false).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Cannot scan serialized KDBX XML for preserved elements",
        )
    })?;
    let mut records = HashMap::new();
    for frame_index in 0..scanned.frames.len() {
        let Some(frame) = scanned.frames.get(frame_index) else {
            continue;
        };
        let Some(anchor) = resolved_anchor(&scanned, frame.anchor_index) else {
            continue;
        };
        let path = resolved_path(&scanned, frame_index);
        records.entry((anchor, path)).or_insert(frame_index);
    }

    let mut insertions: HashMap<usize, zeroize::Zeroizing<Vec<u8>>> = HashMap::new();
    let mut missing_insertions: HashMap<
        usize,
        std::collections::BTreeMap<String, MissingPreservedContainer>,
    > = HashMap::new();
    for (anchor, preserved) in targets {
        for (path, raw) in preserved.iter() {
            if let Some(frame_index) = records.get(&(anchor.clone(), path.to_vec())) {
                insertions
                    .entry(*frame_index)
                    .or_default()
                    .extend_from_slice(raw);
                continue;
            }
            for prefix_len in (0..path.len()).rev() {
                let Some(prefix) = path.get(..prefix_len) else {
                    continue;
                };
                let Some(parent_index) = records.get(&(anchor.clone(), prefix.to_vec())) else {
                    continue;
                };
                let Some(missing) = path.get(prefix_len..) else {
                    continue;
                };
                let Some(parent_context) =
                    scanned.frames.get(*parent_index).map(|frame| frame.context)
                else {
                    continue;
                };
                if missing.is_empty()
                    || !missing_preserved_containers_are_structural(parent_context, missing)
                {
                    continue;
                }
                let mut steps = missing.iter();
                let Some(PreservedXmlStep::Element(first_name)) = steps.next() else {
                    continue;
                };
                let containers = missing_insertions.entry(*parent_index).or_default();
                let mut container = containers.entry(first_name.clone()).or_default();
                for step in steps {
                    let PreservedXmlStep::Element(name) = step else {
                        break;
                    };
                    container = container.children.entry(name.clone()).or_default();
                }
                container.fragments.extend_from_slice(raw);
                break;
            }
        }
    }
    for (parent_index, containers) in missing_insertions {
        let mut rendered = zeroize::Zeroizing::new(Vec::new());
        for (name, container) in &containers {
            write_missing_preserved_container(name, container, &mut rendered);
        }
        insertions
            .entry(parent_index)
            .or_default()
            .extend_from_slice(rendered.as_slice());
    }

    struct XmlEdit {
        start: usize,
        end: usize,
        bytes: zeroize::Zeroizing<Vec<u8>>,
    }

    let mut edits = Vec::new();
    for (frame_index, content) in insertions {
        let Some(frame) = scanned.frames.get(frame_index) else {
            continue;
        };
        if frame.empty {
            let Some(opening) = xml.as_bytes().get(frame.start..frame.end) else {
                continue;
            };
            let Some(slash) = opening.iter().rposition(|byte| *byte == b'/') else {
                continue;
            };
            let Some(prefix) = opening.get(..slash) else {
                continue;
            };
            let mut replacement = zeroize::Zeroizing::new(Vec::with_capacity(
                prefix
                    .len()
                    .saturating_add(content.len())
                    .saturating_add(frame.name.len().saturating_add(4)),
            ));
            replacement.extend_from_slice(prefix);
            replacement.extend_from_slice(b">");
            replacement.extend_from_slice(content.as_slice());
            replacement.extend_from_slice(b"</");
            replacement.extend_from_slice(frame.name.as_bytes());
            replacement.extend_from_slice(b">");
            edits.push(XmlEdit {
                start: frame.start,
                end: frame.end,
                bytes: replacement,
            });
        } else if let Some(close_start) = frame.close_start {
            edits.push(XmlEdit {
                start: close_start,
                end: close_start,
                bytes: zeroize::Zeroizing::new(content.as_slice().to_vec()),
            });
        }
    }
    edits.sort_by(|left, right| right.start.cmp(&left.start));
    let mut output = zeroize::Zeroizing::new(xml.as_bytes().to_vec());
    for edit in edits {
        if edit.start > edit.end || edit.end > output.len() {
            continue;
        }
        output.splice(edit.start..edit.end, edit.bytes.iter().copied());
    }
    let output = std::str::from_utf8(output.as_slice()).map_err(|_| {
        DatabaseSaveError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Preserved KDBX XML is not valid UTF-8",
        ))
    })?;
    Ok(output.to_owned())
}

#[cfg(feature = "save_kdbx4")]
#[allow(clippy::type_complexity)]
pub fn to_xml(
    db: &crate::db::Database,
    inner_encryptor: &mut dyn Cipher,
) -> Result<(Vec<u8>, Vec<crate::db::Value<Vec<u8>>>), DatabaseSaveError> {
    // Check before constructing owned attachment/XML/protected-field copies.
    validate_tag_storage(db)?;
    let mut attachments: Vec<(usize, Value<Vec<u8>>)> = db
        .attachments
        .iter()
        .map(|(id, attachment)| (id.id(), attachment.data.clone()))
        .collect();

    attachments.sort_by_key(|(id, _)| *id);

    // In-memory IDs may have gaps after deletion. KDBX4 binary Ref values
    // address positions in this exact header array, not the original IDs.
    let dense_ids: HashMap<usize, usize> = attachments
        .iter()
        .enumerate()
        .map(|(dense, (id, _))| (*id, dense))
        .collect();
    let mut kdbx = KeePassFile::db_to_xml(db, inner_encryptor)?;
    fn remap_entry(
        entry: &mut entry::Entry,
        dense: &HashMap<usize, usize>,
    ) -> Result<(), DatabaseSaveError> {
        for field in &mut entry.binary_fields {
            field.value.value_ref = *dense.get(&field.value.value_ref).ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Entry references a missing attachment",
                )
            })?;
        }
        if let Some(history) = &mut entry.history {
            for historical in &mut history.entries {
                remap_entry(historical, dense)?;
            }
        }
        Ok(())
    }
    fn remap_group(
        group: &mut Group,
        dense: &HashMap<usize, usize>,
    ) -> Result<(), DatabaseSaveError> {
        for child in &mut group.children {
            match child {
                group::GroupOrEntry::Group(group) => remap_group(group, dense)?,
                group::GroupOrEntry::Entry(entry) => remap_entry(entry, dense)?,
            }
        }
        Ok(())
    }
    remap_group(&mut kdbx.root.group, &dense_ids)?;
    let xml = quick_xml::se::to_string_with_root("KeePassFile", &kdbx)?;
    // Validate after protected values became base64; never silently drop text.
    if xml.chars().any(|c| {
        !matches!(c, '\u{9}' | '\u{a}' | '\u{d}' | '\u{20}'..='\u{d7ff}'
            | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
    }) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Database contains a character not allowed in XML 1.0",
        )
        .into());
    }
    // Model strings are XML text, never CDATA. Character references preserve
    // CR across XML's mandatory line-ending normalization without changing
    // literal entity text or protected fields' base64 payloads.
    let xml = if xml.contains('\r') {
        xml.replace('\r', "&#xD;")
    } else {
        xml
    };
    let xml = inject_preserved_xml(&xml, db)?.into_bytes();

    let attachments = attachments.into_iter().map(|(_, data)| data).collect();

    Ok((xml, attachments))
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct KeePassFile {
    meta: Meta,
    root: Root,
}

#[cfg(feature = "save_kdbx4")]
fn plain_xml_invalid() -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "Cannot represent database as plaintext XML",
    )
}

#[cfg(feature = "save_kdbx4")]
fn write_plain_xml_leaf_prefix<W: std::io::Write, F>(
    writer: &mut quick_xml::Writer<W>,
    start: &quick_xml::events::BytesStart<'_>,
    raw: &[u8],
    render: &mut Option<F>,
) -> Result<(), DatabaseSaveError>
where
    F: FnOnce(&[u8]) -> Option<zeroize::Zeroizing<String>>,
{
    use quick_xml::events::{BytesText, Event};

    let Some(render) = render.take() else {
        return Err(plain_xml_invalid().into());
    };
    let Some(text) = render(raw) else {
        return Err(plain_xml_invalid().into());
    };
    writer.write_event(Event::Start(start.clone()))?;
    writer.write_event(Event::Text(BytesText::new(text.as_str())))?;
    Ok(())
}

#[cfg(feature = "save_kdbx4")]
fn write_plain_xml_converted_leaf<'a, W, F>(
    reader: &mut quick_xml::Reader<&'a [u8]>,
    writer: &mut quick_xml::Writer<W>,
    output_start: &quick_xml::events::BytesStart<'_>,
    render: F,
) -> Result<(), DatabaseSaveError>
where
    W: std::io::Write,
    F: FnOnce(&[u8]) -> Option<zeroize::Zeroizing<String>>,
{
    use quick_xml::events::Event;

    let mut raw = zeroize::Zeroizing::new(Vec::new());
    let mut render = Some(render);
    let mut prefix_written = false;
    let mut depth = 0_usize;
    loop {
        let event = reader.read_event().map_err(|_| plain_xml_invalid())?;
        match event {
            Event::Text(text) if !prefix_written && depth == 0 => {
                let decoded = text.xml10_content().map_err(|_| plain_xml_invalid())?;
                let unescaped =
                    quick_xml::escape::unescape(&decoded).map_err(|_| plain_xml_invalid())?;
                raw.extend_from_slice(unescaped.as_bytes());
            }
            Event::CData(text) if !prefix_written && depth == 0 => {
                let decoded = text.xml10_content().map_err(|_| plain_xml_invalid())?;
                raw.extend_from_slice(decoded.as_bytes());
            }
            Event::GeneralRef(reference) if !prefix_written && depth == 0 => {
                if let Some(character) = reference
                    .resolve_char_ref()
                    .map_err(|_| plain_xml_invalid())?
                {
                    let mut encoded = [0_u8; 4];
                    raw.extend_from_slice(character.encode_utf8(&mut encoded).as_bytes());
                } else {
                    let name = reference.xml10_content().map_err(|_| plain_xml_invalid())?;
                    if let Some(entity) = quick_xml::escape::resolve_xml_entity(&name) {
                        raw.extend_from_slice(entity.as_bytes());
                    }
                }
            }
            Event::Start(child) => {
                if !prefix_written {
                    write_plain_xml_leaf_prefix(writer, output_start, &raw, &mut render)?;
                    prefix_written = true;
                }
                writer.write_event(Event::Start(child))?;
                depth = depth.saturating_add(1);
            }
            Event::Empty(child) => {
                if !prefix_written {
                    write_plain_xml_leaf_prefix(writer, output_start, &raw, &mut render)?;
                    prefix_written = true;
                }
                writer.write_event(Event::Empty(child))?;
            }
            Event::End(end) if depth == 0 => {
                if !prefix_written {
                    write_plain_xml_leaf_prefix(writer, output_start, &raw, &mut render)?;
                }
                writer.write_event(Event::End(end))?;
                return Ok(());
            }
            Event::End(end) => {
                let Some(remaining) = depth.checked_sub(1) else {
                    return Err(plain_xml_invalid().into());
                };
                depth = remaining;
                writer.write_event(Event::End(end))?;
            }
            Event::Eof => return Err(plain_xml_invalid().into()),
            event => {
                if !prefix_written {
                    write_plain_xml_leaf_prefix(writer, output_start, &raw, &mut render)?;
                    prefix_written = true;
                }
                writer.write_event(event)?;
            }
        }
    }
}

/// PlainXml reuses the complete KDBX model and its single dense attachment map.
/// Only the controlled serializer's field protection and date encodings change;
/// arbitrary user field contents are never interpreted as XML or timestamps.
#[cfg(feature = "save_kdbx4")]
pub fn to_plain_xml(db: &crate::db::Database) -> Result<Vec<u8>, DatabaseSaveError> {
    use chrono::Datelike;
    use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
    use std::convert::TryInto;
    use zeroize::Zeroizing;

    let invalid = || {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Cannot represent database as plaintext XML",
        )
    };
    let (xml, binaries) = to_xml(db, &mut crate::crypt::ciphers::PlainCipher::new(&[])?)?;
    let xml = Zeroizing::new(xml);
    let mut reader = quick_xml::Reader::from_reader(xml.as_slice());
    let mut output = Zeroizing::new(Vec::new());
    let mut writer = quick_xml::Writer::new(&mut *output);
    writer.write_event(Event::Decl(BytesDecl::new(
        "1.0",
        Some("utf-8"),
        Some("yes"),
    )))?;
    writer.write_event(Event::Text(BytesText::new("\n")))?;
    let mut path: Vec<Vec<u8>> = Vec::new();
    let mut contexts: Vec<XmlContext> = Vec::new();
    let mut unknown_depth = 0_usize;
    let mut has_meta_binaries = false;
    let mut pending_meta_generator = false;
    loop {
        let event = reader.read_event().map_err(|_| invalid())?;
        if pending_meta_generator {
            let existing_generator = match &event {
                Event::Start(start) | Event::Empty(start) => start.name().as_ref() == b"Generator",
                _ => false,
            };
            pending_meta_generator = false;
            if !existing_generator {
                writer.write_event(Event::Start(BytesStart::new("Generator")))?;
                writer.write_event(Event::Text(BytesText::new("SecPivot")))?;
                writer.write_event(Event::End(BytesEnd::new("Generator")))?;
            }
        }
        match event {
            Event::Start(start) => {
                let name = start.name();
                if unknown_depth > 0 {
                    unknown_depth = unknown_depth.saturating_add(1);
                    writer.write_event(Event::Start(start))?;
                    continue;
                }
                if contexts.is_empty() && name.as_ref() == b"KeePassFile" {
                    path.push(name.as_ref().to_vec());
                    contexts.push(XmlContext::Document);
                    writer.write_event(Event::Start(start))?;
                    continue;
                }
                let parent_context = contexts.last().copied();
                let Some(spec) =
                    parent_context.and_then(|context| recognized_child(context, name.as_ref()))
                else {
                    unknown_depth = 1;
                    writer.write_event(Event::Start(start))?;
                    continue;
                };
                if name.as_ref() == b"Generator" && parent_context == Some(XmlContext::Meta) {
                    write_plain_xml_converted_leaf(
                        &mut reader,
                        &mut writer,
                        &BytesStart::new("Generator"),
                        |_| Some(Zeroizing::new("SecPivot".to_owned())),
                    )?;
                } else if name.as_ref() == b"Value"
                    && parent_context == Some(XmlContext::StringField)
                    && start
                        .try_get_attribute("Protected")
                        .map_err(|_| invalid())?
                        .is_some_and(|a| a.value.as_ref() == b"True")
                {
                    let mut value = BytesStart::new("Value");
                    value.push_attribute(("ProtectInMemory", "True"));
                    write_plain_xml_converted_leaf(&mut reader, &mut writer, &value, |raw| {
                        let bytes = Zeroizing::new(base64_engine::STANDARD.decode(raw).ok()?);
                        let text = std::str::from_utf8(bytes.as_slice()).ok()?;
                        Some(Zeroizing::new(text.to_owned()))
                    })?;
                } else if plain_timestamp_path(&path, name.as_ref()) {
                    write_plain_xml_converted_leaf(&mut reader, &mut writer, &start, |raw| {
                        let bytes: [u8; 8] =
                            base64_engine::STANDARD.decode(raw).ok()?.try_into().ok()?;
                        let time = chrono::Duration::try_seconds(i64::from_le_bytes(bytes))
                            .and_then(|duration| {
                                timestamp::get_epoch_baseline().checked_add_signed(duration)
                            })
                            .filter(|t| (1..=9999).contains(&t.date().year()))?;
                        Some(Zeroizing::new(
                            time.format("%Y-%m-%dT%H:%M:%SZ").to_string(),
                        ))
                    })?;
                } else {
                    let meta = spec.context == XmlContext::Meta;
                    if spec.context == XmlContext::Binaries {
                        has_meta_binaries = true;
                    }
                    path.push(name.as_ref().to_vec());
                    contexts.push(spec.context);
                    writer.write_event(Event::Start(start))?;
                    if meta {
                        pending_meta_generator = true;
                    }
                }
            }
            Event::End(end) => {
                if unknown_depth > 0 {
                    unknown_depth = unknown_depth.saturating_sub(1);
                    writer.write_event(Event::End(end))?;
                    continue;
                }
                if path.len() == 2 && end.name().as_ref() == b"Meta" {
                    if !has_meta_binaries {
                        writer.write_event(Event::Start(BytesStart::new("Binaries")))?;
                        write_plain_xml_binaries(&mut writer, &binaries)?;
                        writer.write_event(Event::End(BytesEnd::new("Binaries")))?;
                    }
                } else if path.len() == 3
                    && path.get(1).map(Vec::as_slice) == Some(b"Meta")
                    && path.get(2).map(Vec::as_slice) == Some(b"Binaries")
                    && end.name().as_ref() == b"Binaries"
                {
                    write_plain_xml_binaries(&mut writer, &binaries)?;
                }
                path.pop();
                contexts.pop();
                writer.write_event(Event::End(end))?;
            }
            Event::Empty(start) if unknown_depth > 0 => {
                writer.write_event(Event::Empty(start))?;
            }
            Event::Empty(start)
                if start.name().as_ref() == b"Generator"
                    && contexts.last() == Some(&XmlContext::Meta) =>
            {
                writer.write_event(Event::Start(BytesStart::new("Generator")))?;
                writer.write_event(Event::Text(BytesText::new("SecPivot")))?;
                writer.write_event(Event::End(BytesEnd::new("Generator")))?;
            }
            Event::Empty(start)
                if start.name().as_ref() == b"Value"
                    && contexts.last() == Some(&XmlContext::StringField)
                    && start
                        .try_get_attribute("Protected")
                        .map_err(|_| invalid())?
                        .is_some_and(|a| a.value.as_ref() == b"True") =>
            {
                let mut value = BytesStart::new("Value");
                value.push_attribute(("ProtectInMemory", "True"));
                writer.write_event(Event::Empty(value))?;
            }
            Event::Empty(start)
                if start.name().as_ref() == b"Binaries"
                    && contexts.last() == Some(&XmlContext::Meta) =>
            {
                has_meta_binaries = true;
                if binaries.is_empty() {
                    writer.write_event(Event::Empty(start))?;
                } else {
                    writer.write_event(Event::Start(start.clone()))?;
                    write_plain_xml_binaries(&mut writer, &binaries)?;
                    writer.write_event(Event::End(start.to_end()))?;
                }
            }
            Event::Eof => break,
            event => writer.write_event(event)?,
        }
    }
    writer.write_event(Event::Text(BytesText::new("\n")))?;
    drop(writer);
    let text =
        Zeroizing::new(String::from_utf8(std::mem::take(&mut *output)).map_err(|_| invalid())?);
    if text.chars().any(|c| {
        !matches!(c, '\u{9}' | '\u{a}' | '\u{d}' | '\u{20}'..='\u{d7ff}'
        | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
    }) {
        return Err(invalid().into());
    }
    Ok(text.replace('\r', "&#13;").into_bytes())
}

#[cfg(feature = "save_kdbx4")]
fn write_plain_xml_binaries<W: std::io::Write>(
    writer: &mut quick_xml::Writer<W>,
    binaries: &[crate::db::Value<Vec<u8>>],
) -> Result<(), DatabaseSaveError> {
    use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};

    for (id, binary) in binaries.iter().enumerate() {
        let mut start = BytesStart::new("Binary");
        let id = id.to_string();
        start.push_attribute(("ID", id.as_str()));
        start.push_attribute(("Compressed", "False"));
        writer.write_event(Event::Start(start))?;
        let encoded = zeroize::Zeroizing::new(base64_engine::STANDARD.encode(binary.get()));
        writer.write_event(Event::Text(BytesText::new(&encoded)))?;
        writer.write_event(Event::End(BytesEnd::new("Binary")))?;
    }
    Ok(())
}

#[cfg(feature = "save_kdbx4")]
fn plain_timestamp_path(path: &[Vec<u8>], name: &[u8]) -> bool {
    match path.last().map(Vec::as_slice) {
        Some(b"Times") => matches!(
            name,
            b"CreationTime"
                | b"LastModificationTime"
                | b"LastAccessTime"
                | b"ExpiryTime"
                | b"LocationChanged"
        ),
        Some(b"Meta") => matches!(
            name,
            b"DatabaseNameChanged"
                | b"DatabaseDescriptionChanged"
                | b"DefaultUserNameChanged"
                | b"MasterKeyChanged"
                | b"RecycleBinChanged"
                | b"EntryTemplatesGroupChanged"
                | b"SettingsChanged"
        ),
        Some(b"Icon") => name == b"LastModificationTime",
        Some(b"Item") => name == b"LastModificationTime",
        Some(b"DeletedObject") => name == b"DeletionTime",
        _ => false,
    }
}

impl KeePassFile {
    /// Convert from XML representation to database representation.
    fn xml_to_db(
        mut self,
        inner_decryptor: &mut dyn Cipher,
        header_attachments: &[Value<Vec<u8>>],
    ) -> Result<crate::db::Database, UnprotectError> {
        let mut db =
            crate::db::Database::new_with_root_id(GroupId::from_uuid(self.root.group.uuid.0));

        let mut attachments = HashMap::new();

        // convert header attachments (KDBX4-style) to database attachments
        for (i, header_attachment) in header_attachments.iter().enumerate() {
            let attachment = crate::db::Attachment {
                id: crate::db::AttachmentId::new(i),
                entries: HashSet::new(),
                data: header_attachment.clone(),
            };
            attachments.insert(attachment.id, attachment);
        }

        // convert XML attachments (KDBX3-style) to database attachments
        if let Some(binaries) = self.meta.binaries.take() {
            for binary in binaries.binaries {
                let id = crate::db::AttachmentId::next_free(&db);
                let data = binary.xml_to_db(inner_decryptor)?;

                attachments.insert(
                    id,
                    crate::db::Attachment {
                        id,
                        entries: HashSet::new(),
                        data,
                    },
                );
            }
        }

        let custom_icons = self
            .meta
            .custom_icons
            .take()
            .map(|ci| {
                ci.icons
                    .into_iter()
                    .map(|icon| {
                        let ci: crate::db::CustomIcon = icon.into();
                        (ci.id, ci)
                    })
                    .collect()
            })
            .unwrap_or_default();

        db.meta = self.meta.into();

        db.deleted_objects = self
            .root
            .deleted_objects
            .map(|del_objs| {
                del_objs
                    .objects
                    .into_iter()
                    .map(|obj| (obj.uuid.0, obj.deletion_time.map(|ts| ts.time)))
                    .collect()
            })
            .unwrap_or_default();

        self.root.group.xml_to_db_handle(
            db.root_mut(),
            &attachments,
            &custom_icons,
            inner_decryptor,
        )?;

        db.attachments = attachments;
        db.custom_icons = custom_icons;
        db.rebuild_attachment_references();

        Ok(db)
    }

    /// Convert from database representation to XML representation.
    #[cfg(feature = "save_kdbx4")]
    fn db_to_xml(
        db: &crate::db::Database,
        inner_cipher: &mut dyn Cipher,
    ) -> Result<Self, CryptographyError> {
        use crate::format::xml_db::meta::Icon;

        let group = Group::db_to_xml(db.root(), inner_cipher)?;

        let mut meta: Meta = db.meta.clone().into();
        meta.custom_icons.get_or_insert_default().icons =
            db.custom_icons.values().cloned().map(Icon::from).collect();

        let deleted_objects = if db.deleted_objects.is_empty() {
            None
        } else {
            Some(DeletedObjects {
                objects: db
                    .deleted_objects
                    .iter()
                    .map(|(uuid, deletion_time)| DeletedObject {
                        uuid: UUID(*uuid),
                        deletion_time: deletion_time.map(Timestamp::from),
                    })
                    .collect(),
            })
        };

        Ok(KeePassFile {
            meta,
            root: Root {
                group,
                deleted_objects,
            },
        })
    }
}

/// A UUID deserialized from a Base64 string.
#[allow(clippy::upper_case_acronyms)] // Keep the name consistent with KeePass XML schema
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct UUID(Uuid);

impl<'de> Deserialize<'de> for UUID {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let input = String::deserialize(deserializer)?;

        let v = base64_engine::STANDARD
            .decode(input)
            .map_err(serde::de::Error::custom)?;

        let uuid = Uuid::from_slice(&v).map_err(serde::de::Error::custom)?;
        Ok(UUID(uuid))
    }
}

impl Serialize for UUID {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let b64 = base64_engine::STANDARD.encode(self.0.as_bytes());
        serializer.serialize_str(&b64)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Root {
    #[serde(rename = "Group")]
    pub group: Group,

    #[serde(default, rename = "DeletedObjects")]
    pub deleted_objects: Option<DeletedObjects>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeletedObjects {
    #[serde(default, rename = "DeletedObject")]
    pub objects: Vec<DeletedObject>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeletedObject {
    #[serde(rename = "UUID")]
    uuid: UUID,

    #[serde(
        default,
        rename = "DeletionTime",
        alias = "deletion_time",
        with = "cs_opt_string"
    )]
    deletion_time: Option<Timestamp>,
}

#[allow(clippy::unwrap_used)]
#[cfg(test)]
mod tests {
    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_tag_storage_refuses_every_lossy_case_in_modeled_and_nested_locations() {
        for location in [
            "root",
            "child",
            "current",
            "history",
            "nested",
            "disconnected",
        ] {
            for tags in [
                vec!["sensitive-comma,tag"],
                vec!["sensitive-semi;tag"],
                vec!["sensitive-tab\ttag"],
                vec![" leading"],
                vec!["trailing "],
                vec!["\u{0085}trim"],
                vec![""],
            ] {
                let mut db = crate::db::Database::new();
                let root = db.root().id();
                let child = db.root_mut().add_group().id();
                let id = db.group_mut(child).unwrap().add_entry().id();
                db.entry_mut(id)
                    .unwrap()
                    .set_protected("Password", "synthetic-protected");
                db.entry_mut(id)
                    .unwrap()
                    .add_attachment("data", crate::db::Value::protected(vec![1, 255]));
                let tags: Vec<String> = tags.into_iter().map(str::to_owned).collect();
                match location {
                    "root" => db.group_mut(root).unwrap().tags = tags,
                    "child" => db.group_mut(child).unwrap().tags = tags,
                    "current" => db.entry_mut(id).unwrap().tags = tags,
                    "history" | "nested" => {
                        let mut old = db.entries[&id].clone();
                        old.history = None;
                        if location == "nested" {
                            let mut nested = old.clone();
                            nested.tags = tags;
                            old.history = Some(crate::db::History {
                                entries: vec![nested],
                            });
                        } else {
                            old.tags = tags;
                        }
                        db.entries.get_mut(&id).unwrap().history =
                            Some(crate::db::History { entries: vec![old] });
                    }
                    "disconnected" => {
                        db.group_mut(child).unwrap().tags = tags;
                        db.groups.get_mut(&root).unwrap().groups.clear();
                    }
                    _ => unreachable!(),
                }
                let before = db.clone();
                let error = db.export_plain_xml().unwrap_err().to_string();
                assert!(error.contains("Database contains tags that cannot round-trip in KDBX XML"));
                assert!(!error.contains("sensitive-"));
                assert_eq!(db, before, "{location}");
            }
        }
    }

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_tag_storage_valid_lists_preserve_literal_order_duplicates_and_empty_elements() {
        let lists = [
            vec![],
            vec!["two words"],
            vec!["Case", "case", "Case"],
            vec!["", "x", ""],
            vec!["", ""],
            vec!["a\u{00a0}b", "中文😀", "interior space"],
        ];
        for tags in lists {
            let mut db = crate::db::Database::new();
            let id = db.root_mut().add_entry().id();
            let tags: Vec<String> = tags.into_iter().map(str::to_owned).collect();
            db.entry_mut(id).unwrap().tags = tags.clone();
            db.root_mut().tags = tags;
            let before = db.clone();
            assert!(validate_tag_storage(&db).is_ok());
            let xml = db.export_plain_xml().unwrap();
            assert!(!xml.is_empty());
            assert_eq!(db, before);
        }
    }

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_plain_xml_keeps_empty_protected_and_literal_date_named_fields() {
        let mut db = crate::db::Database::new();
        let mut root = db.root_mut();
        let mut entry = root.add_entry();
        entry.set_protected("Password", "");
        entry.set_protected("CreationTime", " \r\n&<😀\t ");
        entry.set_unprotected("MasterKeyChanged", "not a timestamp");
        drop(entry);
        drop(root);
        let before = db.clone();
        let xml = String::from_utf8(db.export_plain_xml().unwrap()).unwrap();
        assert!(xml.contains("<Value ProtectInMemory=\"True\"/>"));
        assert!(xml.contains(" &#13;\n&amp;&lt;😀\t "));
        assert!(xml.contains("not a timestamp"));
        assert!(!xml.contains(" Protected="));
        assert_eq!(db, before);
    }

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_plain_xml_rejects_invalid_historical_secret_without_mutation() {
        let mut db = crate::db::Database::new();
        let id = db.root_mut().add_entry().id();
        db.entry_mut(id)
            .unwrap()
            .set_protected("Password", "synthetic\u{0000}");
        db.entry_mut(id).unwrap().edit_tracking(|e| {
            e.set_protected("Password", "valid");
        });
        let before = db.clone();
        assert!(db.export_plain_xml().is_err());
        assert_eq!(db, before);
    }

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_plain_xml_rejects_missing_current_or_historical_binary() {
        for historical in [false, true] {
            let mut db = crate::db::Database::new();
            let id = db.root_mut().add_entry().id();
            let binary = db
                .entry_mut(id)
                .unwrap()
                .add_attachment("synthetic.bin", crate::db::Value::protected(vec![0, 255]))
                .id();
            if historical {
                db.entry_mut(id).unwrap().edit_tracking(|e| {
                    e.as_mut().remove_attachment_by_name("synthetic.bin");
                });
            }
            db.attachments.remove(&binary);
            let before = db.clone();
            assert!(db.export_plain_xml().is_err());
            assert_eq!(db, before);
        }
    }

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_plain_xml_rejects_dates_outside_official_range() {
        let mut db = crate::db::Database::new();
        db.meta.master_key_changed = Some(
            chrono::NaiveDate::from_ymd_opt(10000, 1, 1)
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap(),
        );
        let before = db.clone();
        assert!(db.export_plain_xml().is_err());
        assert_eq!(db, before);
    }

    use super::*;

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_unknown_xml_follows_modeled_objects_and_roundtrips() {
        const FUTURE_DOCUMENT: &str = r#"<FutureDocument xmlns:ext="urn:future" ext:mode="keep"><ext:Nested>literal &amp; text</ext:Nested><![CDATA[synthetic-cdata]]></FutureDocument>"#;
        const FUTURE_META: &str = r#"<FutureMeta><Meta><Generator>literal-not-secpivot</Generator><Binaries><FutureNestedBinary/></Binaries></Meta><Keep>meta</Keep></FutureMeta>"#;
        const FUTURE_GROUP_TIME: &str = r#"<FutureGroupTime><Times><CreationTime>not-base64</CreationTime></Times></FutureGroupTime>"#;
        const FUTURE_STRING: &str = r#"<FutureString><String><Value Protected="True">literal-not-base64</Value></String></FutureString>"#;
        const FRAGMENTS: &[&str] = &[
            FUTURE_DOCUMENT,
            FUTURE_META,
            "<FutureProtection/>",
            "<FutureIcon/>",
            "<FutureMetaItem/>",
            "<FutureBinary/>",
            "<FutureRoot/>",
            r#"<rel:FutureGroup xmlns:rel="urn:relative"/>"#,
            FUTURE_GROUP_TIME,
            "<FutureGroupItem/>",
            "<FutureEntry/>",
            FUTURE_STRING,
            "<FutureTime/>",
            "<FutureAutoType/>",
            "<FutureAssociation/>",
            "<FutureEntryItem/>",
            "<FutureHistory/>",
            "<FutureHistoryEntry/>",
            "<FutureDeleted/>",
        ];
        let input = r#"<KeePassFile>
            <FutureDocument xmlns:ext="urn:future" ext:mode="keep"><ext:Nested>literal &amp; text</ext:Nested><![CDATA[synthetic-cdata]]></FutureDocument>
            <Meta>
                <Generator>Synthetic</Generator>
                <FutureMeta><Meta><Generator>literal-not-secpivot</Generator><Binaries><FutureNestedBinary/></Binaries></Meta><Keep>meta</Keep></FutureMeta>
                <MemoryProtection><ProtectPassword>True</ProtectPassword><FutureProtection/></MemoryProtection>
                <CustomIcons><Icon><UUID>oaKjpLGywcLR0tPU1dbX2A==</UUID><Data>AQIDBA==</Data><Name>synthetic</Name><FutureIcon/></Icon></CustomIcons>
                <Binaries><FutureBinary/></Binaries>
                <CustomData><Item><Key>meta-key</Key><Value>meta-value</Value><FutureMetaItem/></Item></CustomData>
            </Meta>
            <Root>
                <FutureRoot/>
                <Group xmlns:rel="urn:relative">
                    <UUID>AAAAAAAAAAAAAAAAAAAAAA==</UUID>
                    <Name>Root</Name>
                    <rel:FutureGroup/>
                    <Times><FutureGroupTime><Times><CreationTime>not-base64</CreationTime></Times></FutureGroupTime></Times>
                    <CustomData><Item><Key>group-key</Key><Value>group-value</Value><FutureGroupItem/></Item></CustomData>
                    <Entry>
                        <UUID>AQEBAQEBAQEBAQEBAQEBAQ==</UUID>
                        <FutureEntry/>
                        <Times><FutureTime/></Times>
                        <String><Key>Title</Key><Value>Example</Value><FutureString><String><Value Protected="True">literal-not-base64</Value></String></FutureString></String>
                        <AutoType><Enabled>True</Enabled><Association><Window>Example</Window><KeystrokeSequence>{USERNAME}{ENTER}</KeystrokeSequence><FutureAssociation/></Association><FutureAutoType/></AutoType>
                        <CustomData><Item><Key>entry-key</Key><Value>entry-value</Value><FutureEntryItem/></Item></CustomData>
                        <History>
                            <FutureHistory/>
                            <Entry><UUID>AgICAgICAgICAgICAgICAg==</UUID><FutureHistoryEntry/></Entry>
                        </History>
                    </Entry>
                </Group>
                <DeletedObjects><DeletedObject><UUID>30lsaI9KSYefuJb0PHSRiw==</UUID><FutureDeleted/></DeletedObject></DeletedObjects>
            </Root>
        </KeePassFile>"#;
        let mut cipher = crate::config::InnerCipherConfig::Plain
            .get_cipher(&[])
            .unwrap();
        let mut parsed = parse_xml(input.as_bytes(), &[], &mut *cipher).unwrap();
        let debug = format!("{parsed:?}");
        assert!(!debug.contains("Future"));
        let entry_id = crate::db::EntryId::from_uuid(Uuid::from_bytes([1; 16]));
        parsed
            .entry_mut(entry_id)
            .unwrap()
            .set_unprotected("Other", "second field");
        parsed.entry_mut(entry_id).unwrap().add_attachment(
            "synthetic.bin",
            crate::db::Value::unprotected(vec![1, 2, 3, 4]),
        );

        let (xml, attachments) = to_xml(&parsed, &mut *cipher).unwrap();
        let xml = String::from_utf8(xml).unwrap();
        for fragment in FRAGMENTS {
            assert_eq!(
                xml.matches(*fragment).count(),
                1,
                "missing preserved fragment {fragment}"
            );
        }
        let marker = xml.find("<FutureString>").unwrap();
        let before = xml.get(..marker).unwrap();
        let string_start = before.rfind("<String>").unwrap();
        let string_tail = xml.get(string_start..).unwrap();
        let string_end = string_tail.find("</String>").unwrap();
        let string_block = string_tail.get(..string_end).unwrap();
        assert!(string_block.contains("<Key>Title</Key>"));
        assert!(!string_block.contains("<Key>Other</Key>"));

        let reopened = parse_xml(xml.as_bytes(), &attachments, &mut *cipher).unwrap();
        assert_eq!(parsed, reopened);
        let (second_xml, _) = to_xml(&reopened, &mut *cipher).unwrap();
        let second_xml = String::from_utf8(second_xml).unwrap();
        for fragment in FRAGMENTS {
            assert_eq!(second_xml.matches(*fragment).count(), 1);
        }

        let mut duplicated = parsed.clone();
        duplicated.duplicate_entry(entry_id, true).unwrap();
        let (duplicated_xml, _) = to_xml(&duplicated, &mut *cipher).unwrap();
        let duplicated_xml = String::from_utf8(duplicated_xml).unwrap();
        assert_eq!(duplicated_xml.matches("<FutureEntry/>").count(), 2);
        assert_eq!(duplicated_xml.matches("<FutureHistoryEntry/>").count(), 2);

        let mut pruned = parsed.clone();
        pruned
            .entry_mut(entry_id)
            .unwrap()
            .history
            .as_mut()
            .unwrap()
            .retain_indices(|_| false);
        let (pruned_xml, _) = to_xml(&pruned, &mut *cipher).unwrap();
        let pruned_xml = String::from_utf8(pruned_xml).unwrap();
        assert!(pruned_xml.contains("<FutureHistory/>"));
        assert!(!pruned_xml.contains("<FutureHistoryEntry/>"));

        let plain = String::from_utf8(parsed.export_plain_xml().unwrap()).unwrap();
        for marker in [
            "<FutureDocument",
            "<rel:FutureGroup",
            "<FutureString>",
            "<FutureHistoryEntry/>",
            "<FutureRoot/>",
        ] {
            assert!(plain.contains(marker), "plain XML lost {}", marker);
        }
        assert!(plain.contains(FUTURE_META));
        assert!(plain.contains(FUTURE_GROUP_TIME));
        assert!(plain.contains(FUTURE_STRING));
        let without_nested_meta = plain.replace(FUTURE_META, "");
        assert_eq!(without_nested_meta.matches("<Binaries>").count(), 1);
        assert_eq!(without_nested_meta.matches("</Binaries>").count(), 1);
        assert_eq!(plain.matches("<FutureBinary/>").count(), 1);
        assert_eq!(plain.matches("<Binary ID=\"0\"").count(), 1);
    }

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_unknown_xml_rebuilds_an_omitted_structural_container() {
        let mut db = crate::db::Database::new();
        let entry_id = db.root_mut().add_entry().id();
        db.entries.get_mut(&entry_id).unwrap().preserved_xml.push(
            vec![PreservedXmlStep::Element("AutoType".to_owned())],
            zeroize::Zeroizing::new(
                b"<FutureExtension mode=\"keep\"><Nested/></FutureExtension>".to_vec(),
            ),
        );
        db.entries.get_mut(&entry_id).unwrap().preserved_xml.push(
            vec![PreservedXmlStep::Element("AutoType".to_owned())],
            zeroize::Zeroizing::new(b"<FutureSibling/>".to_vec()),
        );
        db.entries.get_mut(&entry_id).unwrap().preserved_xml.push(
            vec![
                PreservedXmlStep::Element("AutoType".to_owned()),
                PreservedXmlStep::Element("DefaultSequence".to_owned()),
            ],
            zeroize::Zeroizing::new(b"<FutureScalar/>".to_vec()),
        );
        let debug = format!("{db:?}");
        assert!(!debug.contains("FutureExtension"));
        let mut cipher = crate::config::InnerCipherConfig::Plain
            .get_cipher(&[])
            .unwrap();
        let (xml, _) = to_xml(&db, &mut *cipher).unwrap();
        let xml = String::from_utf8(xml).unwrap();
        assert_eq!(xml.matches("<AutoType>").count(), 1);
        assert!(xml.contains(
            "<AutoType><FutureExtension mode=\"keep\"><Nested/></FutureExtension><FutureSibling/></AutoType>"
        ));
        assert!(!xml.contains("FutureScalar"));
        assert!(!xml.contains("redacted&gt;"));
    }

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_plain_xml_keeps_unknown_children_of_transformed_scalars() {
        let mut db = crate::db::Database::new();
        db.meta.generator = Some("synthetic-generator".to_owned());
        db.meta.preserved_xml.push(
            vec![PreservedXmlStep::Element("Generator".to_owned())],
            zeroize::Zeroizing::new(b"<FutureGenerator/>".to_vec()),
        );
        let entry_id = db.root_mut().add_entry().id();
        {
            let mut entry = db.entry_mut(entry_id).unwrap();
            entry.set_protected("Password", "plain-secret");
            entry.times.creation = Some(
                chrono::NaiveDate::from_ymd_opt(2024, 1, 2)
                    .unwrap()
                    .and_hms_opt(3, 4, 5)
                    .unwrap(),
            );
            entry.preserved_xml.push(
                vec![
                    PreservedXmlStep::Keyed(
                        "String".to_owned(),
                        zeroize::Zeroizing::new(b"Password".to_vec()),
                    ),
                    PreservedXmlStep::Element("Value".to_owned()),
                ],
                zeroize::Zeroizing::new(b"<FutureProtected/>".to_vec()),
            );
            entry.preserved_xml.push(
                vec![
                    PreservedXmlStep::Element("Times".to_owned()),
                    PreservedXmlStep::Element("CreationTime".to_owned()),
                ],
                zeroize::Zeroizing::new(b"<FutureTimestamp/>".to_vec()),
            );
        }

        let plain = String::from_utf8(to_plain_xml(&db).unwrap()).unwrap();
        assert!(plain.contains("<Generator>SecPivot<FutureGenerator/></Generator>"));
        assert!(plain
            .contains("<Value ProtectInMemory=\"True\">plain-secret<FutureProtected/></Value>"));
        assert!(
            plain.contains("<CreationTime>2024-01-02T03:04:05Z<FutureTimestamp/></CreationTime>")
        );
    }

    #[derive(Serialize, Deserialize)]
    struct Test<T>(T);

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_kdbx_scalar_writer_rejects_illegal_text_and_keys() {
        for scalar in [0u32, 1, 8, 11, 12, 14, 31, 0xfffe, 0xffff] {
            let text = format!("synthetic{}tail", char::from_u32(scalar).unwrap());
            for location in ["value", "key", "group", "meta"] {
                let mut db = crate::Database::new();
                match location {
                    "group" => db.root_mut().name = text.clone(),
                    "meta" => db.meta.database_description = Some(text.clone()),
                    _ => {
                        let mut root = db.root_mut();
                        let mut entry = root.add_entry();
                        if location == "key" {
                            entry.set_protected(&text, "synthetic");
                        } else {
                            entry.set_unprotected("Notes", &text);
                        }
                    }
                }
                let mut cipher = crate::config::InnerCipherConfig::Plain
                    .get_cipher(&[])
                    .unwrap();
                let error = to_xml(&db, &mut *cipher).unwrap_err().to_string();
                assert!(error.contains("not allowed in XML 1.0"));
                assert!(!error.contains(&text));
            }
        }
    }

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_kdbx_scalar_writer_keeps_legal_and_protected_text() {
        for scalar in [
            0u32, 1, 8, 11, 12, 14, 31, 0xfffe, 0xffff, 9, 10, 13, 0x85, 0x1fffe, 0x10ffff,
        ] {
            let secret = format!("synthetic{}tail", char::from_u32(scalar).unwrap());
            let plain = if [9, 10, 13, 0x85, 0x1fffe, 0x10ffff].contains(&scalar) {
                secret.as_str()
            } else {
                "synthetic ordinary"
            };
            let mut db = crate::Database::new();
            let id = {
                let mut root = db.root_mut();
                let mut entry = root.add_entry();
                entry.set_unprotected("Notes", plain);
                entry.set_protected("Password", &secret);
                entry.id()
            };
            let mut cipher = crate::config::InnerCipherConfig::Plain
                .get_cipher(&[])
                .unwrap();
            let (xml, attachments) = to_xml(&db, &mut *cipher).unwrap();
            let loaded = parse_xml(&xml, &attachments, &mut *cipher).unwrap();
            let entry = loaded.entry(id).unwrap();
            assert_eq!(entry.get("Notes"), Some(plain));
            assert_eq!(entry.fields["Password"].get(), &secret);
            assert!(entry.fields["Password"].is_protected());
        }
    }

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn secpivot_kdbx_carriage_serializer_preserves_text_and_literal_entities() {
        let expected = "synthetic\r\nline\rtab\t😀";
        let mut db = crate::Database::new();
        let id = {
            let mut root = db.root_mut();
            let mut entry = root.add_entry();
            entry.set_unprotected("Plain\r\nkey", expected);
            entry.set_unprotected("Literal", "literal &#xD; &amp; <tag>");
            entry.set_protected("Protected", expected);
            entry.id()
        };
        let mut cipher = crate::config::InnerCipherConfig::Plain
            .get_cipher(&[])
            .unwrap();
        let (xml, attachments) = to_xml(&db, &mut *cipher).unwrap();
        assert!(
            !xml.contains(&b'\r'),
            "literal CR would normalize on XML read"
        );
        assert!(std::str::from_utf8(&xml).unwrap().contains("&#xD;"));
        let parsed = parse_xml(&xml, &attachments, &mut *cipher).unwrap();
        let entry = parsed.entry(id).unwrap();
        assert_eq!(entry.get("Plain\r\nkey"), Some(expected));
        assert_eq!(entry.get("Literal"), Some("literal &#xD; &amp; <tag>"));
        assert_eq!(entry.get("Protected"), Some(expected));
        assert!(entry.fields["Protected"].is_protected());
    }

    #[test]
    fn secpivot_kdbx_carriage_reader_keeps_entity_and_standard_normalization_semantics() {
        let xml = r#"<KeePassFile><Meta/><Root><Group><UUID>AAAAAAAAAAAAAAAAAAAAAA==</UUID><Name>Root</Name>
            <Entry><UUID>AQEBAQEBAQEBAQEBAQEBAQ==</UUID>
                <String><Key>Reference</Key><Value>synthetic&#xD;&#xA;line&#xD;tail</Value></String>
                <String><Key>Literal</Key><Value>literal &amp;#xD;</Value></String>
            </Entry></Group></Root></KeePassFile>"#;
        let mut cipher = crate::config::InnerCipherConfig::Plain
            .get_cipher(&[])
            .unwrap();
        let parsed = parse_xml(xml.as_bytes(), &[], &mut *cipher).unwrap();
        let root = parsed.root();
        let entry = root.entries().next().unwrap();
        assert_eq!(entry.get("Reference"), Some("synthetic\r\nline\rtail"));
        assert_eq!(entry.get("Literal"), Some("literal &#xD;"));
        let raw = xml.replace(
            "synthetic&#xD;&#xA;line&#xD;tail",
            "synthetic\r\nline\rtail",
        );
        let normalized = parse_xml(raw.as_bytes(), &[], &mut *cipher).unwrap();
        let root = normalized.root();
        let entry = root.entries().next().unwrap();
        assert_eq!(entry.get("Reference"), Some("synthetic\nline\ntail"));
    }

    #[test]
    fn test_deserialize_uuid() {
        let uuid_str = "AAECAwQFBgcICQoLDA0ODw==";
        let uuid: UUID = quick_xml::de::from_str(uuid_str).unwrap();
        assert_eq!(
            uuid.0.as_bytes(),
            &[
                0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
                0x0e, 0x0f
            ]
        );
    }

    #[test]
    fn test_serialize_uuid() {
        let uuid = UUID(Uuid::from_bytes([
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f,
        ]));
        let serialized = quick_xml::se::to_string(&Test(uuid)).unwrap();
        assert_eq!(serialized, "<Test>AAECAwQFBgcICQoLDA0ODw==</Test>");
    }

    #[test]
    fn test_serialize_deleted_object_deletion_time() {
        let deleted_object = DeletedObject {
            uuid: UUID(Uuid::nil()),
            deletion_time: Some(Timestamp::new_iso8601(
                chrono::NaiveDateTime::parse_from_str("2026-08-15T12:34:56", "%Y-%m-%dT%H:%M:%S")
                    .unwrap(),
            )),
        };

        let serialized =
            quick_xml::se::to_string_with_root("DeletedObject", &deleted_object).unwrap();

        assert!(serialized.contains("<DeletionTime>"));
        assert!(!serialized.contains("<deletion_time>"));
    }

    #[test]
    fn test_deserialize_legacy_deleted_object_deletion_time() {
        let deleted_object: DeletedObject = quick_xml::de::from_str(
            "<DeletedObject><UUID>AAAAAAAAAAAAAAAAAAAAAA==</UUID><deletion_time>2026-08-15T12:34:56Z</deletion_time></DeletedObject>",
        )
        .unwrap();

        assert!(deleted_object.deletion_time.is_some());
    }

    #[cfg(feature = "save_kdbx4")]
    #[test]
    fn test_serialize_deletion_time_mode() {
        let xml = r#"<KeePassFile>
            <Meta></Meta>
            <Root>
               <Group><UUID>tP/vJ/3uSHyomfPZ4dXVlg==</UUID><Name></Name></Group>
               <DeletedObjects>
                   <DeletedObject>
                       <UUID>30lsaI9KSYefuJb0PHSRiw==</UUID>
                       <DeletionTime>io8Y4g4AAAA=</DeletionTime>
                   </DeletedObject>
               </DeletedObjects>
            </Root>
        </KeePassFile>"#;
        let mut cipher = crate::config::InnerCipherConfig::Plain
            .get_cipher(&[])
            .unwrap();
        let db = parse_xml(xml.as_bytes(), &[], &mut *cipher).unwrap();
        let kdbx = KeePassFile::db_to_xml(&db, &mut *cipher).unwrap();
        let xml = quick_xml::se::to_string_with_root("DeletedObjects", &kdbx.root.deleted_objects)
            .unwrap();
        assert!(xml.contains("<DeletionTime>io8Y4g4AAAA=</DeletionTime>"));
    }
}
