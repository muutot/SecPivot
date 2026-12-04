//! Complete official PlainXml admission with an explicit legacy-reader boundary.
use super::{insert_entry, parse_entries_document, validate_entries_document, MAX_PAYLOAD_BYTES};
use keepass::db::Database;
use quick_xml::events::Event;

/// Only SecPivot's old, positively identified dialect reaches its old DTO reader.
/// A modern document that fails validation must never lose history or binaries
/// through a permissive fallback parser.
fn is_legacy_document(document: &[u8]) -> Result<bool, String> {
    let mut reader = quick_xml::Reader::from_reader(document);
    let mut path: Vec<Vec<u8>> = Vec::new();
    let mut generator = false;
    loop {
        let event = reader.read_event().map_err(|_| "剪贴板文档格式无效")?;
        let empty = matches!(event, Event::Empty(_));
        match event {
            Event::Start(start) | Event::Empty(start) => {
                let name = start.name();
                if name.as_ref() == b"History"
                    || name.as_ref() == b"Binary"
                        && path.last().map(Vec::as_slice) == Some(b"Entry")
                    || start
                        .try_get_attribute("ProtectInMemory")
                        .map_err(|_| "剪贴板文档格式无效")?
                        .is_some()
                {
                    return Ok(false);
                }
                if path.last().map(Vec::as_slice) == Some(b"Meta") {
                    if name.as_ref() == b"Generator" {
                        generator = !empty
                            && reader
                                .read_text(name)
                                .map_err(|_| "剪贴板文档格式无效")?
                                .as_ref()
                                == b"SecPivot";
                        continue;
                    }
                    if name.as_ref() != b"CustomIcons" {
                        return Ok(false);
                    }
                }
                if !empty {
                    path.push(name.as_ref().to_vec());
                    if path.len() > 128 {
                        return Err("剪贴板文档层级过深".into());
                    }
                }
            }
            Event::End(_) => {
                path.pop();
            }
            Event::Eof => return Ok(generator),
            _ => {}
        }
    }
}

pub(crate) fn parse_entries_database(document: &[u8]) -> Result<Database, String> {
    if document.len() > MAX_PAYLOAD_BYTES {
        return Err("剪贴板数据过大".into());
    }
    validate_entries_document(document)?;
    if is_legacy_document(document)? {
        let parsed = parse_entries_document(document)?;
        if parsed.is_empty() || parsed.len() > 4096 {
            return Err("剪贴板中没有有效的条目选择".into());
        }
        let mut database = Database::new();
        for entry in &parsed {
            insert_entry(&mut database.root_mut(), entry)?;
        }
        Ok(database)
    } else {
        crate::vault::import::prepare_entry_exchange_import(document)?
            .into_entry_exchange_database()
    }
}
