use super::*;
use tempfile::TempDir;

#[test]
fn official_drive_classes_exclude_optical_and_gate_removable() {
    for kind in [0, 3, 4, 6] {
        assert!(eligible_drive(kind, false));
    }
    for kind in [1, 5, 7] {
        assert!(!eligible_drive(kind, true));
    }
    assert!(!eligible_drive(2, false));
    assert!(eligible_drive(2, true));
}

#[test]
fn suggestions_are_top_level_case_insensitive_paths_without_content_reads() {
    let dir = TempDir::new().unwrap();
    let key = dir.path().join("synthetic.KEYX");
    let bytes = b"synthetic file whose contents must stay untouched";
    std::fs::write(&key, bytes).unwrap();
    std::fs::write(dir.path().join("empty.key"), []).unwrap();
    std::fs::write(dir.path().join("other.kdbx"), bytes).unwrap();
    let nested = dir.path().join("directory.key");
    std::fs::create_dir(&nested).unwrap();
    std::fs::write(nested.join("nested.key"), bytes).unwrap();
    let result = collect(vec![dir.path().to_owned(), dir.path().to_owned()]);
    assert!(result.supported);
    assert!(!result.incomplete);
    assert_eq!(result.paths.len(), 2);
    assert!(result.paths.contains(&key.to_str().unwrap().to_owned()));
    assert_eq!(std::fs::read(key).unwrap(), bytes);
    let wire = serde_json::to_value(&result).unwrap();
    assert_eq!(wire.as_object().unwrap().len(), 3);
    assert!(!wire.to_string().contains("contents must stay untouched"));
}

#[test]
fn inaccessible_roots_and_candidate_caps_are_explicitly_incomplete() {
    let dir = TempDir::new().unwrap();
    assert!(collect(vec![dir.path().join("missing")]).incomplete);
    for index in 0..=MAX_SUGGESTIONS {
        std::fs::write(dir.path().join(format!("synthetic-{index}.key")), []).unwrap();
    }
    let result = collect(vec![dir.path().to_owned()]);
    assert_eq!(result.paths.len(), MAX_SUGGESTIONS);
    assert!(result.incomplete);
}

#[tokio::test]
async fn disabled_search_does_not_discover_any_actual_drives() {
    let result = search(false, true).await;
    assert!(result.paths.is_empty());
    assert!(!result.incomplete);
}

#[tokio::test]
async fn timed_out_worker_keeps_its_permit_until_the_filesystem_job_returns() {
    let gate = Arc::new(Semaphore::new(1));
    let (release, wait) = std::sync::mpsc::channel();
    let result = run_bounded(gate.clone(), Duration::from_millis(1), move || {
        wait.recv().unwrap();
        KeyfileSuggestions::default()
    })
    .await;
    assert!(result.incomplete);
    assert_eq!(gate.available_permits(), 0);
    let second = run_bounded(gate.clone(), SEARCH_TIMEOUT, || {
        panic!("a second blocking read must not start")
    })
    .await;
    assert!(second.incomplete);
    release.send(()).unwrap();
    let permit = tokio::time::timeout(SEARCH_TIMEOUT, gate.acquire())
        .await
        .unwrap()
        .unwrap();
    drop(permit);
    assert_eq!(gate.available_permits(), 1);
}

#[test]
fn linux_mountinfo_selects_fixed_and_removable_local_volume_roots_only() {
    let text = r#"
10 1 8:1 / / ext4 rw - ext4 /dev/sda1 rw
11 1 8:2 / /mnt/fixed ext4 rw shared:2 - ext4 /dev/sdb1 rw
12 1 8:3 / /media/me/My\040USB exfat rw - exfat /dev/sdc1 rw
13 1 0:40 / /mnt/net nfs4 rw - nfs4 host:/export rw
14 1 0:41 / /proc proc rw - proc proc rw
15 1 8:2 /sub /mnt/bind ext4 rw - ext4 /dev/sdb1 rw
16 1 8:4 / /run/media/me/card vfat rw - vfat /dev/sdd1 rw
17 1 8:5 / /mnt/My\040ZFS zfs rw - zfs pool/data rw
18 1 8:6 / /mnt/Unicode_SPACE_Disk ext4 rw - ext4 /dev/sdb6 rw
"#
    .replace("_SPACE_", "\u{a0}");
    let unicode_path = "/mnt/Unicode\u{a0}Disk".to_owned();
    let (mounts, incomplete) = parse_linux_mountinfo(text.as_bytes());
    assert!(!incomplete);
    assert_eq!(mounts.len(), 8);
    let lookup = |id: &str| match id {
        "8:1" | "8:2" | "8:5" | "8:6" => Some(false),
        "8:3" | "8:4" => Some(true),
        _ => None,
    };
    let (fixed, capped) = select_linux_root_strings(&mounts, false, lookup);
    assert!(!capped);
    assert_eq!(
        fixed,
        vec![
            "/".to_owned(),
            "/mnt/fixed".to_owned(),
            "/mnt/My ZFS".to_owned(),
            unicode_path.clone(),
        ]
    );
    let (all, capped) = select_linux_root_strings(&mounts, true, lookup);
    assert!(!capped);
    assert_eq!(
        all,
        vec![
            "/".to_owned(),
            "/media/me/My USB".to_owned(),
            "/mnt/fixed".to_owned(),
            "/mnt/My ZFS".to_owned(),
            unicode_path.clone(),
            "/run/media/me/card".to_owned(),
        ]
    );
    let (fallback, incomplete) = select_linux_root_strings(&mounts, false, |_| None);
    assert!(incomplete);
    assert_eq!(fallback, vec!["/".to_owned()]);
    let (with_removable, capped) = select_linux_root_strings(&mounts, true, |_| None);
    assert!(!capped);
    assert_eq!(
        with_removable,
        vec![
            "/".to_owned(),
            "/media/me/My USB".to_owned(),
            "/mnt/fixed".to_owned(),
            "/mnt/My ZFS".to_owned(),
            unicode_path,
            "/run/media/me/card".to_owned(),
        ]
    );
}

#[test]
fn linux_mountinfo_marks_malformed_input_incomplete_and_bounds_roots() {
    assert_eq!(
        unescape_mountinfo(br"/mnt/My\040USB").unwrap(),
        b"/mnt/My USB"
    );
    assert!(unescape_mountinfo(br"/mnt/\777").is_none());
    assert!(parse_linux_mountinfo(b"").1);
    let (mounts, incomplete) = parse_linux_mountinfo(
        b"broken line\n25 1 8:1 /sub /mnt/not-volume ext4 rw - ext4 /dev/sda1 rw",
    );
    assert!(incomplete);
    assert!(mounts.is_empty());

    let mounts = (0..=MAX_ROOTS)
        .map(|index| UnixMount {
            mount_point: format!("/mnt/volume-{index:03}"),
            major_minor: format!("8:{index}"),
            filesystem: "ext4".into(),
        })
        .collect::<Vec<_>>();
    let (roots, capped) = select_linux_root_strings(&mounts, false, |_| Some(false));
    assert!(capped);
    assert_eq!(roots.len(), MAX_ROOTS);
    assert!(roots.contains(&"/mnt/volume-126".to_owned()));
    assert!(!roots.contains(&"/mnt/volume-127".to_owned()));
}

#[test]
fn linux_mountinfo_isolates_a_non_utf8_mount_point() {
    let text = b"10 1 8:1 / /mnt/\xff ext4 rw - ext4 /dev/sda1 rw\n\
                 11 1 8:2 / /mnt/fixed ext4 rw - ext4 /dev/sdb1 rw";
    let (mounts, incomplete) = parse_linux_mountinfo(text);
    assert!(incomplete);
    assert_eq!(mounts.len(), 1);
    assert_eq!(mounts[0].mount_point, "/mnt/fixed");
}

#[test]
fn linux_removable_metadata_walks_from_partition_to_block_device() {
    let dir = TempDir::new().unwrap();
    let block = dir.path().join("sda");
    let partition = block.join("sda1");
    std::fs::create_dir_all(&partition).unwrap();
    std::fs::write(block.join("removable"), "1\n").unwrap();
    assert_eq!(block_device_removable_from(&partition), Some(true));
    std::fs::write(block.join("removable"), "0\n").unwrap();
    assert_eq!(block_device_removable_from(&partition), Some(false));
    assert!(valid_block_device_id("8:17"));
    for invalid in ["", "8", "8:", ":1", "8:1:2", "8:-1", "8:中"] {
        assert!(!valid_block_device_id(invalid), "{invalid}");
    }
}

#[test]
fn macos_volume_scan_adds_only_directory_entries_for_removable_search() {
    let dir = TempDir::new().unwrap();
    let volume = dir.path().join("External");
    std::fs::create_dir(&volume).unwrap();
    std::fs::write(dir.path().join("not-a-volume"), []).unwrap();
    assert!(mounted_volume_roots(dir.path(), false).roots.is_empty());
    let scanned = mounted_volume_roots(dir.path(), true);
    assert!(!scanned.incomplete);
    assert_eq!(scanned.roots, vec![volume]);
    let missing = mounted_volume_roots(&dir.path().join("missing"), true);
    assert!(missing.incomplete);
    assert!(missing.roots.is_empty());
}
