//! Read only literal sequence configuration; never resolve entry fields or history.
use super::autotype_matching::{DEFAULT_SEQUENCE, PASSWORD_SEQUENCE};
use super::helpers::resolve_group_id;
use super::VaultSession;
use std::collections::HashSet;
use uuid::Uuid;

const MAX_NODES: usize = 100_000;
const MAX_SEQUENCES: usize = 4096;
const MAX_SEQUENCE_BYTES: usize = 65_536;
const MAX_CATALOG_BYTES: usize = 1_048_576;
const MAX_EXAMINED_BYTES: usize = 16_777_216;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoTypeSequenceSuggestions {
    pub revision: u64,
    pub group_uuid: String,
    pub group_sequence: String,
    pub sequences: Vec<String>,
}

fn refusal() -> String {
    "自动填充序列建议无效、过多或过大".into()
}

fn valid_sequence(value: &str) -> bool {
    value.len() <= MAX_SEQUENCE_BYTES && !value.contains('\0')
}

struct Catalog {
    values: HashSet<String>,
    bytes: usize,
    candidates: usize,
    examined_bytes: usize,
}

impl Catalog {
    fn add(&mut self, sequence: Option<&str>) -> Result<(), String> {
        let Some(sequence) = sequence else {
            return Ok(());
        };
        self.candidates += 1;
        self.examined_bytes += sequence.len();
        if self.candidates > MAX_NODES
            || self.examined_bytes > MAX_EXAMINED_BYTES
            || !valid_sequence(sequence)
        {
            return Err(refusal());
        }
        if sequence.is_empty() || self.values.contains(sequence) {
            return Ok(());
        }
        if self.values.len() >= MAX_SEQUENCES || self.bytes + sequence.len() > MAX_CATALOG_BYTES {
            return Err(refusal());
        }
        self.bytes += sequence.len();
        self.values.insert(sequence.to_owned());
        Ok(())
    }
}

impl VaultSession {
    pub(crate) fn auto_type_sequence_suggestions(
        &self,
        group_uuid: &str,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<AutoTypeSequenceSuggestions, String> {
        if group_uuid.len() > 36 || self.custom_icon_catalog_origin(revision)? != lifetime {
            return Err("自动填充序列来源已改变".into());
        }
        let db = self.require_db()?;
        let source = resolve_group_id(db, group_uuid)?;
        let mut catalog = Catalog {
            values: HashSet::new(),
            bytes: 0,
            candidates: 0,
            examined_bytes: 0,
        };
        catalog.add(Some(DEFAULT_SEQUENCE))?;
        catalog.add(Some(PASSWORD_SEQUENCE))?;
        let mut groups = HashSet::new();
        let mut entries = HashSet::new();
        let mut pending = vec![db.root().id()];
        while let Some(id) = pending.pop() {
            if groups.len() >= MAX_NODES || !groups.insert(id) {
                return Err(refusal());
            }
            let group = db.group(id).ok_or_else(refusal)?;
            if id == db.root().id() && group.parent().is_some() {
                return Err(refusal());
            }
            catalog.add(group.default_autotype_sequence.as_deref())?;
            for entry_id in group.entry_ids() {
                if entries.len() >= MAX_NODES || !entries.insert(entry_id) {
                    return Err(refusal());
                }
                let entry = db.entry(entry_id).ok_or_else(refusal)?;
                if entry.parent().id() != id {
                    return Err(refusal());
                }
                if let Some(config) = &entry.autotype {
                    catalog.add(config.default_sequence.as_deref())?;
                    for association in &config.associations {
                        catalog.add(Some(&association.sequence))?;
                    }
                }
            }
            for child in group.group_ids() {
                if pending.len() + groups.len() >= MAX_NODES {
                    return Err(refusal());
                }
                let child_group = db.group(child).ok_or_else(refusal)?;
                if child_group.parent().map(|parent| parent.id()) != Some(id) {
                    return Err(refusal());
                }
                pending.push(child);
            }
        }
        if !groups.contains(&source) {
            return Err(refusal());
        }
        let mut parent = Some(source);
        let mut ancestors = HashSet::new();
        let mut inherited = None;
        while let Some(id) = parent {
            if ancestors.len() >= MAX_NODES || !ancestors.insert(id) {
                return Err(refusal());
            }
            let group = db.group(id).ok_or_else(refusal)?;
            if inherited.is_none() {
                if let Some(sequence) = group
                    .default_autotype_sequence
                    .as_deref()
                    .filter(|value| !value.is_empty())
                {
                    if !valid_sequence(sequence) {
                        return Err(refusal());
                    }
                    inherited = Some(sequence.to_owned());
                }
            }
            parent = group.parent().map(|parent| parent.id());
        }
        let mut sorted: Vec<_> = catalog
            .values
            .into_iter()
            .map(|value| (value.to_lowercase(), value))
            .collect();
        sorted.sort_unstable_by(|(folded_a, a), (folded_b, b)| {
            folded_a.cmp(folded_b).then_with(|| a.cmp(b))
        });
        if self.custom_icon_catalog_origin(revision)? != lifetime {
            return Err("自动填充序列来源已改变".into());
        }
        Ok(AutoTypeSequenceSuggestions {
            revision,
            group_uuid: source.uuid().to_string(),
            group_sequence: inherited.unwrap_or_else(|| DEFAULT_SEQUENCE.to_owned()),
            sequences: sorted.into_iter().map(|(_, value)| value).collect(),
        })
    }
}

#[cfg(test)]
mod batch_tests {
    use super::*;
    fn catalog() -> Catalog {
        Catalog {
            values: HashSet::new(),
            bytes: 0,
            candidates: 0,
            examined_bytes: 0,
        }
    }
    #[test]
    fn catalog_retains_exact_raw_case_whitespace_and_deduplicates_exactly() {
        let mut c = catalog();
        for value in [
            None,
            Some(""),
            Some("A"),
            Some("A"),
            Some("a"),
            Some(" \t "),
        ] {
            c.add(value).unwrap();
        }
        assert_eq!(
            c.values,
            HashSet::from(["A".into(), "a".into(), " \t ".into()])
        );
        assert_eq!(c.candidates, 5);
        assert_eq!(c.bytes, 5);
    }
    #[test]
    fn catalog_bounds_individual_raw_bytes_and_unique_count() {
        let mut c = catalog();
        c.add(Some(&"x".repeat(MAX_SEQUENCE_BYTES))).unwrap();
        assert!(catalog()
            .add(Some(&"x".repeat(MAX_SEQUENCE_BYTES + 1)))
            .is_err());
        assert!(catalog().add(Some("a\0b")).is_err());
        let mut c = catalog();
        for n in 0..MAX_SEQUENCES {
            c.add(Some(&n.to_string())).unwrap();
        }
        c.add(Some("0")).unwrap();
        assert!(c.add(Some("extra")).is_err());
        assert_eq!(c.values.len(), MAX_SEQUENCES);
    }
    #[test]
    fn catalog_checks_duplicate_examination_even_when_unique_size_stays_small() {
        let value = "x".repeat(MAX_SEQUENCE_BYTES);
        let mut c = catalog();
        for _ in 0..MAX_EXAMINED_BYTES / MAX_SEQUENCE_BYTES {
            c.add(Some(&value)).unwrap();
        }
        assert_eq!(c.values.len(), 1);
        assert!(c.add(Some("x")).is_err());
        let mut c = catalog();
        for _ in 0..MAX_NODES {
            c.add(Some("")).unwrap();
        }
        assert!(c.add(Some("")).is_err());
    }
    #[test]
    fn catalog_unique_bytes_refuse_whole_overflow() {
        let mut c = catalog();
        for n in 0..16 {
            c.add(Some(&format!(
                "{n:02}{}",
                "x".repeat(MAX_SEQUENCE_BYTES - 2)
            )))
            .unwrap();
        }
        assert_eq!(c.bytes, MAX_CATALOG_BYTES);
        assert!(c.add(Some("new")).is_err());
        assert_eq!(c.values.len(), 16);
    }
}
