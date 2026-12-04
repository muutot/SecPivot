//! Real synthetic expiry windows/database: no user vault, provider or OS input.
use super::autotype_matching_tests::fixture;
use super::*;
use chrono::{DateTime, Duration as Delta, FixedOffset, TimeZone, Utc};
use keepass::db::{EntryId, History};
use std::cell::Cell;

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 1, 31, 12, 0, 0).unwrap()
}
fn utc_end(target: DateTime<Utc>) -> Option<chrono::NaiveDateTime> {
    target.date_naive().and_hms_opt(23, 59, 59)
}
fn window(range: ExpiryFindRange) -> ExpiryFindWindow {
    ExpiryFindWindow::at(range, now(), &utc_end).unwrap()
}
fn ids(session: &VaultSession, w: &ExpiryFindWindow) -> Vec<String> {
    session
        .find_expiry_entries(w, session.revision, &|| false)
        .unwrap()
        .entry_ids
}
fn expiry(
    session: &mut VaultSession,
    id: EntryId,
    when: DateTime<Utc>,
    enabled: Option<bool>,
    title: &str,
) {
    let mut e = session.require_db_mut().unwrap().entry_mut(id).unwrap();
    e.times.expires = enabled;
    e.times.expiry = Some(when.naive_utc());
    e.set_unprotected(FIELD_TITLE, title);
}

#[test]
fn nine_ranges_have_exact_now_lower_and_inclusive_end_boundaries() {
    let ranges = [
        (ExpiryFindRange::Day1, (2024, 2, 1)),
        (ExpiryFindRange::Day2, (2024, 2, 2)),
        (ExpiryFindRange::Day3, (2024, 2, 3)),
        (ExpiryFindRange::Week1, (2024, 2, 7)),
        (ExpiryFindRange::Week2, (2024, 2, 14)),
        (ExpiryFindRange::Month1, (2024, 2, 29)),
        (ExpiryFindRange::Month2, (2024, 3, 31)),
    ];
    for (range, (y, m, d)) in ranges {
        let w = window(range);
        let end = Utc
            .with_ymd_and_hms(y, m, d, 23, 59, 59)
            .unwrap()
            .naive_utc();
        assert!(!w.matches(now().naive_utc()));
        assert!(w.matches((now() + Delta::seconds(1)).naive_utc()));
        assert!(w.matches(end));
        assert!(!w.matches(end + Delta::seconds(1)));
    }
    let past = window(ExpiryFindRange::Expired);
    assert!(past.matches(now().naive_utc()));
    assert!(past.matches((now() - Delta::seconds(1)).naive_utc()));
    assert!(!past.matches((now() + Delta::seconds(1)).naive_utc()));
    let future = window(ExpiryFindRange::Future);
    assert!(!future.matches(now().naive_utc()));
    assert!(future.matches(
        Utc.with_ymd_and_hms(9999, 12, 31, 23, 59, 59)
            .unwrap()
            .naive_utc()
    ));
}
#[test]
fn calendar_month_clamp_and_positive_negative_local_day_resolvers() {
    let n = Utc.with_ymd_and_hms(2023, 1, 31, 22, 0, 0).unwrap();
    for seconds in [8 * 3600, -8 * 3600] {
        let offset = FixedOffset::east_opt(seconds).unwrap();
        let resolver = |target: DateTime<Utc>| {
            let day = target.with_timezone(&offset).date_naive();
            offset
                .from_local_datetime(&day.and_hms_opt(23, 59, 59)?)
                .single()
                .map(|v| v.naive_utc())
        };
        let w = ExpiryFindWindow::at(ExpiryFindRange::Month1, n, &resolver).unwrap();
        let end = if seconds > 0 {
            Utc.with_ymd_and_hms(2023, 3, 1, 15, 59, 59).unwrap()
        } else {
            Utc.with_ymd_and_hms(2023, 3, 1, 7, 59, 59).unwrap()
        };
        assert!(w.matches(end.naive_utc()));
        assert!(!w.matches((end + Delta::seconds(1)).naive_utc()));
    }
}
#[test]
fn bounded_ranges_refuse_overflow_year_zero_and_unresolved_day_end() {
    let last = Utc.with_ymd_and_hms(9999, 12, 31, 12, 0, 0).unwrap();
    for range in [
        ExpiryFindRange::Day1,
        ExpiryFindRange::Day2,
        ExpiryFindRange::Day3,
        ExpiryFindRange::Week1,
        ExpiryFindRange::Week2,
        ExpiryFindRange::Month1,
        ExpiryFindRange::Month2,
    ] {
        assert!(ExpiryFindWindow::at(range, last, &utc_end).is_err());
        assert!(ExpiryFindWindow::at(range, now(), &|_| None).is_err());
    }
    assert!(ExpiryFindWindow::at(
        ExpiryFindRange::Expired,
        Utc.with_ymd_and_hms(0, 1, 1, 0, 0, 0).unwrap(),
        &utc_end
    )
    .is_err());
    assert!(
        ExpiryFindWindow::at(ExpiryFindRange::Day1, now(), &|_| Some(
            Utc.with_ymd_and_hms(10000, 1, 1, 0, 0, 0)
                .unwrap()
                .naive_utc()
        ))
        .is_err()
    );
    for r in [ExpiryFindRange::Expired, ExpiryFindRange::Future] {
        assert!(ExpiryFindWindow::at(r, last, &|_| None).is_ok());
    }
}
#[test]
fn real_database_all_nine_queries_preserve_every_field_history_dirty_revision_and_file_bytes() {
    let (dir, mut session, id) = fixture();
    let parent = session.require_db().unwrap().entry(id).unwrap().parent_id();
    let root = session.require_db().unwrap().root().id();
    let exact = session
        .require_db_mut()
        .unwrap()
        .group_mut(root)
        .unwrap()
        .add_entry()
        .id();
    let day = session
        .require_db_mut()
        .unwrap()
        .group_mut(parent)
        .unwrap()
        .add_entry()
        .id();
    let late = session
        .require_db_mut()
        .unwrap()
        .group_mut(parent)
        .unwrap()
        .add_entry()
        .id();
    expiry(
        &mut session,
        id,
        now() - Delta::seconds(1),
        Some(true),
        "current",
    );
    expiry(&mut session, exact, now(), Some(true), "equal");
    expiry(
        &mut session,
        day,
        Utc.with_ymd_and_hms(2024, 2, 1, 23, 59, 59).unwrap(),
        Some(true),
        "day",
    );
    expiry(
        &mut session,
        late,
        Utc.with_ymd_and_hms(2024, 4, 1, 0, 0, 0).unwrap(),
        Some(true),
        "late",
    );
    {
        let mut e = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        let mut old = (*e.as_ref()).clone();
        old.history = None;
        old.set_unprotected(FIELD_TITLE, "<TAN>");
        old.times.expiry = Some(now().naive_utc() + Delta::days(200));
        e.history = Some(History::from_entries(vec![old]));
    }
    session.save().unwrap();
    let path = dir.path().join("synthetic-match.kdbx");
    let disk = std::fs::read(&path).unwrap();
    let db = session.require_db().unwrap().clone();
    let state = (session.revision, session.dirty, session.save_failures);
    for (r, expected) in [
        (ExpiryFindRange::Expired, vec![exact, id]),
        (ExpiryFindRange::Day1, vec![day]),
        (ExpiryFindRange::Day2, vec![day]),
        (ExpiryFindRange::Day3, vec![day]),
        (ExpiryFindRange::Week1, vec![day]),
        (ExpiryFindRange::Week2, vec![day]),
        (ExpiryFindRange::Month1, vec![day]),
        (ExpiryFindRange::Month2, vec![day]),
        (ExpiryFindRange::Future, vec![day, late]),
    ] {
        let result = session
            .find_expiry_entries(&window(r), session.revision, &|| false)
            .unwrap();
        assert_eq!(result.revision, session.revision);
        assert_eq!(
            result.entry_ids,
            expected
                .iter()
                .map(|e| e.uuid().to_string())
                .collect::<Vec<_>>()
        );
        assert_eq!(*session.require_db().unwrap(), db);
        assert_eq!(
            (session.revision, session.dirty, session.save_failures),
            state
        );
        assert_eq!(std::fs::read(&path).unwrap(), disk);
    }
}
#[test]
fn searching_inheritance_reenabled_child_bin_exact_tan_and_disabled_missing_expiry() {
    let (_dir, mut session, id) = fixture();
    let parent = session.require_db().unwrap().entry(id).unwrap().parent_id();
    let root = session.require_db().unwrap().root().id();
    let inherited = session
        .require_db_mut()
        .unwrap()
        .group_mut(parent)
        .unwrap()
        .add_group()
        .id();
    let enabled = session
        .require_db_mut()
        .unwrap()
        .group_mut(inherited)
        .unwrap()
        .add_group()
        .id();
    let bin = session
        .require_db_mut()
        .unwrap()
        .group_mut(root)
        .unwrap()
        .add_group()
        .id();
    session
        .require_db_mut()
        .unwrap()
        .group_mut(parent)
        .unwrap()
        .enable_searching = Some(false);
    session
        .require_db_mut()
        .unwrap()
        .group_mut(inherited)
        .unwrap()
        .enable_searching = None;
    session
        .require_db_mut()
        .unwrap()
        .group_mut(enabled)
        .unwrap()
        .enable_searching = Some(true);
    session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(bin.uuid());
    let mut expected = Vec::new();
    for (g, title, enabled_flag) in [
        (parent, "hidden", Some(true)),
        (inherited, "inherited hidden", Some(true)),
        (enabled, "<TAN>", Some(true)),
        (enabled, "<tan>", Some(true)),
        (enabled, "disabled", Some(false)),
        (enabled, "missing flag", None),
        (bin, "bin eligible", Some(true)),
        (root, "root eligible", Some(true)),
    ] {
        let e = session
            .require_db_mut()
            .unwrap()
            .group_mut(g)
            .unwrap()
            .add_entry()
            .id();
        expiry(
            &mut session,
            e,
            now() + Delta::seconds(1),
            enabled_flag,
            title,
        );
        if title == "<tan>" || title == "bin eligible" || title == "root eligible" {
            expected.push(e);
        }
    }
    expiry(
        &mut session,
        id,
        now() + Delta::seconds(1),
        Some(true),
        "hidden old",
    );
    let missing = session
        .require_db_mut()
        .unwrap()
        .group_mut(root)
        .unwrap()
        .add_entry()
        .id();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(missing)
        .unwrap()
        .times
        .expires = Some(true);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(missing)
        .unwrap()
        .times
        .expiry = None;
    let actual = ids(&session, &window(ExpiryFindRange::Future));
    let root_e = expected[2];
    assert_eq!(
        actual,
        vec![
            root_e.uuid().to_string(),
            expected[0].uuid().to_string(),
            expected[1].uuid().to_string()
        ]
    );
    session
        .require_db_mut()
        .unwrap()
        .group_mut(bin)
        .unwrap()
        .enable_searching = Some(false);
    assert_eq!(
        ids(&session, &window(ExpiryFindRange::Future)),
        vec![root_e.uuid().to_string(), expected[0].uuid().to_string()]
    );
}
#[test]
fn readonly_and_search_refusal_never_mutate_database_or_revision() {
    let (_dir, mut session, id) = fixture();
    expiry(
        &mut session,
        id,
        now() + Delta::seconds(1),
        Some(true),
        "eligible",
    );
    session.save_failures = 3;
    assert!(session.is_read_only());
    let db = session.require_db().unwrap().clone();
    let state = (session.revision, session.dirty, session.save_failures);
    assert_eq!(
        ids(&session, &window(ExpiryFindRange::Future)),
        vec![id.uuid().to_string()]
    );
    assert!(session
        .find_expiry_entries(
            &window(ExpiryFindRange::Future),
            session.revision + 1,
            &|| false
        )
        .is_err());
    assert!(session
        .find_expiry_entries(&window(ExpiryFindRange::Future), session.revision, &|| true)
        .is_err());
    assert_eq!(*session.require_db().unwrap(), db);
    assert_eq!(
        (session.revision, session.dirty, session.save_failures),
        state
    );
}
#[test]
fn iterative_cancellation_returns_no_partial_ids_after_eligible_prefix() {
    let (_dir, mut session, id) = fixture();
    let parent = session.require_db().unwrap().entry(id).unwrap().parent_id();
    expiry(
        &mut session,
        id,
        now() + Delta::seconds(1),
        Some(true),
        "prefix",
    );
    for _ in 0..96 {
        let e = session
            .require_db_mut()
            .unwrap()
            .group_mut(parent)
            .unwrap()
            .add_entry()
            .id();
        expiry(
            &mut session,
            e,
            now() + Delta::seconds(1),
            Some(true),
            "eligible",
        );
    }
    let db = session.require_db().unwrap().clone();
    let steps = Cell::new(0usize);
    let result =
        session.find_expiry_entries(&window(ExpiryFindRange::Future), session.revision, &|| {
            steps.set(steps.get() + 1);
            steps.get() > 2
        });
    assert!(result.is_err());
    assert!(steps.get() > 2);
    assert_eq!(*session.require_db().unwrap(), db);
}
#[test]
fn nil_entry_identity_is_rejected_even_when_entry_would_not_match() {
    let (_dir, mut session, _) = fixture();
    let nil = EntryId::from(uuid::Uuid::nil());
    session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry_with_id(nil)
        .unwrap();
    let db = session.require_db().unwrap().clone();
    assert!(session
        .find_expiry_entries(&window(ExpiryFindRange::Future), session.revision, &|| {
            false
        })
        .is_err());
    assert_eq!(*session.require_db().unwrap(), db);
}
#[test]
fn live_clock_capture_all_nine_ranges_is_fallible_without_database_provider_or_input() {
    for r in [
        ExpiryFindRange::Expired,
        ExpiryFindRange::Day1,
        ExpiryFindRange::Day2,
        ExpiryFindRange::Day3,
        ExpiryFindRange::Week1,
        ExpiryFindRange::Week2,
        ExpiryFindRange::Month1,
        ExpiryFindRange::Month2,
        ExpiryFindRange::Future,
    ] {
        assert!(ExpiryFindWindow::capture(r).is_ok());
    }
}
