use super::admission::{inspect, Kind};

#[path = "custom_icon_metafile_test_support.rs"]
mod support;
use support::*;

#[test]
fn content_admission_retains_two_distinct_vector_families_and_avoids_raster_signatures() {
    assert_eq!(inspect(&red_emf(96, 48)).unwrap().kind, Kind::Emf);
    assert_eq!(
        inspect(&red_wmf()).unwrap().kind,
        Kind::Wmf {
            bounds: [0, 0, 96, 48],
            inch: 96
        }
    );
    assert_eq!(inspect(&red_emf(96, 48)).unwrap().primitive_work, 4);
    assert!(super::recognizes(&red_emf(96, 48)));
    assert!(super::recognizes(&red_wmf()));
    for bytes in [
        &b"\x89PNG\r\n\x1a\n"[..],
        &b"\xff\xd8\xff"[..],
        &b"\0\0\x01\0"[..],
        &b"<svg/>"[..],
    ] {
        assert!(!super::recognizes(bytes));
        assert!(inspect(bytes).is_err());
    }
}

#[test]
fn emf_header_and_record_structure_refuse_truncation_extra_bytes_metadata_and_bad_dimensions() {
    let source = red_emf(96, 48);
    for length in [0, 4, 44, 87, source.len() - 1] {
        assert!(inspect(&source[..length]).is_err());
    }
    for (offset, value) in [
        (4, 84),
        (40, 0),
        (44, 0),
        (48, 0),
        (52, 1),
        (52, 4097),
        (60, 1),
        (64, 88),
        (68, 1),
        (72, 0),
        (80, 0),
        (16, 4097),
        (16, 0),
        (32, u32::MAX),
    ] {
        let mut broken = source.clone();
        put32(&mut broken, offset, value);
        assert!(inspect(&broken).is_err());
    }
    let mut broken = source.clone();
    put16(&mut broken, 56, 257);
    assert!(inspect(&broken).is_err());
    let mut broken = source.clone();
    broken.extend_from_slice(&[0; 4]);
    assert!(inspect(&broken).is_err());
    for value in [0, 7, 10, u32::MAX] {
        let mut broken = source.clone();
        put32(&mut broken, 92, value);
        assert!(inspect(&broken).is_err());
    }
    let mut broken = source;
    let last = broken.len() - 4;
    put32(&mut broken, last, 0);
    assert!(inspect(&broken).is_err());
    assert_emf_rejected_at(&[] as &[Vec<u8>], 4096, 4096);
}

#[test]
fn wmf_headers_refuse_checksum_unframed_inputs_declared_lengths_and_unsupported_records() {
    let source = red_wmf();
    for length in [0, 4, 21, 39, source.len() - 1] {
        assert!(inspect(&source[..length]).is_err());
    }
    assert!(inspect(&source[22..]).is_err());
    for (offset, value) in [
        (4, 1),
        (14, 0),
        (14, 0xffff),
        (22, 0),
        (24, 8),
        (26, 0),
        (32, 257),
        (38, 1),
    ] {
        let mut broken = source.clone();
        put16(&mut broken, offset, value);
        checksum(&mut broken);
        assert!(inspect(&broken).is_err());
    }
    for (offset, value) in [(16, 1), (28, 0), (34, 0), (40, u32::MAX)] {
        let mut broken = source.clone();
        put32(&mut broken, offset, value);
        checksum(&mut broken);
        assert!(inspect(&broken).is_err());
    }
    let mut broken = source;
    broken[20] ^= 1;
    assert!(inspect(&broken).is_err());
    for kind in [0x0626, 0x0b41, 0x0521, 0x02fb, 0xffff] {
        assert_wmf_rejected(&[wmf_record(kind, &[])]);
    }
}

#[test]
fn vector_record_allowlist_rejects_semantic_comments_escape_dib_text_profiles_and_invalid_transforms(
) {
    for kind in [76, 81, 82, 83, 84, 105, 106, 112, 122] {
        assert_emf_rejected_at(&[emf_record(kind, &[0, 0, 0, 0])], 96, 48);
    }
    for record in [
        emf_record(9, &[0, 1]),
        emf_record(11, &[4097, 1]),
        emf_record(10, &[1_000_001, 0]),
        emf_record(17, &[9]),
        emf_record(20, &[7]),
        emf_record(38, &[1, 0, 4097, 0, 0]),
        emf_record(39, &[1, 5, 0, 0]),
        emf_record(39, &[1, 0, 0x01000000, 0]),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
    for record in [
        wmf_record(0x020e, &[4097, 1]),
        wmf_record(0x020c, &[0, 1]),
        wmf_record(0x02fa, &[0, 1, 1, 0, 0]),
        wmf_record(0x02fc, &[3, 0, 0, 0]),
    ] {
        assert_wmf_rejected(&[record]);
    }
}

#[test]
fn emr_comment_admits_bounded_private_data_and_refuses_predefined_identifiers() {
    let baseline = inspect(&emf(&[] as &[Vec<u8>], 96, 48)).unwrap();
    for data in [
        &[][..],
        &[0x41][..],
        &[0x47, 0x44, 0x49][..],
        b"opaque\0private\xffdata",
    ] {
        let admitted = inspect(&emf(&[emf_comment_record(data)], 96, 48)).unwrap();
        assert_eq!(admitted.primitive_work, baseline.primitive_work);
    }

    let mut nonzero_padding = emf_comment_record(&[0x41]);
    nonzero_padding[15] = 0xff;
    assert_emf_ok_at(&[nonzero_padding], 96, 48);

    for identifier in [0u32, 0x2b46_4d45, 0x4349_4447] {
        let mut data = identifier.to_le_bytes().to_vec();
        data.extend_from_slice(b"private-looking suffix");
        assert_emf_rejected_at(&[emf_comment_record(&data)], 96, 48);
    }

    let maximum = emf_comment_record(&vec![0x5a; 65_535]);
    assert_emf_ok_at(&[maximum], 96, 48);
    assert_emf_rejected_at(&[emf_comment_record(&vec![0x5a; 65_536])], 96, 48);

    let mut mismatched = emf_comment_record(b"12345678");
    put32(&mut mismatched, 8, 4);
    assert_emf_rejected_at(&[mismatched], 96, 48);
    assert_emf_rejected_at(&[emf_record(70, &[])], 96, 48);

    let comment = emf_comment_record(b"inside path bracket");
    assert_emf_rejected_at(&[emf_record(59, &[]), comment, emf_record(60, &[])], 96, 48);
}

#[cfg(windows)]
#[test]
fn real_emf_private_comment_is_pixel_neutral() {
    let plain = super::decode(&red_emf(96, 48)).unwrap();
    let commented = super::decode(&emf(
        &[
            emf_record(39, &[1, 0, 0x000000ff, 0]),
            emf_record(37, &[1]),
            emf_record(37, &[0x80000008u32 as i32]),
            emf_comment_record(b"SecPivot opaque private comment"),
            emf_record(43, &[8, 8, 88, 40]),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(40, &[1]),
        ],
        96,
        48,
    ))
    .unwrap();
    assert_eq!(
        (commented.width(), commented.height()),
        (plain.width(), plain.height())
    );
    assert_eq!(commented.to_rgba8().into_raw(), plain.to_rgba8().into_raw());
}

#[test]
fn object_lifetimes_and_dc_restoration_require_existing_unselected_bounded_owners() {
    let create = emf_record(39, &[1, 0, 0xff, 0]);
    for records in [
        vec![emf_record(37, &[1])],
        vec![create.clone(), create.clone()],
        vec![emf_record(39, &[0, 0, 0, 0])],
        vec![emf_record(37, &[0x80000009u32 as i32])],
        vec![create.clone(), emf_record(37, &[1]), emf_record(40, &[1])],
        vec![
            create.clone(),
            emf_record(37, &[1]),
            emf_record(33, &[]),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(40, &[1]),
        ],
        vec![emf_record(34, &[-1])],
        vec![emf_record(33, &[])],
    ] {
        assert_emf_rejected_at(&records, 96, 48);
    }
    let balanced = [
        create,
        emf_record(37, &[1]),
        emf_record(33, &[]),
        emf_record(37, &[0x80000000u32 as i32]),
        emf_record(34, &[-1]),
        emf_record(37, &[0x80000000u32 as i32]),
        emf_record(40, &[1]),
    ];
    assert_emf_ok_at(&balanced, 96, 48);
    assert_wmf_rejected(&[wmf_record(0x012d, &[0])]);
    assert_wmf_rejected(&[wmf_record(0x0127, &[0xffff])]);
}

#[test]
fn emf_restore_dc_tracks_bounded_negative_stack_depths_and_discards_ownership() {
    let save = emf_record(33, &[]);
    let restore_one = emf_record(34, &[-1]);
    let restore_two = emf_record(34, &[-2]);
    assert_emf_ok_at(&[save.clone(), save.clone(), restore_two.clone()], 96, 48);
    assert_emf_ok_at(
        &[
            save.clone(),
            save.clone(),
            save.clone(),
            restore_two.clone(),
            restore_one.clone(),
        ],
        96,
        48,
    );
    assert_emf_rejected_at(&[path_record(59), save.clone(), path_record(60)], 96, 48);
    assert_emf_rejected_at(
        &[path_record(59), restore_one.clone(), path_record(60)],
        96,
        48,
    );

    let mut max_depth = vec![save.clone(); 64];
    max_depth.push(emf_record(34, &[-64]));
    assert_emf_ok_at(&max_depth, 1, 1);
    let mut too_deep = vec![save.clone(); 63];
    too_deep.push(emf_record(34, &[-64]));
    assert_emf_rejected_at(&too_deep, 1, 1);
    assert_emf_rejected_at(&[save.clone(), save.clone(), emf_record(34, &[-3])], 96, 48);
    for value in [0, 1, 2, i32::MAX, i32::MIN] {
        assert_emf_rejected_at(&[save.clone(), emf_record(34, &[value])], 96, 48);
    }
    assert_emf_rejected_at(
        &[
            save.clone(),
            save.clone(),
            save.clone(),
            restore_two.clone(),
        ],
        96,
        48,
    );

    let ownership = [
        emf_record(39, &[1, 0, 0xff, 0]),
        emf_record(37, &[1]),
        save.clone(),
        emf_record(39, &[2, 0, 0xff00, 0]),
        emf_record(37, &[2]),
        save,
        restore_two,
        emf_record(40, &[2]),
        emf_record(37, &[0x80000000u32 as i32]),
        emf_record(40, &[1]),
    ];
    assert_emf_ok_at(&ownership, 96, 48);
}

#[test]
fn wmf_restore_dc_tracks_bounded_negative_stack_depths_and_discards_ownership() {
    let save = wmf_record(0x001e, &[]);
    let restore_one = wmf_record(0x0127, &[0xffff]);
    let restore_two = wmf_record(0x0127, &[0xfffe]);
    assert_wmf_ok(&[save.clone(), save.clone(), restore_two.clone()]);
    assert_wmf_ok(&[
        save.clone(),
        save.clone(),
        save.clone(),
        restore_two.clone(),
        restore_one.clone(),
    ]);

    let mut max_depth = vec![save.clone(); 64];
    max_depth.push(wmf_record(0x0127, &[(-64i16) as u16]));
    assert_wmf_ok_at(&max_depth, 1, 1);
    let mut too_deep = vec![save.clone(); 63];
    too_deep.push(wmf_record(0x0127, &[(-64i16) as u16]));
    assert_wmf_rejected_at(&too_deep, 1, 1);
    assert_wmf_rejected(&[save.clone(), save.clone(), wmf_record(0x0127, &[0xfffd])]);
    for value in [0i16, 1, 2, i16::MAX, i16::MIN] {
        assert_wmf_rejected(&[save.clone(), wmf_record(0x0127, &[value as u16])]);
    }
    assert_wmf_rejected(&[
        save.clone(),
        save.clone(),
        save.clone(),
        restore_two.clone(),
    ]);

    let ownership = [
        wmf_record(0x02fc, &[0, 0xff, 0, 0]),
        wmf_record(0x012d, &[0]),
        save.clone(),
        wmf_record(0x02fc, &[0, 0xff00, 0, 0]),
        wmf_record(0x012d, &[1]),
        save,
        restore_two,
        wmf_record(0x01f0, &[1]),
        wmf_record(0x012d, &[0x8000]),
        wmf_record(0x01f0, &[0]),
    ];
    assert_wmf_ok(&ownership);
}

#[test]
fn aggregate_records_points_and_declared_poly_sizes_have_exact_admission_boundaries() {
    let mut values = vec![0, 0, 96, 48, 32768];
    values.resize(5 + 32768 * 2, 0);
    assert_emf_ok_at(&[emf_record(4, &values)], 1, 1);
    assert_emf_rejected_at(&[emf_record(4, &values)], 96, 48);
    values[4] = 32769;
    values.extend_from_slice(&[0, 0]);
    assert_emf_rejected_at(&[emf_record(4, &values)], 96, 48);
    assert_emf_rejected_at(&[emf_record(4, &[0, 0, 96, 48, 2, 0, 0])], 96, 48);
    assert_emf_rejected_at(&[emf_record(3, &[0, 0, 96, 48, 2, 0, 0, 1, 1])], 96, 48);
    let records = vec![emf_record(18, &[1]); 4094];
    assert_emf_ok_at(&records, 96, 48);
    let records = vec![emf_record(18, &[1]); 4095];
    assert_emf_rejected_at(&records, 96, 48);
    assert!(inspect(&vec![0; 8 * 1024 * 1024 + 1]).is_err());
}

#[cfg(windows)]
#[test]
fn real_memory_gdi_vectors_normalize_red_pixels_and_retain_import_preview_export_geometry() {
    // Inclusive EMF bounds retain the observed GDI+ canvas; WMF has its own geometry.
    for (source, expected) in [(red_emf(96, 48), (97, 49)), (red_wmf(), (96, 48))] {
        let decoded = decode_rgba(&source);
        assert_eq!(decoded.dimensions(), expected);
        assert_eq!(decoded.get_pixel(48, 24).0, [255, 0, 0, 255]);
        for png in [
            super::super::images::import_png(&source).unwrap(),
            super::super::images::preview_png(&source).unwrap(),
            super::super::images::export_png(&source).unwrap(),
        ] {
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
            assert_eq!(
                image::load_from_memory(&png)
                    .unwrap()
                    .to_rgba8()
                    .get_pixel(48, 24)
                    .0,
                [255, 0, 0, 255]
            );
        }
    }
    let large = red_emf(192, 96);
    let imported =
        image::load_from_memory(&super::super::images::import_png(&large).unwrap()).unwrap();
    let preview =
        image::load_from_memory(&super::super::images::preview_png(&large).unwrap()).unwrap();
    let exported =
        image::load_from_memory(&super::super::images::export_png(&large).unwrap()).unwrap();
    assert_eq!((imported.width(), imported.height()), (128, 128));
    assert_eq!((preview.width(), preview.height()), (128, 64));
    assert_eq!((exported.width(), exported.height()), (193, 97));
}

#[cfg(windows)]
#[test]
fn vector_batch_import_preserves_existing_content_settings_and_encrypted_reopen() {
    use crate::vault::{custom_icons, VaultSession};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-metafile-icons.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let before = session.require_db().unwrap().clone();
    let token = session
        .custom_icon_catalog_origin(session.revision)
        .unwrap();
    let prepared = [red_emf(96, 48), red_wmf()]
        .iter()
        .enumerate()
        .map(|(i, source)| {
            custom_icons::prepare_custom_icon(source, Some(&format!("Synthetic vector {i}")))
                .unwrap()
        })
        .collect();
    let result = session
        .import_custom_icons(prepared, session.revision, token)
        .unwrap();
    assert_eq!(result.uuids.len(), 2);
    assert_ne!(result.uuids[0], result.uuids[1]);
    let db = session.require_db().unwrap();
    assert_eq!(db.config, before.config);
    assert!(crate::vault::meta_equal_without_journal(
        &db.meta,
        &before.meta
    ));
    assert_eq!(db.num_entries(), before.num_entries());
    assert_eq!(db.num_groups(), before.num_groups());
    for icon in db.iter_all_custom_icons() {
        assert_eq!(icon.entries(true).count(), 0);
        assert_eq!(icon.groups().count(), 0);
        assert!(icon.last_modification_time.is_none());
    }
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    assert_eq!(session.require_db().unwrap().num_custom_icons(), 2);
    for icon in session.require_db().unwrap().iter_all_custom_icons() {
        assert_eq!(
            image::load_from_memory(&icon.data)
                .unwrap()
                .to_rgba8()
                .get_pixel(48, 24)
                .0,
            [255, 0, 0, 255]
        );
    }
}

#[cfg(not(windows))]
#[test]
fn non_windows_refuses_vector_decoding_without_claiming_native_support() {
    for source in [red_emf(96, 48), red_wmf()] {
        assert!(super::decode(&source).unwrap_err().contains("Windows"));
        assert!(super::super::images::import_png(&source).is_err());
    }
}

#[test]
fn cubic_curve_records_require_complete_counts_and_exact_point_widths() {
    for kind in [2, 5, 85, 88] {
        assert_eq!(inspect(&red_curve_emf(kind)).unwrap().kind, Kind::Emf);
        let to = matches!(kind, 5 | 88);
        for count in 0..=8 {
            let points = vec![[0, 0]; count];
            let valid = if to {
                count >= 3 && count % 3 == 0
            } else {
                count >= 4 && (count - 1) % 3 == 0
            };
            assert_eq!(
                inspect(&emf(&[curve_record(kind, &points)], 96, 48)).is_ok(),
                valid,
                "kind {kind} count {count}"
            );
        }
        let points = vec![[0, 0]; if to { 3 } else { 4 }];
        let record = curve_record(kind, &points);
        let mut truncated = record.clone();
        truncated.truncate(record.len() - 4);
        assert_emf_rejected_at(&[truncated], 96, 48);
        let mut trailing = record.clone();
        trailing.extend_from_slice(&[0; 4]);
        let size = trailing.len() as u32;
        put32(&mut trailing, 4, size);
        assert_emf_rejected_at(&[trailing], 96, 48);
        let wrong_kind = match kind {
            2 => 85,
            5 => 88,
            85 => 2,
            88 => 5,
            _ => unreachable!(),
        };
        let mut wrong_width = record;
        put32(&mut wrong_width, 0, wrong_kind);
        assert_emf_rejected_at(&[wrong_width], 96, 48);
    }
    assert_emf_rejected_at(
        &[curve_record(2, &[[0, 0], [1_000_001, 0], [0, 0], [0, 0]])],
        96,
        48,
    );
}

#[test]
fn curved_primitives_obey_weighted_aggregate_and_joint_canvas_limits() {
    let points = vec![[0, 0]; 1023];
    for kind in [5, 88] {
        let record = curve_record(kind, &points);
        assert_emf_work_at(&[record], 1, 1, 1023 * 32);
        assert_emf_rejected_at(&[curve_record(kind, &vec![[0, 0]; 1026])], 1, 1);
        assert_emf_ok_at(&[curve_record(kind, &[[0, 0]; 3])], 1024, 512);
        assert_emf_rejected_at(&[curve_record(kind, &[[0, 0]; 3])], 1024, 1024);
    }
    assert_eq!(inspect(&red_round_rect_emf()).unwrap().primitive_work, 32);
    assert_emf_ok_at(&[emf_record(44, &[0, 0, 1024, 2048, 16, 16])], 1024, 2048);
    assert_emf_rejected_at(&[emf_record(44, &[0, 0, 1024, 2049, 16, 16])], 1024, 2049);
}

#[test]
fn rounded_rectangles_refuse_invalid_corner_sizes_and_unadmitted_operations() {
    assert!(inspect(&red_round_rect_emf()).is_ok());
    for corners in [
        [0, 16],
        [16, 0],
        [-1, 16],
        [16, -1],
        [1_000_001, 16],
        [16, 1_000_001],
    ] {
        assert_emf_rejected_at(
            &[emf_record(44, &[8, 8, 88, 40, corners[0], corners[1]])],
            96,
            48,
        );
    }
    assert_emf_rejected_at(&[emf_record(44, &[8, 8, 88, 40])], 96, 48);
    assert_emf_rejected_at(&[emf_record(44, &[8, 8, 88, 40, 16, 16, 0])], 96, 48);
    for kind in [6, 45, 46, 47, 70, 89] {
        assert_emf_rejected_at(&[emf_record(kind, &[0, 0, 96, 48, 16, 16])], 96, 48);
    }
}

#[cfg(windows)]
#[test]
fn real_curved_memory_rendering_survives_icon_import_and_encrypted_reopen() {
    use crate::vault::{custom_icons, VaultSession};
    let mut sources: Vec<_> = [2, 5, 85, 88].into_iter().map(red_curve_emf).collect();
    sources.push(red_round_rect_emf());
    for (index, source) in sources.iter().enumerate() {
        let decoded = super::decode(source).unwrap().to_rgba8();
        assert_eq!(decoded.dimensions(), (97, 49));
        if index < 4 {
            assert!(
                (40..=56).any(|x| (8..=20).any(|y| {
                    let pixel = decoded.get_pixel(x, y).0;
                    pixel[0] > 200 && pixel[1] < 40 && pixel[2] < 40 && pixel[3] > 200
                })),
                "the curved middle must be drawn above its endpoint line"
            );
        } else {
            assert_eq!(decoded.get_pixel(48, 24).0, [255, 0, 0, 255]);
            assert_eq!(decoded.get_pixel(8, 8).0[3], 0);
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-curved-icons.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let token = session
        .custom_icon_catalog_origin(session.revision)
        .unwrap();
    let prepared = sources
        .iter()
        .map(|source| custom_icons::prepare_custom_icon(source, Some("Synthetic curve")).unwrap())
        .collect();
    let result = session
        .import_custom_icons(prepared, session.revision, token)
        .unwrap();
    assert_eq!(result.uuids.len(), 5);
    let identities: std::collections::HashSet<_> = result.uuids.iter().collect();
    assert_eq!(identities.len(), 5);
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    let icons = session.require_db().unwrap();
    assert_eq!(icons.num_custom_icons(), 5);
    for icon in icons.iter_all_custom_icons() {
        assert!(icon.data.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_eq!(
            image::load_from_memory(&icon.data)
                .unwrap()
                .to_rgba8()
                .dimensions(),
            (97, 49)
        );
    }
}

#[test]
fn ordinary_wmf_content_header_versions_and_explicit_negative_origin_preserve_frame_identity() {
    for bounds in [[0, 0, 96, 48], [-32, -16, 64, 32]] {
        for file_type in [1, 2] {
            for version in [0x100, 0x300] {
                let mut source = red_record_frame_wmf(bounds);
                put16(&mut source, 0, file_type);
                put16(&mut source, 4, version);
                assert!(super::recognizes(&source));
                let admitted = inspect(&source).unwrap();
                assert_eq!(admitted.kind, Kind::WmfRecordFrame { bounds });
                assert_eq!(admitted.primitive_work, 4);
            }
        }
    }
    // Raster and other binary formats do not become ordinary WMF candidates.
    for source in [
        &b"\x89PNG\r\n\x1a\n"[..],
        &b"\0\0\x01\0"[..],
        &b"\xff\xd8\xff"[..],
        &b"GIF89a"[..],
    ] {
        assert!(!super::recognizes(source));
    }
}

#[test]
fn ordinary_wmf_requires_recorded_mapping_origin_extent_and_a_device_independent_frame() {
    let mode = wmf_record(0x0103, &[8]);
    let origin = wmf_record(0x020b, &[0, 0]);
    let extent = wmf_record(0x020c, &[48, 96]);
    let draw = wmf_record(0x041b, &[40, 88, 8, 8]);
    for missing in 0..3 {
        let mut records = vec![mode.clone(), origin.clone(), extent.clone()];
        records.remove(missing);
        records.push(draw.clone());
        assert!(inspect(&wmf(&records, 96, 48)[22..]).is_err());
    }
    for value in 0..=9 {
        let records = [
            wmf_record(0x0103, &[value]),
            origin.clone(),
            extent.clone(),
            draw.clone(),
        ];
        assert_eq!(inspect(&wmf(&records, 96, 48)[22..]).is_ok(), value == 8);
    }
    assert!(inspect(&wmf(&[] as &[Vec<u8>], 96, 48)[22..]).is_err());
    assert!(inspect(&wmf(&[draw, mode, origin, extent], 96, 48)[22..]).is_err());
    for record in [wmf_record(0x020d, &[0, 0]), wmf_record(0x020e, &[48, 96])] {
        assert!(inspect(&recorded_frame_wmf(&[record], [0, 0, 96, 48])).is_err());
    }
    for bounds in [
        [0, 0, 0, 48],
        [0, 0, 96, 0],
        [1, 0, 0, 48],
        [0, 1, 96, 0],
        [0, 0, 4097, 1],
        [0, 0, 1, 4097],
        [0, 0, 2049, 2049],
    ] {
        assert!(inspect(&recorded_frame_wmf(&[] as &[Vec<u8>], bounds)).is_err());
    }
    assert!(inspect(&recorded_frame_wmf(&[] as &[Vec<u8>], [0, 0, 4096, 1024])).is_ok());
    let overflowing = [
        wmf_record(0x0103, &[8]),
        wmf_record(0x020b, &[0, 32760]),
        wmf_record(0x020c, &[48, 96]),
    ];
    assert!(inspect(&wmf(&overflowing, 96, 48)[22..]).is_err());
}

#[test]
fn ordinary_wmf_drawing_frames_are_stable_across_complete_save_restore_ownership() {
    let draw = wmf_record(0x041b, &[40, 88, 8, 8]);
    let save = wmf_record(0x001e, &[]);
    let restore = wmf_record(0x0127, &[0xffff]);
    let translated = wmf_record(0x020b, &[1, 1]);
    let balanced = [
        draw.clone(),
        save.clone(),
        translated.clone(),
        restore.clone(),
        draw.clone(),
    ];
    assert!(inspect(&recorded_frame_wmf(&balanced, [0, 0, 96, 48])).is_ok());
    let changed = [
        draw.clone(),
        save.clone(),
        translated,
        draw.clone(),
        restore.clone(),
    ];
    assert!(inspect(&recorded_frame_wmf(&changed, [0, 0, 96, 48])).is_err());
    for update in [wmf_record(0x0103, &[7]), wmf_record(0x020c, &[24, 48])] {
        assert!(inspect(&recorded_frame_wmf(
            &[draw.clone(), update, draw.clone()],
            [0, 0, 96, 48]
        ))
        .is_err());
    }
    let repeated = [
        draw.clone(),
        wmf_record(0x020b, &[0, 0]),
        wmf_record(0x020c, &[48, 96]),
        draw,
    ];
    assert!(inspect(&recorded_frame_wmf(&repeated, [0, 0, 96, 48])).is_ok());
    assert!(inspect(&recorded_frame_wmf(
        std::slice::from_ref(&save),
        [0, 0, 96, 48]
    ))
    .is_err());
    assert!(inspect(&recorded_frame_wmf(
        std::slice::from_ref(&restore),
        [0, 0, 96, 48]
    ))
    .is_err());
    for depth in [64, 65] {
        let mut records = vec![save.clone(); depth];
        records.extend(vec![restore.clone(); depth]);
        assert_eq!(
            inspect(&recorded_frame_wmf(&records, [0, 0, 96, 48])).is_ok(),
            depth == 64
        );
    }
}

#[test]
fn ordinary_wmf_nested_restore_dc_restores_mapping_and_discards_newer_states() {
    let draw = wmf_record(0x041b, &[40, 88, 8, 8]);
    let save = wmf_record(0x001e, &[]);
    let restore_two = wmf_record(0x0127, &[0xfffe]);
    let origin = wmf_record(0x020b, &[1, 1]);
    let extent = wmf_record(0x020c, &[24, 48]);
    let balanced = [
        draw.clone(),
        save.clone(),
        origin.clone(),
        save.clone(),
        extent.clone(),
        restore_two.clone(),
        draw.clone(),
    ];
    assert!(inspect(&recorded_frame_wmf(&balanced, [0, 0, 96, 48])).is_ok());

    let too_deep = [
        draw.clone(),
        save.clone(),
        origin,
        save.clone(),
        extent,
        wmf_record(0x0127, &[0xfffd]),
        draw,
    ];
    assert!(inspect(&recorded_frame_wmf(&too_deep, [0, 0, 96, 48])).is_err());
    for value in [1u16, 2] {
        assert!(inspect(&recorded_frame_wmf(
            &[save.clone(), wmf_record(0x0127, &[value])],
            [0, 0, 96, 48]
        ))
        .is_err());
        assert!(inspect(&recorded_frame_wmf(
            &[save.clone(), save.clone(), wmf_record(0x0127, &[value]),],
            [0, 0, 96, 48]
        ))
        .is_err());
    }
    assert!(inspect(&recorded_frame_wmf(
        &[save.clone(), save.clone(), restore_two],
        [0, 0, 96, 48]
    ))
    .is_ok());
}

#[test]
fn ordinary_wmf_keeps_complete_header_record_object_and_joint_resource_refusals() {
    let source = red_record_frame_wmf([0, 0, 96, 48]);
    for (offset, value) in [(0, 0), (2, 8), (4, 0), (10, 257), (16, 1)] {
        let mut broken = source.clone();
        put16(&mut broken, offset, value);
        assert!(inspect(&broken).is_err());
    }
    for (offset, value) in [(6, 0), (12, 0), (18, u32::MAX)] {
        let mut broken = source.clone();
        put32(&mut broken, offset, value);
        assert!(inspect(&broken).is_err());
    }
    for length in [0, 5, 17, 23, source.len() - 1, source.len() - 6] {
        assert!(inspect(&source[..length]).is_err());
    }
    let mut extra = source;
    extra.extend_from_slice(&[0; 2]);
    assert!(inspect(&extra).is_err());
    for record in [
        wmf_record(0x0626, &[]),
        wmf_record(0x0b41, &[]),
        wmf_record(0x0521, &[]),
        wmf_record(0x02fb, &[]),
        wmf_record(0x012d, &[0]),
        wmf_record(0x02fc, &[3, 0, 0, 0]),
    ] {
        assert!(inspect(&recorded_frame_wmf(&[record], [0, 0, 96, 48])).is_err());
    }
    let selected_delete = [
        wmf_record(0x02fc, &[0, 0xff, 0, 0]),
        wmf_record(0x012d, &[0]),
        wmf_record(0x01f0, &[0]),
    ];
    assert!(inspect(&recorded_frame_wmf(&selected_delete, [0, 0, 96, 48])).is_err());
    for count in [32768, 32769] {
        let mut values = vec![count as u16];
        values.resize(1 + count * 2, 0);
        let record = wmf_record(0x0325, &values);
        assert_eq!(
            inspect(&recorded_frame_wmf(
                std::slice::from_ref(&record),
                [0, 0, 1, 1]
            ))
            .is_ok(),
            count == 32768
        );
        assert!(inspect(&recorded_frame_wmf(&[record], [0, 0, 96, 48])).is_err());
    }
    for count in [4092, 4093] {
        let records = vec![wmf_record(0x0102, &[1]); count];
        assert_eq!(
            inspect(&recorded_frame_wmf(&records, [0, 0, 96, 48])).is_ok(),
            count == 4092
        );
    }
}

#[cfg(windows)]
#[test]
fn ordinary_wmf_real_memory_rendering_matches_explicit_frame_without_device_or_file_access() {
    for bounds in [[0, 0, 96, 48], [-32, -16, 64, 32]] {
        let source = red_record_frame_wmf(bounds);
        let decoded = decode_rgba(&source);
        assert_eq!(decoded.dimensions(), (96, 48));
        assert_eq!(decoded.get_pixel(48, 24).0, [255, 0, 0, 255]);
        let mut explicit = vec![0; 22];
        put32(&mut explicit, 0, 0x9ac6_cdd7);
        for (index, value) in bounds.iter().enumerate() {
            put16(&mut explicit, 6 + index * 2, *value as u16);
        }
        put16(&mut explicit, 14, 96);
        checksum(&mut explicit);
        explicit.extend_from_slice(&source);
        assert_eq!(decode_rgba(&explicit), decoded);
        for png in [
            super::super::images::import_png(&source).unwrap(),
            super::super::images::preview_png(&source).unwrap(),
            super::super::images::export_png(&source).unwrap(),
        ] {
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
            assert_eq!(image::load_from_memory(&png).unwrap().to_rgba8(), decoded);
        }
    }
    let large = red_record_frame_wmf([0, 0, 192, 96]);
    for (png, dimensions) in [
        (
            super::super::images::import_png(&large).unwrap(),
            (128, 128),
        ),
        (
            super::super::images::preview_png(&large).unwrap(),
            (128, 64),
        ),
        (super::super::images::export_png(&large).unwrap(), (192, 96)),
    ] {
        assert_eq!(
            image::load_from_memory(&png)
                .unwrap()
                .to_rgba8()
                .dimensions(),
            dimensions
        );
    }
}

#[cfg(windows)]
#[test]
fn ordinary_wmf_icon_candidate_publication_and_encrypted_reopen_preserve_complete_png_values() {
    use crate::vault::{custom_icons, VaultSession};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-record-frame-icons.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let before = session.require_db().unwrap().clone();
    let token = session
        .custom_icon_catalog_origin(session.revision)
        .unwrap();
    let sources = [
        red_record_frame_wmf([0, 0, 96, 48]),
        red_record_frame_wmf([-32, -16, 64, 32]),
        red_record_frame_wmf([0, 0, 192, 96]),
    ];
    let prepared = sources
        .iter()
        .map(|source| {
            custom_icons::prepare_custom_icon(source, Some("Synthetic recorded frame")).unwrap()
        })
        .collect();
    let result = session
        .import_custom_icons(prepared, session.revision, token)
        .unwrap();
    assert_eq!(result.uuids.len(), 3);
    assert_eq!(
        result
            .uuids
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        3
    );
    let db = session.require_db().unwrap();
    assert_eq!(db.config, before.config);
    assert!(crate::vault::meta_equal_without_journal(
        &db.meta,
        &before.meta
    ));
    assert_eq!(db.num_entries(), before.num_entries());
    assert_eq!(db.num_groups(), before.num_groups());
    let expected: std::collections::HashMap<_, _> = db
        .iter_all_custom_icons()
        .map(|icon| {
            assert_eq!(icon.entries(true).count(), 0);
            assert_eq!(icon.groups().count(), 0);
            assert!(icon.last_modification_time.is_none());
            assert!(icon.data.starts_with(b"\x89PNG\r\n\x1a\n"));
            let decoded = image::load_from_memory(&icon.data).unwrap().to_rgba8();
            assert_eq!(
                decoded
                    .get_pixel(decoded.width() / 2, decoded.height() / 2)
                    .0,
                [255, 0, 0, 255]
            );
            (icon.id(), icon.data.clone())
        })
        .collect();
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    assert_eq!(session.require_db().unwrap().num_custom_icons(), 3);
    for icon in session.require_db().unwrap().iter_all_custom_icons() {
        assert_eq!(Some(&icon.data), expected.get(&icon.id()));
    }
}

#[cfg(not(windows))]
#[test]
fn ordinary_wmf_non_windows_refuses_before_native_rasterization() {
    let source = red_record_frame_wmf([0, 0, 96, 48]);
    assert!(super::recognizes(&source));
    assert!(super::decode(&source).unwrap_err().contains("Windows"));
    assert!(super::super::images::import_png(&source).is_err());
}

#[test]
fn wmf_rounded_rectangles_admit_exact_signed_parameters_in_both_frame_contracts() {
    for bounds in [[0, 0, 96, 48], [-32, -16, 64, 32]] {
        let ordinary = red_round_rect_recorded_wmf(bounds);
        let admitted = inspect(&ordinary).unwrap();
        assert_eq!(admitted.kind, Kind::WmfRecordFrame { bounds });
        assert_eq!(admitted.primitive_work, 32);
        let placeable = explicit_placeable_recorded_wmf(&ordinary, bounds);
        let admitted = inspect(&placeable).unwrap();
        assert_eq!(admitted.kind, Kind::Wmf { bounds, inch: 96 });
        assert_eq!(admitted.primitive_work, 32);
    }
    let valid = [16, 24, 40, 88, 8, 8];
    for corners in [
        [0, 24],
        [16, 0],
        [0xffff, 24],
        [16, 0xffff],
        [4097, 24],
        [16, 4097],
    ] {
        let mut values = valid;
        values[..2].copy_from_slice(&corners);
        let ordinary = recorded_frame_wmf(&[wmf_record(0x061c, &values)], [0, 0, 96, 48]);
        assert!(inspect(&ordinary).is_err());
        assert!(inspect(&explicit_placeable_recorded_wmf(&ordinary, [0, 0, 96, 48])).is_err());
    }
    for values in [
        vec![16, 24, 40, 88, 8],
        vec![16, 24, 40, 88, 8, 8, 0],
        vec![16, 24, 8, 88, 8, 8],
        vec![16, 24, 40, 8, 8, 8],
        vec![16, 24, 40, 4105, 8, 8],
        vec![16, 24, 4105, 88, 8, 8],
    ] {
        let ordinary = recorded_frame_wmf(&[wmf_record(0x061c, &values)], [0, 0, 96, 48]);
        assert!(inspect(&ordinary).is_err());
        assert!(inspect(&explicit_placeable_recorded_wmf(&ordinary, [0, 0, 96, 48])).is_err());
    }
}

#[test]
fn wmf_rounded_rectangles_keep_weighted_aggregate_and_joint_canvas_limits() {
    let draw = wmf_record(0x061c, &[1, 1, 1, 1, 0, 0]);
    for count in [1024, 1025] {
        let records = vec![draw.clone(); count];
        let ordinary = recorded_frame_wmf(&records, [0, 0, 1, 1]);
        assert_eq!(inspect(&ordinary).is_ok(), count == 1024);
        assert_eq!(
            inspect(&explicit_placeable_recorded_wmf(&ordinary, [0, 0, 1, 1])).is_ok(),
            count == 1024
        );
    }
    for height in [2048, 2049] {
        let bounds = [0, 0, 1024, height];
        let ordinary = recorded_frame_wmf(std::slice::from_ref(&draw), bounds);
        assert_eq!(inspect(&ordinary).is_ok(), height == 2048);
        assert_eq!(
            inspect(&explicit_placeable_recorded_wmf(&ordinary, bounds)).is_ok(),
            height == 2048
        );
    }
    assert_eq!(
        inspect(&recorded_frame_wmf(&[draw], [0, 0, 1, 1]))
            .unwrap()
            .primitive_work,
        32
    );
}

#[test]
fn ordinary_wmf_round_rect_drawing_requires_its_current_frame_before_every_primitive() {
    let draw = wmf_record(0x061c, &[16, 24, 40, 88, 8, 8]);
    let late_frame = [
        draw.clone(),
        wmf_record(0x0103, &[8]),
        wmf_record(0x020b, &[0, 0]),
        wmf_record(0x020c, &[48, 96]),
    ];
    assert!(inspect(&wmf(&late_frame, 96, 48)[22..]).is_err());
    for changed in [
        wmf_record(0x020b, &[1, 1]),
        wmf_record(0x020c, &[24, 48]),
        wmf_record(0x0103, &[7]),
    ] {
        let records = [draw.clone(), changed, draw.clone()];
        assert!(inspect(&recorded_frame_wmf(&records, [0, 0, 96, 48])).is_err());
    }
    let balanced = [
        draw.clone(),
        wmf_record(0x001e, &[]),
        wmf_record(0x020b, &[1, 1]),
        wmf_record(0x0127, &[0xffff]),
        draw,
    ];
    assert!(inspect(&recorded_frame_wmf(&balanced, [0, 0, 96, 48])).is_ok());
    for kind in [0x0817, 0x081a, 0x0830] {
        let framed = recorded_frame_wmf(&[wmf_record(kind, &[0; 8])], [0, 0, 96, 48]);
        let admitted = inspect(&framed).unwrap();
        assert_eq!(
            admitted.kind,
            Kind::WmfRecordFrame {
                bounds: [0, 0, 96, 48]
            }
        );
        assert_eq!(admitted.primitive_work, 128);
        let unframed = wmf(&[wmf_record(kind, &[0; 8])], 96, 48);
        assert!(inspect(&unframed[22..]).is_err());
        let shifted = [
            wmf_record(kind, &[0; 8]),
            wmf_record(0x020b, &[1, 1]),
            wmf_record(kind, &[0; 8]),
        ];
        assert!(inspect(&recorded_frame_wmf(&shifted, [0, 0, 96, 48])).is_err());
    }
    assert!(inspect(&recorded_frame_wmf(
        &[wmf_record(0x0626, &[0; 8])],
        [0, 0, 96, 48]
    ))
    .is_err());
}

#[cfg(windows)]
#[test]
fn wmf_round_rect_memory_pixels_and_png_paths_match_explicit_placeable_controls() {
    for bounds in [[0, 0, 96, 48], [-32, -16, 64, 32]] {
        let ordinary = red_round_rect_recorded_wmf(bounds);
        let explicit = explicit_placeable_recorded_wmf(&ordinary, bounds);
        let decoded = decode_rgba(&ordinary);
        assert_eq!(decoded.dimensions(), (96, 48));
        assert_eq!(decoded.get_pixel(48, 24).0, [255, 0, 0, 255]);
        assert_eq!(decoded.get_pixel(8, 8).0[3], 0);
        assert_eq!(decode_rgba(&explicit), decoded);
        for source in [&ordinary, &explicit] {
            for png in [
                super::super::images::import_png(source).unwrap(),
                super::super::images::preview_png(source).unwrap(),
                super::super::images::export_png(source).unwrap(),
            ] {
                assert_eq!(image::load_from_memory(&png).unwrap().to_rgba8(), decoded);
            }
        }
    }
    let large = red_round_rect_recorded_wmf([0, 0, 192, 96]);
    for (png, expected) in [
        (
            super::super::images::import_png(&large).unwrap(),
            (128, 128),
        ),
        (
            super::super::images::preview_png(&large).unwrap(),
            (128, 64),
        ),
        (super::super::images::export_png(&large).unwrap(), (192, 96)),
    ] {
        assert_eq!(
            image::load_from_memory(&png)
                .unwrap()
                .to_rgba8()
                .dimensions(),
            expected
        );
    }
}

#[cfg(windows)]
#[test]
fn wmf_round_rect_icons_publish_once_with_complete_png_values_after_kdbx_reopen() {
    use crate::vault::{custom_icons, VaultSession};
    let _domain_guard = crate::vault::domain_worker_test_guard();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-rounded-wmf-icons.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let before = session.require_db().unwrap().clone();
    let before_file = std::fs::read(&path).unwrap();
    let revision = session.revision;
    let token = session.custom_icon_catalog_origin(revision).unwrap();
    let ordinary = red_round_rect_recorded_wmf([0, 0, 96, 48]);
    let sources = [
        ordinary.clone(),
        explicit_placeable_recorded_wmf(&ordinary, [0, 0, 96, 48]),
        red_round_rect_recorded_wmf([0, 0, 192, 96]),
    ];
    let prepared = sources
        .iter()
        .map(|source| {
            custom_icons::prepare_custom_icon(source, Some("Synthetic rounded WMF")).unwrap()
        })
        .collect();
    let result = session
        .import_custom_icons(prepared, revision, token)
        .unwrap();
    assert_eq!(session.revision, revision + 1);
    assert_eq!(result.uuids.len(), 3);
    assert_eq!(
        result
            .uuids
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        3
    );
    let db = session.require_db().unwrap();
    assert_eq!(db.config, before.config);
    assert!(crate::vault::meta_equal_without_journal(
        &db.meta,
        &before.meta
    ));
    assert_eq!(db.num_entries(), before.num_entries());
    assert_eq!(db.num_groups(), before.num_groups());
    let expected: std::collections::HashMap<_, _> = db
        .iter_all_custom_icons()
        .map(|icon| (icon.id(), icon.data.clone()))
        .collect();
    assert_eq!(std::fs::read(&path).unwrap(), before_file);
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    let reopened = session.require_db().unwrap();
    assert_eq!(reopened.num_custom_icons(), 3);
    for icon in reopened.iter_all_custom_icons() {
        assert_eq!(Some(&icon.data), expected.get(&icon.id()));
        assert!(icon.data.starts_with(b"\x89PNG\r\n\x1a\n"));
        let pixels = image::load_from_memory(&icon.data).unwrap().to_rgba8();
        assert_eq!(
            pixels.get_pixel(pixels.width() / 2, pixels.height() / 2).0,
            [255, 0, 0, 255]
        );
    }
}

#[cfg(not(windows))]
#[test]
fn wmf_round_rect_non_windows_keeps_native_decode_refusal() {
    let source = red_round_rect_recorded_wmf([0, 0, 96, 48]);
    assert!(super::recognizes(&source));
    assert!(inspect(&source).is_ok());
    assert!(super::decode(&source).unwrap_err().contains("Windows"));
    assert!(super::super::images::import_png(&source).is_err());
}

#[test]
fn emf_path_brackets_require_complete_ordered_operations_and_exact_records() {
    assert_eq!(inspect(&red_path_fill_emf()).unwrap().primitive_work, 8);
    assert_eq!(inspect(&red_clipped_emf()).unwrap().primitive_work, 24);
    assert_eq!(
        inspect(&path_rectangle_emf(Vec::new()))
            .unwrap()
            .primitive_work,
        4
    );
    assert_eq!(
        inspect(&path_rectangle_emf(vec![path_record(68)]))
            .unwrap()
            .primitive_work,
        4
    );
    assert_emf_ok_at(
        &[
            path_record(59),
            emf_record(27, &[8, 8]),
            emf_record(54, &[80, 32]),
            path_record(61),
            path_record(60),
            emf_record(62, &[8, 8, 80, 32]),
        ],
        96,
        48,
    );
    assert_emf_ok_at(
        &[
            emf_record(33, &[]),
            path_record(59),
            emf_record(42, &[8, 8, 88, 40]),
            path_record(60),
            emf_record(62, &[8, 8, 88, 40]),
            emf_record(34, &[-1]),
        ],
        96,
        48,
    );

    for records in [
        vec![path_record(59)],
        vec![path_record(60)],
        vec![path_record(61)],
        vec![
            path_record(59),
            emf_record(42, &[8, 8, 88, 40]),
            path_record(59),
            path_record(60),
        ],
        vec![
            path_record(59),
            emf_record(42, &[8, 8, 88, 40]),
            emf_record(62, &[8, 8, 88, 40]),
        ],
        vec![
            path_record(59),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(42, &[8, 8, 88, 40]),
            path_record(60),
        ],
        vec![
            path_record(59),
            emf_record(42, &[8, 8, 88, 40]),
            path_record(60),
            emf_record(33, &[]),
        ],
        vec![
            path_record(59),
            emf_record(42, &[8, 8, 88, 40]),
            path_record(60),
            emf_record(33, &[]),
            emf_record(34, &[-1]),
        ],
    ] {
        assert_emf_rejected_at(&records, 96, 48);
    }

    for kind in 59..=68 {
        assert_emf_rejected_at(&[emf_record(kind, &[0])], 96, 48);
    }
    for kind in [62, 63, 64] {
        assert_emf_rejected_at(
            &[
                path_record(59),
                emf_record(42, &[8, 8, 88, 40]),
                path_record(60),
                emf_record(kind, &[1_000_001, 0, 96, 48]),
            ],
            96,
            48,
        );
    }
    for mode in 1..=5 {
        assert!(inspect(&path_rectangle_emf(vec![emf_record(67, &[mode])])).is_ok());
    }
    for mode in [0, 6, -1] {
        assert!(inspect(&path_rectangle_emf(vec![emf_record(67, &[mode])])).is_err());
    }
}

#[test]
fn emf_path_work_is_weighted_for_paint_clip_flatten_and_widen() {
    assert_eq!(
        inspect(&path_rectangle_emf(vec![emf_record(62, &[8, 8, 88, 40])]))
            .unwrap()
            .primitive_work,
        8
    );
    assert_eq!(
        inspect(&path_rectangle_emf(vec![emf_record(64, &[8, 8, 88, 40])]))
            .unwrap()
            .primitive_work,
        12
    );
    assert_eq!(
        inspect(&path_rectangle_emf(vec![emf_record(63, &[8, 8, 88, 40])]))
            .unwrap()
            .primitive_work,
        16
    );
    assert_eq!(
        inspect(&path_rectangle_emf(vec![path_record(65)]))
            .unwrap()
            .primitive_work,
        8
    );
    assert_eq!(
        inspect(&path_rectangle_emf(vec![emf_record(67, &[5])]))
            .unwrap()
            .primitive_work,
        20
    );

    let with_pen = |width: i32, widen: bool| {
        let mut records = vec![
            emf_record(38, &[2, 0, width, 0, 0x000000ff]),
            emf_record(37, &[2]),
            path_record(59),
            emf_record(42, &[8, 8, 88, 40]),
            path_record(60),
        ];
        if widen {
            records.push(path_record(66));
        }
        emf(&records, 96, 48)
    };
    for width in [1, 2, 3] {
        assert!(inspect(&with_pen(width, true)).is_ok() == (width > 1));
    }
    assert_emf_rejected_at(
        &[
            path_record(59),
            emf_record(42, &[8, 8, 88, 40]),
            path_record(60),
            emf_record(37, &[0x80000007u32 as i32]),
            path_record(66),
        ],
        96,
        48,
    );
    assert_eq!(inspect(&with_pen(2, true)).unwrap().primitive_work, 256);
    let mut twice = vec![
        emf_record(38, &[2, 0, 2, 0, 0x000000ff]),
        emf_record(37, &[2]),
        path_record(59),
        emf_record(42, &[8, 8, 88, 40]),
        path_record(60),
    ];
    twice.push(path_record(66));
    twice.push(path_record(66));
    assert_emf_work_at(&twice, 1, 1, 16384);
    twice.push(path_record(66));
    assert_emf_rejected_at(&twice, 1, 1);

    assert_eq!(
        inspect(&path_polyline_emf(16384, true))
            .unwrap()
            .primitive_work,
        32768
    );
    assert!(inspect(&path_polyline_emf(16385, true)).is_err());
    assert_eq!(
        inspect(&path_polyline_emf(32768, false))
            .unwrap()
            .primitive_work,
        32768
    );
}

#[cfg(windows)]
#[test]
fn emf_path_fill_and_clip_render_through_the_private_native_memory_surface() {
    let filled = decode_rgba(&red_path_fill_emf());
    assert_eq!(filled.dimensions(), (98, 50));
    assert_eq!(filled.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(filled.get_pixel(4, 4).0[3], 0);

    let clipped = decode_rgba(&red_clipped_emf());
    assert_eq!(clipped.dimensions(), (98, 50));
    assert_eq!(clipped.get_pixel(24, 24).0, [255, 0, 0, 255]);
    assert_eq!(clipped.get_pixel(80, 24).0[3], 0);
}

#[test]
fn emf_elliptical_arcs_validate_exact_boxes_vectors_direction_and_work() {
    for kind in [45, 46, 47, 55] {
        let record = arc_record(kind, [8, 8, 88, 40], [48, 8], [48, 32]);
        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 128);
        assert_emf_ok_at(
            &[
                path_record(59),
                record.clone(),
                path_record(60),
                emf_record(62, &[8, 8, 88, 40]),
            ],
            96,
            48,
        );
        let mut short = record.clone();
        short.truncate(36);
        put32(&mut short, 4, 36);
        assert_emf_rejected_at(&[short], 96, 48);
        let mut trailing = record.clone();
        trailing.extend_from_slice(&[0; 4]);
        put32(&mut trailing, 4, 44);
        assert_emf_rejected_at(&[trailing], 96, 48);
        for at in [8, 12, 16, 20, 24, 28, 32, 36] {
            let mut invalid = record.clone();
            put32(&mut invalid, at, 1_000_001);
            assert_emf_rejected_at(&[invalid], 96, 48);
        }
    }
    for direction in [1, 2] {
        assert_emf_ok_at(&[emf_record(57, &[direction])], 96, 48);
    }
    for direction in [0, 3, -1] {
        assert_emf_rejected_at(&[emf_record(57, &[direction])], 96, 48);
    }
    assert_emf_rejected_at(
        &[
            emf_record(57, &[1]),
            path_record(59),
            emf_record(57, &[2]),
            arc_record(45, [0, 0, 96, 48], [96, 24], [0, 24]),
            path_record(60),
            path_record(68),
        ],
        96,
        48,
    );
    let arcs = vec![arc_record(45, [0, 0, 96, 48], [96, 24], [0, 24]); 256];
    assert_emf_work_at(&arcs, 1, 1, 32768);
    let mut too_many = arcs;
    too_many.push(arc_record(45, [0, 0, 96, 48], [96, 24], [0, 24]));
    assert_emf_rejected_at(&too_many, 1, 1);
}

#[test]
fn emf_polyline_to_accepts_current_position_chains_in_both_point_widths() {
    for kind in [6, 89] {
        assert_emf_work_at(
            &[
                emf_record(27, &[8, 8]),
                curve_record(kind, &[[16, 16], [80, 16], [80, 32]]),
            ],
            96,
            48,
            5,
        );
        assert_emf_work_at(&[curve_record(kind, &[[8, 8]])], 96, 48, 1);
        assert_emf_rejected_at(&[curve_record(kind, &[])], 96, 48);
        let record = curve_record(kind, &[[16, 16], [80, 16]]);
        let mut truncated = record.clone();
        let last = if kind == 89 { 4 } else { 8 };
        truncated.truncate(record.len() - last);
        let length = truncated.len() as u32;
        put32(&mut truncated, 4, length);
        assert_emf_rejected_at(&[truncated], 96, 48);
        let mut trailing = record.clone();
        trailing.extend_from_slice(&[0; 4]);
        let length = trailing.len() as u32;
        put32(&mut trailing, 4, length);
        assert_emf_rejected_at(&[trailing], 96, 48);
        assert_emf_ok_at(
            &[
                path_record(59),
                curve_record(kind, &[[16, 16], [80, 16], [80, 32]]),
                path_record(60),
                emf_record(62, &[16, 16, 80, 32]),
            ],
            96,
            48,
        );
    }
    assert_emf_work_at(&[curve_record(6, &vec![[0, 0]; 32768])], 1, 1, 32768);
    assert_emf_rejected_at(&[curve_record(6, &vec![[0, 0]; 32769])], 1, 1);
    assert_emf_rejected_at(&[curve_record(6, &[[1_000_001, 0]])], 96, 48);
}

#[cfg(windows)]
#[test]
fn real_emf_arcs_and_polyline_to_render_in_private_memory() {
    for kind in [45, 46, 47, 55] {
        let pixels = decode_rgba(&red_elliptical_arc_emf(kind));
        assert_eq!(pixels.dimensions(), (98, 50));
        assert!(pixels.pixels().any(|pixel| {
            pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
        }));
        if matches!(kind, 46 | 47) {
            assert_eq!(pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);
        }
    }
    for kind in [6, 89] {
        let pixels = decode_rgba(&red_polyline_to_emf(kind));
        assert_eq!(pixels.dimensions(), (98, 50));
        assert_eq!(pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);
        assert_eq!(pixels.get_pixel(4, 4).0[3], 0);
    }
}

#[test]
fn emf_polydraw_validates_aligned_layout_types_geometry_and_weighted_work() {
    for kind in [56, 92] {
        assert_emf_work_at(
            &[polydraw_record(kind, &[[0, 0], [8, 0], [8, 8]], &[6, 2, 3])],
            96,
            48,
            6,
        );
        assert_emf_work_at(
            &[
                path_record(59),
                polydraw_record(kind, &[[16, 16], [80, 16], [80, 32]], &[6, 2, 3]),
                path_record(60),
                emf_record(62, &[16, 16, 80, 32]),
            ],
            96,
            48,
            12,
        );
        assert_emf_work_at(
            &[polydraw_record(
                kind,
                &[[8, 40], [24, 4], [72, 4], [88, 40]],
                &[6, 4, 4, 5],
            )],
            96,
            48,
            98,
        );
        let record = polydraw_record(kind, &[[0, 0], [8, 0]], &[6, 2]);
        let mut trailing = record.clone();
        trailing.extend_from_slice(&[0; 4]);
        let length = trailing.len() as u32;
        put32(&mut trailing, 4, length);
        assert_emf_rejected_at(&[trailing], 96, 48);
        let mut truncated = record;
        truncated.truncate(truncated.len() - 4);
        let length = truncated.len() as u32;
        put32(&mut truncated, 4, length);
        assert_emf_rejected_at(&[truncated], 96, 48);
    }
    for types in [
        vec![],
        vec![0],
        vec![1],
        vec![7],
        vec![4],
        vec![4, 4],
        vec![5, 4, 4],
        vec![4, 5, 4],
    ] {
        let points = vec![[0, 0]; types.len()];
        assert_emf_rejected_at(&[polydraw_record(56, &points, &types)], 96, 48);
    }
    for types in [vec![2], vec![3], vec![6], vec![4, 4, 4], vec![4, 4, 5]] {
        let points = vec![[0, 0]; types.len()];
        assert_emf_ok_at(&[polydraw_record(56, &points, &types)], 96, 48);
    }
    assert_emf_rejected_at(&[polydraw_record(56, &[[1_000_001, 0]], &[6])], 96, 48);

    let lines = vec![[0, 0]; 16384];
    assert_emf_work_at(&[polydraw_record(56, &lines, &vec![2; 16384])], 1, 1, 32768);
    let lines = vec![[0, 0]; 16385];
    assert_emf_rejected_at(&[polydraw_record(56, &lines, &vec![2; 16385])], 1, 1);
    let curves = vec![[0, 0]; 1023];
    assert_emf_work_at(&[polydraw_record(56, &curves, &vec![4; 1023])], 1, 1, 32736);
    let curves = vec![[0, 0]; 1026];
    assert_emf_rejected_at(&[polydraw_record(56, &curves, &vec![4; 1026])], 1, 1);
}

#[cfg(windows)]
#[test]
fn real_emf_polydraw_paths_and_curves_render_in_private_memory() {
    for kind in [56, 92] {
        let filled = decode_rgba(&red_polydraw_path_emf(kind));
        assert_eq!(filled.dimensions(), (98, 50));
        assert_eq!(filled.get_pixel(48, 24).0, [255, 0, 0, 255]);
        assert_eq!(filled.get_pixel(4, 4).0[3], 0);

        let curved = decode_rgba(&red_polydraw_curve_emf(kind));
        assert_eq!(curved.dimensions(), (98, 50));
        assert!(
            (40..=56).any(|x| (8..=20).any(|y| {
                let pixel = curved
                    .get_pixel(x.min(curved.width() - 1), y.min(curved.height() - 1))
                    .0;
                pixel[0] > 200 && pixel[1] < 40 && pixel[2] < 40 && pixel[3] > 200
            })),
            "PolyDraw Bezier points must render above the endpoint line"
        );
    }
}

#[test]
fn emf_polypoly_records_require_matching_subpaths_and_exact_point_widths() {
    for kind in [7, 8, 90, 91] {
        let groups = vec![
            vec![[16, 16], [80, 16], [80, 32], [16, 32]],
            vec![[20, 4], [40, 4], [40, 10], [20, 10]],
        ];
        let record = polypoly_record(kind, &groups);
        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 8);
        let path = inspect(&emf(
            &[
                path_record(59),
                record.clone(),
                path_record(60),
                emf_record(63, &[16, 16, 80, 32]),
            ],
            96,
            48,
        ));
        assert_eq!(path.unwrap().primitive_work, 32);

        let mut truncated = record.clone();
        truncated.truncate(record.len() - 4);
        let length = truncated.len() as u32;
        put32(&mut truncated, 4, length);
        assert_emf_rejected_at(&[truncated], 96, 48);
        let mut trailing = record.clone();
        trailing.extend_from_slice(&[0; 4]);
        let length = trailing.len() as u32;
        put32(&mut trailing, 4, length);
        assert_emf_rejected_at(&[trailing], 96, 48);

        let mut bad_count = record;
        put32(&mut bad_count, 28, 7);
        assert_emf_rejected_at(&[bad_count], 96, 48);
    }
    for kind in [7, 90] {
        let too_short = polypoly_record(kind, &[vec![[0, 0]]]);
        assert_emf_rejected_at(&[too_short], 96, 48);
    }
    for kind in [8, 91] {
        let too_short = polypoly_record(kind, &[vec![[0, 0], [8, 0]]]);
        assert_emf_rejected_at(&[too_short], 96, 48);
    }
    for kind in [7, 8] {
        assert_emf_rejected_at(
            &[polypoly_record(
                kind,
                &[vec![[1_000_001, 0], [8, 0], [8, 8]]],
            )],
            96,
            48,
        );
    }
    assert_emf_rejected_at(&[emf_record(7, &[0, 0, 96, 48, 0, 0])], 96, 48);
    let groups = vec![vec![[0, 0]; 4]; 8192];
    assert_emf_work_at(&[polypoly_record(7, &groups)], 1, 1, 32768);
    let mut groups = vec![vec![[0, 0]; 2]; 16384];
    groups.push(vec![[0, 0]; 2]);
    assert_emf_rejected_at(&[polypoly_record(7, &groups)], 1, 1);
}

#[test]
fn emf_angle_arc_validates_finite_bounded_angles_radius_and_turn_work() {
    for sweep in [0.0, 180.0, -180.0, 360.0, 3600.0] {
        let record = angle_arc_record([48, 24], 16, 0.0, sweep);
        let expected = if sweep.abs() <= 3600.0 {
            ((sweep.abs() / 360.0).ceil() as usize).max(1) * 128
        } else {
            unreachable!()
        };
        assert_emf_work_at(&[record], 96, 48, expected);
    }
    assert_emf_work_at(&[angle_arc_record([48, 24], 16, 0.0, 360.1)], 96, 48, 256);
    assert_emf_work_at(
        &[
            path_record(59),
            angle_arc_record([48, 24], 16, 0.0, 180.0),
            path_record(60),
            emf_record(64, &[8, 8, 88, 40]),
        ],
        96,
        48,
        384,
    );
    for sweep in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 3600.1, -3600.1] {
        let record = angle_arc_record([48, 24], 16, 0.0, sweep);
        assert_emf_rejected_at(&[record], 96, 48);
    }
    for start in [f32::NAN, f32::INFINITY, 3600.1, -3600.1] {
        let record = angle_arc_record([48, 24], 16, start, 180.0);
        assert_emf_rejected_at(&[record], 96, 48);
    }
    for radius in [0, 4097, -1] {
        let record = angle_arc_record([48, 24], radius, 0.0, 180.0);
        assert_emf_rejected_at(&[record], 96, 48);
    }
    assert_emf_rejected_at(&[angle_arc_record([1_000_001, 24], 16, 0.0, 180.0)], 96, 48);
    let record = angle_arc_record([48, 24], 16, 0.0, 180.0);
    let mut truncated = record.clone();
    truncated.truncate(record.len() - 4);
    let length = truncated.len() as u32;
    put32(&mut truncated, 4, length);
    assert_emf_rejected_at(&[truncated], 96, 48);
    let arcs = vec![angle_arc_record([0, 0], 1, 0.0, 0.0); 256];
    assert_emf_work_at(&arcs, 1, 1, 32768);
    let mut too_many = arcs;
    too_many.push(angle_arc_record([0, 0], 1, 0.0, 0.0));
    assert_emf_rejected_at(&too_many, 1, 1);
}

#[cfg(windows)]
#[test]
fn real_emf_polypoly_and_angle_arc_render_in_private_memory() {
    for kind in [8, 91] {
        let pixels = decode_rgba(&red_polypolygon_emf(kind));
        assert_eq!(pixels.dimensions(), (98, 50));
        assert_eq!(pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);
        assert_eq!(pixels.get_pixel(28, 8).0, [255, 0, 0, 255]);
        assert_eq!(pixels.get_pixel(4, 4).0[3], 0);
    }
    for kind in [7, 90] {
        let pixels = decode_rgba(&red_polypolyline_emf(kind));
        assert_eq!(pixels.dimensions(), (98, 50));
        assert_eq!(pixels.get_pixel(48, 12).0, [255, 0, 0, 255]);
        assert_eq!(pixels.get_pixel(32, 30).0, [255, 0, 0, 255]);
    }
    let pixels = decode_rgba(&red_angle_arc_emf());
    assert_eq!(pixels.dimensions(), (98, 50));
    assert_eq!(pixels.get_pixel(64, 24).0, [255, 0, 0, 255]);
    assert_eq!(pixels.get_pixel(32, 24).0, [255, 0, 0, 255]);
}

#[test]
fn emf_set_pixel_requires_exact_layout_bounded_point_and_color() {
    assert_emf_work_at(&[emf_record(15, &[48, 24, 0x000000ff])], 96, 48, 1);
    for record in [
        emf_record(15, &[1_000_001, 0, 0]),
        emf_record(15, &[0, -1_000_001, 0]),
        emf_record(15, &[0, 0, 0x01000000]),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
    let record = emf_record(15, &[0, 0, 0]);
    for malformed in [record[..16].to_vec(), [record.as_slice(), &[0; 4]].concat()] {
        assert_emf_rejected_at(&[malformed], 96, 48);
    }
    assert_emf_rejected_at(
        &[
            path_record(59),
            emf_record(15, &[48, 24, 0x000000ff]),
            path_record(60),
        ],
        96,
        48,
    );
}

#[cfg(windows)]
#[test]
fn real_emf_set_pixel_renders_one_exact_pixel_in_private_memory() {
    let pixels = decode_emf_rgba(&[emf_record(15, &[48, 24, 0x000000ff])], 97, 49);
    assert_eq!(pixels.dimensions(), (98, 50));
    assert_eq!(pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(pixels.get_pixel(47, 24).0[3], 0);
    assert_eq!(pixels.get_pixel(48, 25).0[3], 0);
}

#[test]
fn emf_rectangular_clip_edits_and_offset_refusal_require_exact_layouts_and_work() {
    let records = [
        emf_record(29, &[16, 8, 80, 40]),
        emf_record(30, &[16, 8, 80, 40]),
    ];
    for record in &records {
        assert_emf_work_at(std::slice::from_ref(record), 96, 48, 128);
    }
    for record in [
        emf_record(29, &[0, 0, 1_000_001, 1]),
        emf_record(30, &[0, -1_000_001, 1, 1]),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
    // GDI+ private-memory playback ignores EMR_OFFSETCLIPRGN, so admission
    // refuses record 26 instead of drawing the file without its offset.
    for offset in [
        emf_record(26, &[0, 0]),
        emf_record(26, &[8, -8]),
        emf_record(26, &[1_000_001, 0]),
    ] {
        assert_emf_rejected_at(&[offset], 96, 48);
    }
    for record in records {
        assert_emf_rejected_at(&[path_record(59), record.clone(), path_record(60)], 96, 48);
        let mut truncated = record.clone();
        truncated.truncate(record.len() - 4);
        assert_emf_rejected_at(&[truncated], 96, 48);
        let mut trailing = record;
        trailing.extend_from_slice(&[0; 4]);
        assert_emf_rejected_at(&[trailing], 96, 48);
    }
    let edits = vec![emf_record(30, &[0, 0, 1, 1]); 256];
    assert_emf_work_at(&edits, 1, 1, 32768);
    let mut too_many = edits;
    too_many.push(emf_record(30, &[0, 0, 1, 1]));
    assert_emf_rejected_at(&too_many, 1, 1);
}

#[test]
fn emf_set_metaregion_requires_exact_empty_layout_and_work() {
    let record = emf_record(28, &[]);
    assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 128);
    for invalid in [emf_record(28, &[0]), record[..4].to_vec()] {
        assert_emf_rejected_at(&[invalid], 96, 48);
    }
    assert_emf_rejected_at(&[path_record(59), record.clone(), path_record(60)], 96, 48);
    let edits = vec![record; 256];
    assert_emf_work_at(&edits, 1, 1, 32768);
    let mut too_many = edits;
    too_many.push(emf_record(28, &[]));
    assert_emf_rejected_at(&too_many, 1, 1);
}

#[cfg(windows)]
#[test]
fn real_emf_set_metaregion_preserves_saved_clip_in_private_memory() {
    let metaregion = red_filled_canvas(&[
        emf_record(30, &[8, 8, 48, 40]),
        emf_record(28, &[]),
        region_record(5, &[[0, 0, 96, 48]]),
    ]);
    let pixels = decode_rgba(&metaregion);
    assert_eq!(pixels.dimensions(), (98, 50));
    assert_pixel_color(&pixels, &[(8, 8), (32, 24), (47, 39)], [255, 0, 0, 255]);
    assert_clear_alpha(&pixels, &[(4, 4), (7, 8), (48, 24), (32, 40)]);
}

#[cfg(windows)]
#[test]
fn real_emf_exclude_and_intersect_clips_render_in_private_memory() {
    let plain = decode_rgba(&red_filled_canvas(&[]));
    assert_eq!(plain.dimensions(), (98, 50));
    assert_eq!(plain.get_pixel(4, 4).0, [255, 0, 0, 255]);
    assert_eq!(plain.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(plain.get_pixel(96, 24).0[3], 0);

    // GDI+ private-memory playback ignores EMR_OFFSETCLIPRGN, so the complete
    // file must be refused rather than rendered as if it were unclipped.
    let offset = red_filled_canvas(&[emf_record(26, &[8, 8])]);
    assert!(super::decode(&offset).is_err());

    let intersected = decode_rgba(&red_filled_canvas(&[emf_record(30, &[16, 8, 80, 40])]));
    assert_eq!(intersected.dimensions(), (98, 50));
    assert_eq!(intersected.get_pixel(16, 8).0, [255, 0, 0, 255]);
    assert_eq!(intersected.get_pixel(79, 39).0, [255, 0, 0, 255]);
    assert_eq!(intersected.get_pixel(15, 8).0[3], 0);
    assert_eq!(intersected.get_pixel(48, 7).0[3], 0);
    assert_eq!(intersected.get_pixel(8, 24).0[3], 0);
    assert_eq!(intersected.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(intersected.get_pixel(80, 24).0[3], 0);
    assert_eq!(intersected.get_pixel(48, 44).0[3], 0);

    let excluded = decode_rgba(&red_filled_canvas(&[emf_record(29, &[32, 16, 64, 32])]));
    assert_eq!(excluded.dimensions(), (98, 50));
    assert_eq!(excluded.get_pixel(32, 16).0[3], 0);
    assert_eq!(excluded.get_pixel(48, 24).0[3], 0);
    assert_eq!(excluded.get_pixel(63, 31).0[3], 0);
    assert_eq!(excluded.get_pixel(64, 32).0, [255, 0, 0, 255]);
    assert_eq!(excluded.get_pixel(8, 24).0, [255, 0, 0, 255]);
    assert_eq!(excluded.get_pixel(80, 24).0, [255, 0, 0, 255]);
    assert_eq!(excluded.get_pixel(48, 44).0, [255, 0, 0, 255]);
}

#[test]
fn emf_set_world_transform_requires_exact_bounded_invertible_matrix() {
    let valid = xform_record(35, [1.0, 0.0, 0.0, 1.0, 24.0, 8.0], None);
    assert_emf_work_at(std::slice::from_ref(&valid), 96, 48, 1);
    for matrix in [
        [0.0, 1.0, -1.0, 0.0, 48.0, 24.0],
        [-64.0, 0.0, 0.0, 64.0, 1_000_000.0, -1_000_000.0],
    ] {
        assert_emf_ok_at(&[xform_record(35, matrix, None)], 96, 48);
    }
    for matrix in [
        [f32::NAN, 0.0, 0.0, 1.0, 0.0, 0.0],
        [f32::INFINITY, 0.0, 0.0, 1.0, 0.0, 0.0],
        [65.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        [-65.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 1.0, 1_000_001.0, 0.0],
        [1.0, 0.0, 0.0, 1.0, 0.0, -1_000_001.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, f32::MIN_POSITIVE, 0.0, 0.0],
    ] {
        assert_emf_rejected_at(&[xform_record(35, matrix, None)], 96, 48);
    }
    for malformed in [valid[..28].to_vec(), [valid.as_slice(), &[0; 4]].concat()] {
        assert_emf_rejected_at(&[malformed], 96, 48);
    }
    assert_emf_rejected_at(&[path_record(59), valid, path_record(60)], 96, 48);
}

#[test]
fn emf_modify_world_transform_tracks_bounded_composition_and_restore() {
    let identity = xform_record(
        36,
        [
            f32::NAN,
            f32::INFINITY,
            -64.0,
            64.0,
            1_000_000.0,
            -1_000_000.0,
        ],
        Some(1),
    );
    assert_emf_work_at(std::slice::from_ref(&identity), 96, 48, 1);
    let set = xform_record(36, [2.0, 0.0, 0.0, 2.0, 24.0, 8.0], Some(4));
    assert_emf_work_at(std::slice::from_ref(&set), 96, 48, 1);
    for mode in [2, 3] {
        assert_emf_ok_at(
            &[xform_record(
                36,
                [2.0, 0.0, 0.0, 2.0, 24.0, 8.0],
                Some(mode),
            )],
            96,
            48,
        );
    }
    for mode in [0, 5, u32::MAX] {
        assert_emf_rejected_at(
            &[xform_record(36, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], Some(mode))],
            96,
            48,
        );
    }
    for mode in [2, 3, 4] {
        for matrix in [
            [f32::NAN, 0.0, 0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            [65.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        ] {
            assert_emf_rejected_at(&[xform_record(36, matrix, Some(mode))], 96, 48);
        }
    }
    let translated = xform_record(35, [1.0, 0.0, 0.0, 1.0, 600_000.0, 0.0], None);
    let scaled = xform_record(36, [2.0, 0.0, 0.0, 2.0, 0.0, 0.0], Some(2));
    assert_emf_ok_at(&[translated.clone(), scaled], 96, 48);
    let scaled = xform_record(36, [2.0, 0.0, 0.0, 2.0, 0.0, 0.0], Some(3));
    assert_emf_rejected_at(&[translated, scaled], 96, 48);
    for mode in [2, 3] {
        let sequence = [
            xform_record(35, [1.0, 0.0, 0.0, 1.0e-5, 0.0, 0.0], None),
            xform_record(36, [1.0, 0.0, 0.0, 1.0e-5, 0.0, 0.0], Some(mode)),
        ];
        assert_emf_rejected_at(&sequence, 96, 48);
        let sequence = [
            xform_record(35, [64.0, 0.0, 0.0, 1.0, 0.0, 0.0], None),
            xform_record(36, [2.0, 0.0, 0.0, 1.0, 0.0, 0.0], Some(mode)),
        ];
        assert_emf_rejected_at(&sequence, 96, 48);
    }
    let restored_overflow = [
        xform_record(35, [64.0, 0.0, 0.0, 1.0, 0.0, 0.0], None),
        emf_record(33, &[]),
        xform_record(36, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], Some(1)),
        emf_record(34, &[-1]),
        xform_record(36, [2.0, 0.0, 0.0, 1.0, 0.0, 0.0], Some(2)),
    ];
    assert_emf_rejected_at(&restored_overflow, 96, 48);
    for malformed in [set[..32].to_vec(), [set.as_slice(), &[0; 4]].concat()] {
        assert_emf_rejected_at(&[malformed], 96, 48);
    }
    assert_emf_rejected_at(&[path_record(59), set, path_record(60)], 96, 48);
}

#[cfg(windows)]
#[test]
fn real_emf_set_world_transform_scales_and_rotates_in_private_memory() {
    let scaled = decode_rgba(&red_rectangle_with_transform(
        xform_record(35, [2.0, 0.0, 0.0, 2.0, 24.0, 8.0], None),
        [8, 8, 16, 16],
    ));
    assert_eq!(scaled.dimensions(), (98, 50));
    assert_eq!(scaled.get_pixel(48, 32).0, [255, 0, 0, 255]);
    assert_eq!(scaled.get_pixel(12, 12).0[3], 0);
    assert_eq!(scaled.get_pixel(36, 20).0[3], 0);

    let rotated = decode_rgba(&red_rectangle_with_transform(
        xform_record(35, [0.0, 1.0, -1.0, 0.0, 48.0, 24.0], None),
        [16, 24, 24, 32],
    ));
    assert_eq!(rotated.dimensions(), (98, 50));
    assert_eq!(rotated.get_pixel(20, 44).0, [255, 0, 0, 255]);
    assert_eq!(rotated.get_pixel(20, 28).0[3], 0);
    assert_eq!(rotated.get_pixel(48, 24).0[3], 0);
}

#[cfg(windows)]
#[test]
fn real_emf_modify_world_transform_set_identity_and_restore_render_in_private_memory() {
    let set = decode_rgba(&red_rectangle_after_records(
        vec![xform_record(36, [1.0, 0.0, 0.0, 1.0, 24.0, 8.0], Some(4))],
        [8, 8, 16, 16],
    ));
    assert_eq!(set.dimensions(), (98, 50));
    assert_eq!(set.get_pixel(36, 20).0, [255, 0, 0, 255]);
    assert_eq!(set.get_pixel(12, 12).0[3], 0);

    let identity = decode_rgba(&red_rectangle_after_records(
        vec![
            xform_record(35, [2.0, 0.0, 0.0, 2.0, 24.0, 8.0], None),
            xform_record(36, [0.0; 6], Some(1)),
        ],
        [8, 8, 16, 16],
    ));
    assert_eq!(identity.get_pixel(12, 12).0, [255, 0, 0, 255]);
    assert_eq!(identity.get_pixel(48, 32).0[3], 0);

    let restored = decode_rgba(&red_rectangle_after_records(
        vec![
            xform_record(35, [1.0, 0.0, 0.0, 1.0, 24.0, 8.0], None),
            emf_record(33, &[]),
            xform_record(35, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], None),
            emf_record(34, &[-1]),
        ],
        [8, 8, 16, 16],
    ));
    assert_eq!(restored.get_pixel(36, 20).0, [255, 0, 0, 255]);
    assert_eq!(restored.get_pixel(12, 12).0[3], 0);
}

#[cfg(windows)]
#[test]
fn real_emf_modify_world_transform_multipliers_render_in_private_memory() {
    let left_mode = decode_rgba(&red_rectangle_after_records(
        vec![
            xform_record(35, [1.0, 0.0, 0.0, 1.0, 24.0, 8.0], None),
            xform_record(36, [2.0, 0.0, 0.0, 2.0, 0.0, 0.0], Some(2)),
        ],
        [8, 8, 16, 16],
    ));
    assert_eq!(left_mode.dimensions(), (98, 50));
    assert_eq!(left_mode.get_pixel(48, 32).0, [255, 0, 0, 255]);
    assert_eq!(left_mode.get_pixel(70, 40).0[3], 0);

    let right_mode = decode_rgba(&red_rectangle_after_records(
        vec![
            xform_record(35, [1.0, 0.0, 0.0, 1.0, 24.0, 8.0], None),
            xform_record(36, [2.0, 0.0, 0.0, 2.0, 0.0, 0.0], Some(3)),
        ],
        [8, 8, 16, 16],
    ));
    assert_eq!(right_mode.dimensions(), (98, 50));
    assert_eq!(right_mode.get_pixel(70, 40).0, [255, 0, 0, 255]);
    assert_eq!(right_mode.get_pixel(48, 32).0[3], 0);
}

#[test]
fn emf_set_brush_origin_requires_exact_layout_and_bounded_point() {
    let valid = emf_record(13, &[4, -4]);
    assert_emf_work_at(std::slice::from_ref(&valid), 96, 48, 1);
    for record in [
        emf_record(13, &[1_000_001, 0]),
        emf_record(13, &[0, -1_000_001]),
        [valid.as_slice(), &[0; 4]].concat(),
        valid[..12].to_vec(),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
    assert_emf_rejected_at(&[path_record(59), valid, path_record(60)], 96, 48);
}

#[cfg(windows)]
#[test]
fn real_emf_set_brush_origin_shifts_hatch_pattern_in_private_memory() {
    let default = decode_rgba(&hatched_rectangle_emf(None));
    let shifted = decode_rgba(&hatched_rectangle_emf(Some([4, 4])));
    assert_eq!(default.dimensions(), (98, 50));
    assert_eq!(shifted.dimensions(), (98, 50));
    assert!(default.pixels().any(|pixel| {
        pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
    }));
    assert_ne!(default.as_raw(), shifted.as_raw());
}

#[test]
fn emf_text_state_records_require_exact_layouts_and_valid_values() {
    for value in [0, 1, 2, 6, 8, 0x18, 0x11f] {
        assert_emf_work_at(&[emf_record(22, &[value])], 96, 48, 1);
    }
    for value in [4, 0x10, 0x20, 0x200, 0x104, 0xffff_ffffu32 as i32] {
        assert_emf_rejected_at(&[emf_record(22, &[value])], 96, 48);
    }
    let color_record = emf_record(24, &[0x0000ff00]);
    assert_emf_work_at(std::slice::from_ref(&color_record), 96, 48, 1);
    for record in [
        emf_record(24, &[0x01000000]),
        [color_record.as_slice(), &[0; 4]].concat(),
        color_record[..8].to_vec(),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
    for record in [emf_record(22, &[0]), color_record] {
        assert_emf_rejected_at(&[path_record(59), record.clone(), path_record(60)], 96, 48);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_text_state_preserves_vector_output_in_private_memory() {
    let baseline = decode_rgba(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]));
    let with_text_state = decode_rgba(&red_rectangle_after_records(
        vec![emf_record(22, &[0x0000011f]), emf_record(24, &[0x0000ff00])],
        [8, 8, 88, 40],
    ));
    assert_eq!(baseline.dimensions(), (98, 50));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(baseline.as_raw(), with_text_state.as_raw());
}

#[test]
fn emf_mapper_stretch_and_miter_state_require_exact_layouts_and_valid_values() {
    for flags in [0, 1] {
        let record = emf_record(16, &[flags]);
        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 1);
        assert_emf_rejected_at(&[path_record(59), record, path_record(60)], 96, 48);
    }
    let mapper = emf_record(16, &[0]);
    for record in [
        emf_record(16, &[2]),
        emf_record(16, &[-1]),
        [mapper.as_slice(), &[0; 4]].concat(),
        mapper[..8].to_vec(),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
    for mode in [1, 2, 3, 4] {
        let record = emf_record(21, &[mode]);
        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 1);
        assert_emf_rejected_at(&[path_record(59), record, path_record(60)], 96, 48);
    }
    let stretch = emf_record(21, &[1]);
    for record in [
        emf_record(21, &[0]),
        emf_record(21, &[5]),
        emf_record(21, &[-1]),
        [stretch.as_slice(), &[0; 4]].concat(),
        stretch[..8].to_vec(),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
    for limit in [0u32, 1, 2, 3, 4, 10, 65_535] {
        let record = miter_limit_record(limit);
        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 1);
        assert_emf_rejected_at(&[path_record(59), record, path_record(60)], 96, 48);
    }
    let miter = miter_limit_record(1);
    for record in [
        miter_limit_record(65_536),
        miter_limit_record(u32::MAX),
        emf_record(58, &[0.5f32.to_bits() as i32]),
        emf_record(58, &[1.0f32.to_bits() as i32]),
        [miter.as_slice(), &[0; 4]].concat(),
        miter[..8].to_vec(),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_mapper_stretch_and_miter_state_preserve_vector_output_in_private_memory() {
    let baseline = decode_rgba(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]));
    let with_state = decode_rgba(&red_rectangle_after_records(
        vec![
            emf_record(16, &[1]),
            emf_record(21, &[4]),
            miter_limit_record(1),
        ],
        [8, 8, 88, 40],
    ));
    assert_eq!(baseline.dimensions(), (98, 50));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(baseline.as_raw(), with_state.as_raw());
}

#[cfg(windows)]
#[test]
fn real_emf_miter_limits_change_geometric_polyline_joins_in_private_memory() {
    let default = decode_rgba(&emf_geometric_miter_curve(&[]));
    let zero = decode_rgba(&emf_geometric_miter_curve(&[0]));
    let bevel = decode_rgba(&emf_geometric_miter_curve(&[1]));
    let miter = decode_rgba(&emf_geometric_miter_curve(&[10]));
    let bevel_then_zero = decode_rgba(&emf_geometric_miter_curve(&[1, 0]));
    let bevel_then_miter = decode_rgba(&emf_geometric_miter_curve(&[1, 10]));
    assert_eq!(default.as_raw(), zero.as_raw());
    assert_eq!(default.as_raw(), miter.as_raw());
    assert_eq!(bevel.as_raw(), bevel_then_zero.as_raw());
    assert_eq!(miter.as_raw(), bevel_then_miter.as_raw());
    assert_ne!(bevel.as_raw(), miter.as_raw());
    for pixels in [&default, &bevel, &miter] {
        assert!(
            pixels
                .pixels()
                .filter(|pixel| pixel.0[3] != 0
                    && pixel.0[0] > 200
                    && pixel.0[1] < 60
                    && pixel.0[2] < 60)
                .count()
                >= 40
        );
    }
}

#[test]
fn emf_scale_window_and_viewport_extents_require_nonzero_bounded_operands() {
    for kind in [31, 32] {
        for operands in [
            [2, 1, 1, 1],
            [-1, 2, -2, 1],
            [1_000_000, 1, 1, 1_000_000],
            [-1_000_000, 1_000_000, 1, -1_000_000],
        ] {
            let record = emf_record(kind, &operands);
            assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 1);
            assert_emf_rejected_at(&[path_record(59), record, path_record(60)], 96, 48);
        }
        let valid = emf_record(kind, &[2, 1, 1, 1]);
        for record in [
            emf_record(kind, &[0, 1, 1, 1]),
            emf_record(kind, &[1, 0, 1, 1]),
            emf_record(kind, &[1, 1, 0, 1]),
            emf_record(kind, &[1, 1, 1, 0]),
            emf_record(kind, &[1_000_001, 1, 1, 1]),
            emf_record(kind, &[1, -1_000_001, 1, 1]),
            emf_record(kind, &[1, 1, 1_000_001, 1]),
            emf_record(kind, &[1, 1, 1, -1_000_001]),
            [valid.as_slice(), &[0; 4]].concat(),
            valid[..20].to_vec(),
        ] {
            assert_emf_rejected_at(&[record], 96, 48);
        }
    }
}

#[cfg(windows)]
#[test]
fn real_emf_scale_window_and_viewport_extents_change_private_memory_output() {
    let baseline = decode_rgba(&scaled_mapping_rectangle_emf(None));
    assert_eq!(baseline.dimensions(), (98, 50));
    assert!(baseline.pixels().any(|pixel| {
        pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
    }));
    for (kind, operands) in [(31, [2, 1, 1, 1]), (32, [2, 1, 1, 1])] {
        let scaled = decode_rgba(&scaled_mapping_rectangle_emf(Some((kind, operands))));
        assert_eq!(scaled.dimensions(), (98, 50));
        assert!(scaled.pixels().any(|pixel| {
            pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
        }));
        assert_ne!(baseline.as_raw(), scaled.as_raw());
    }
}

#[test]
fn emf_ext_select_clip_region_requires_bounded_rectangular_data() {
    let valid = region_record(5, &[[24, 12, 72, 36]]);
    assert_emf_work_at(std::slice::from_ref(&valid), 96, 48, 132);
    assert_emf_work_at(
        &[region_record(1, &[[0, 0, 8, 8], [16, 16, 24, 24]])],
        96,
        48,
        136,
    );
    let empty_copy = region_record(5, &[]);
    assert_emf_work_at(std::slice::from_ref(&empty_copy), 96, 48, 128);
    assert_emf_rejected_at(&[path_record(59), valid.clone(), path_record(60)], 96, 48);
    assert_emf_rejected_at(
        &[path_record(59), empty_copy.clone(), path_record(60)],
        96,
        48,
    );

    let mut invalid = vec![
        region_record(0, &[[24, 12, 72, 36]]),
        region_record(6, &[[24, 12, 72, 36]]),
        region_record(0, &[]),
        region_record(5, &[[24, 12, 24, 36]]),
        valid[..60].to_vec(),
        [valid.as_slice(), &[0; 4]].concat(),
        empty_copy[..12].to_vec(),
        [empty_copy.as_slice(), &[0; 4]].concat(),
    ];
    for mode in 1..=4 {
        invalid.push(region_record(mode, &[]));
    }
    invalid.push(mutated32(&empty_copy, 8, 4));
    invalid.push(mutated32(&valid, 16, 28));
    invalid.push(mutated32(&valid, 20, 2));
    invalid.push(mutated32(&valid, 24, 0));
    invalid.push(mutated32(&valid, 28, 12));
    invalid.push(mutated32(&valid, 48, 8));
    invalid.push(mutated32(&valid, 56, 24));
    invalid.push(mutated32(&valid, 8, 44));
    assert_emf_invalid(&invalid, 96, 48);

    let dense = vec![[0, 0, 1, 1]; 1024];
    assert_emf_work_at(&[region_record(5, &dense)], 1, 1, 4224);
    let too_dense = vec![[0, 0, 1, 1]; 1025];
    assert_emf_rejected_at(&[region_record(5, &too_dense)], 1, 1);
    let edits = vec![region_record(5, &[[0, 0, 1, 1]]); 248];
    assert_emf_work_at(&edits, 1, 1, 32736);
    let mut too_many = edits;
    too_many.push(region_record(5, &[[0, 0, 1, 1]]));
    assert_emf_rejected_at(&too_many, 1, 1);

    let empty_resets = vec![region_record(5, &[]); 256];
    assert_emf_work_at(&empty_resets, 1, 1, 32768);
    let mut too_many_empty_resets = empty_resets;
    too_many_empty_resets.push(region_record(5, &[]));
    assert_emf_rejected_at(&too_many_empty_resets, 1, 1);
}

#[cfg(windows)]
#[test]
fn real_emf_ext_select_clip_region_renders_modes_in_private_memory() {
    let copy = region_record(5, &[[24, 12, 72, 36]]);
    let copied = decode_rgba(&red_filled_canvas(&[copy]));
    assert_eq!(copied.dimensions(), (98, 50));
    assert_eq!(copied.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(copied.get_pixel(30, 20).0, [255, 0, 0, 255]);
    assert_eq!(copied.get_pixel(65, 30).0, [255, 0, 0, 255]);
    for (x, y) in [(4, 4), (48, 4), (90, 24), (48, 44)] {
        assert_eq!(copied.get_pixel(x, y).0[3], 0);
    }

    let intersect = region_record(1, &[[24, 12, 72, 36]]);
    let intersected = decode_rgba(&red_filled_canvas(&[intersect]));
    assert_eq!(intersected.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(intersected.get_pixel(4, 4).0[3], 0);
    assert_eq!(intersected.get_pixel(90, 24).0[3], 0);

    let exclude = region_record(4, &[[24, 12, 72, 36]]);
    let excluded = decode_rgba(&red_filled_canvas(&[exclude]));
    assert_eq!(excluded.get_pixel(48, 24).0[3], 0);
    assert_eq!(excluded.get_pixel(4, 4).0, [255, 0, 0, 255]);
    assert_eq!(excluded.get_pixel(90, 24).0, [255, 0, 0, 255]);

    let mut excluded_then_union = vec![emf_record(29, &[24, 12, 72, 36])];
    excluded_then_union.push(region_record(2, &[[24, 12, 72, 36]]));
    let union = decode_rgba(&red_filled_canvas(&excluded_then_union));
    assert_eq!(union.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(union.get_pixel(4, 4).0, [255, 0, 0, 255]);

    let mut excluded_then_xor = vec![emf_record(29, &[24, 12, 72, 36])];
    excluded_then_xor.push(region_record(3, &[[24, 12, 72, 36]]));
    let xor = decode_rgba(&red_filled_canvas(&excluded_then_xor));
    assert_eq!(xor.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(xor.get_pixel(4, 4).0, [255, 0, 0, 255]);

    let mut excluded_then_reset = vec![emf_record(29, &[24, 12, 72, 36])];
    excluded_then_reset.push(region_record(5, &[[0, 0, 96, 48]]));
    let reset = decode_rgba(&red_filled_canvas(&excluded_then_reset));
    assert_eq!(reset.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(reset.get_pixel(4, 4).0, [255, 0, 0, 255]);

    let excluded_then_empty_reset = vec![emf_record(29, &[24, 12, 72, 36]), region_record(5, &[])];
    let empty_reset = decode_rgba(&red_filled_canvas(&excluded_then_empty_reset));
    assert_eq!(empty_reset.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(empty_reset.get_pixel(4, 4).0, [255, 0, 0, 255]);
}

#[test]
fn wmf_polypolygon_records_require_exact_group_and_point_layouts() {
    let groups = vec![
        vec![[8, 8], [40, 8], [40, 40], [8, 40]],
        vec![[56, 8], [88, 8], [88, 40], [56, 40]],
    ];
    let record = wmf_polypolygon_record(&groups);
    assert_wmf_work(std::slice::from_ref(&record), 8);
    assert_wmf_work(
        &[wmf_polypolygon_record(&[vec![[8, 8], [72, 8], [40, 40]]])],
        3,
    );
    // Win32 PolyPolygon requires at least two vertices per polygon.
    assert_wmf_work(&[wmf_polypolygon_record(&[vec![[8, 8], [88, 40]]])], 2);

    let mut truncated = record.clone();
    truncated.truncate(record.len() - 2);
    let truncated_words = (truncated.len() / 2) as u32;
    put32(&mut truncated, 0, truncated_words);
    let mut trailing = record.clone();
    trailing.extend_from_slice(&[0; 2]);
    let trailing_words = (trailing.len() / 2) as u32;
    put32(&mut trailing, 0, trailing_words);
    for malformed in [
        wmf_record(0x0538, &[0]),
        wmf_record(0x0538, &[1, 1, 4, 4]),
        wmf_record(0x0538, &[1, 0]),
        truncated,
        trailing,
    ] {
        assert_wmf_rejected(&[malformed]);
    }
    let mut mismatched = vec![2u16, 4, 3];
    mismatched.extend_from_slice(&[0; 16]);
    assert_wmf_rejected(&[wmf_record(0x0538, &mismatched)]);

    let mut maximum = vec![16384u16];
    maximum.resize(1 + 16384, 2);
    maximum.resize(1 + 16384 + 32768 * 2, 0);
    let maximum = wmf_record(0x0538, &maximum);
    assert_wmf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
    let mut too_many_groups = vec![16385u16];
    too_many_groups.resize(1 + 16385, 2);
    too_many_groups.resize(1 + 16385 + 32770 * 2, 0);
    assert_wmf_rejected_at(&[wmf_record(0x0538, &too_many_groups)], 1, 1);
    let prior = wmf_record(0x0324, &[3, 0, 0, 0, 0, 0, 0]);
    assert_wmf_rejected_at(&[prior, maximum], 1, 1);

    let framed = recorded_frame_wmf(std::slice::from_ref(&record), [0, 0, 96, 48]);
    assert_eq!(
        inspect(&framed).unwrap().kind,
        Kind::WmfRecordFrame {
            bounds: [0, 0, 96, 48]
        }
    );
    assert!(inspect(&recorded_frame_wmf(
        &[record.clone(), wmf_record(0x020b, &[1, 1]), record,],
        [0, 0, 96, 48],
    ))
    .is_err());
}

#[test]
fn wmf_text_spacing_state_records_require_exact_layouts() {
    for value in [0, 1, 4096, u16::MAX] {
        let character = wmf_record(0x0108, &[value]);
        assert_wmf_work(&[character], 1);
        let justification = wmf_record(0x020a, &[value, value]);
        assert_wmf_work(&[justification], 1);
    }
    for record in [
        wmf_record(0x0108, &[]),
        wmf_record(0x0108, &[0, 0]),
        wmf_record(0x020a, &[0]),
        wmf_record(0x020a, &[0, 0, 0]),
    ] {
        assert_wmf_rejected(&[record]);
    }
}

#[test]
fn placeable_wmf_scale_extents_require_nonzero_operands_and_exact_layouts() {
    for kind in [0x0410u16, 0x0412u16] {
        for operands in [[1, 2, 1, 2], [-1, 2, -2, 1], [-32768, 32767, -1, 1]] {
            let record = wmf_scale_extent_record(kind, operands);
            assert_wmf_work(std::slice::from_ref(&record), 1);
        }
        for operands in [[0, 1, 1, 1], [1, 0, 1, 1], [1, 1, 0, 1], [1, 1, 1, 0]] {
            assert_wmf_rejected(&[wmf_scale_extent_record(kind, operands)]);
        }
        for words in [&[1u16, 2, 1][..], &[1, 2, 1, 2, 0][..]] {
            assert_wmf_rejected(&[wmf_record(kind, words)]);
        }
    }
    for kind in [0x0410u16, 0x0412u16] {
        let record = wmf_scale_extent_record(kind, [1, 2, 1, 2]);
        assert!(inspect(&recorded_frame_wmf(&[record], [0, 0, 96, 48])).is_err());
    }
}

#[test]
fn placeable_wmf_offset_origins_require_exact_layouts() {
    for kind in [0x020fu16, 0x0211u16] {
        for offsets in [[0, 0], [8, 12], [-32768, 32767]] {
            let record = wmf_offset_origin_record(kind, offsets);
            assert_wmf_work(std::slice::from_ref(&record), 1);
        }
        for words in [&[][..], &[0u16][..], &[0, 0, 0][..]] {
            assert_wmf_rejected(&[wmf_record(kind, words)]);
        }
        let record = wmf_offset_origin_record(kind, [8, 12]);
        assert!(inspect(&recorded_frame_wmf(&[record], [0, 0, 96, 48])).is_err());
    }
}

#[test]
fn wmf_state_pixel_clip_and_arc_records_require_exact_layouts_and_values() {
    for mode in [1, 2, 3, 4] {
        assert_wmf_work(&[wmf_record(0x0107, &[mode])], 1);
    }
    for mode in [0, 5, 0xffff] {
        assert_wmf_rejected(&[wmf_record(0x0107, &[mode])]);
    }
    assert_wmf_rejected(&[wmf_record(0x0107, &[1, 0])]);

    for align in [0, 1, 2, 6, 8, 0x18, 0x11f] {
        assert_wmf_work(&[wmf_record(0x012e, &[align])], 1);
    }
    for align in [4, 0x10, 0x20, 0x200, 0xffff] {
        assert_wmf_rejected(&[wmf_record(0x012e, &[align])]);
    }
    assert_wmf_rejected(&[wmf_record(0x012e, &[])]);
    assert_wmf_rejected(&[wmf_record(0x012e, &[0, 0])]);

    assert_wmf_work(&[wmf_record(0x0209, &[0x00ff, 0])], 1);
    for record in [
        wmf_record(0x0209, &[0x00ff, 0x0100]),
        wmf_record(0x0209, &[0x00ff]),
        wmf_record(0x0209, &[0x00ff, 0, 0]),
    ] {
        assert_wmf_rejected(&[record]);
    }

    for value in [0, 1] {
        assert_wmf_work(&[wmf_record(0x0231, &[value, 0])], 1);
    }
    for record in [
        wmf_record(0x0231, &[2, 0]),
        wmf_record(0x0231, &[0, 1]),
        wmf_record(0x0231, &[1]),
        wmf_record(0x0231, &[1, 0, 0]),
    ] {
        assert_wmf_rejected(&[record]);
    }

    for kind in [0x0415, 0x0416] {
        assert_wmf_work(&[wmf_record(kind, &[40, 80, 8, 16])], 128);
        for words in [&[40u16, 80, 8][..], &[40, 80, 8, 16, 0][..]] {
            assert_wmf_rejected(&[wmf_record(kind, words)]);
        }
    }
    assert_wmf_work(&[wmf_record(0x041f, &[0x00ff, 0, 24, 48])], 1);
    for words in [
        &[0x00ffu16, 0, 24][..],
        &[0x00ff, 0x0100, 24, 48][..],
        &[0x00ff, 0, 24, 48, 0][..],
    ] {
        assert_wmf_rejected(&[wmf_record(0x041f, words)]);
    }
    for kind in [0x0817, 0x081a, 0x0830] {
        let words = [40, 48, 8, 48, 40, 88, 8, 8];
        assert_wmf_work(&[wmf_record(kind, &words)], 128);
        assert_wmf_rejected(&[wmf_record(kind, &words[..7])]);
        let mut longer = words.to_vec();
        longer.push(0);
        assert_wmf_rejected(&[wmf_record(kind, &longer)]);
    }

    let pixel = recorded_frame_wmf(&[wmf_record(0x041f, &[0x00ff, 0, 24, 48])], [0, 0, 96, 48]);
    assert!(inspect(&pixel).is_ok());
    let arc = recorded_frame_wmf(
        &[wmf_record(0x0817, &[40, 48, 8, 48, 40, 88, 8, 8])],
        [0, 0, 96, 48],
    );
    assert!(inspect(&arc).is_ok());
    let shifted = wmf(
        &[
            wmf_record(0x0103, &[8]),
            wmf_record(0x020b, &[0, 0]),
            wmf_record(0x020c, &[48, 96]),
            wmf_record(0x041b, &[40, 88, 8, 8]),
            wmf_record(0x020b, &[1, 1]),
            wmf_record(0x020c, &[47, 95]),
            wmf_record(0x0817, &[40, 48, 8, 48, 40, 88, 8, 8]),
        ],
        96,
        48,
    );
    assert!(inspect(&shifted[22..]).is_err());
}

#[test]
fn wmf_offset_clip_requires_exact_layout_and_work() {
    let record = wmf_record(0x0220, &[8, 16]);
    assert_wmf_work(std::slice::from_ref(&record), 128);
    assert!(inspect(&recorded_frame_wmf(
        std::slice::from_ref(&record),
        [0, 0, 96, 48]
    ))
    .is_ok());
    for offsets in [&[8u16][..], &[8u16, 16, 0][..]] {
        assert_wmf_rejected(&[wmf_record(0x0220, offsets)]);
    }
    for offsets in [[0x8000u16, 0x7fff], [0x7fff, 0x8000]] {
        assert_wmf_work(&[wmf_record(0x0220, &offsets)], 128);
    }
    let edits = vec![record; 256];
    assert_wmf_work_at(&edits, 1, 1, 32768);
    let mut too_many = edits;
    too_many.push(wmf_record(0x0220, &[0, 0]));
    assert_wmf_rejected_at(&too_many, 1, 1);
}

#[test]
fn wmf_scanline_regions_require_bounded_scans_object_lifetimes_and_work() {
    let block = wmf_region_record([8, 8, 40, 32], &[(8, 32, vec![8, 40])]);
    let red_brush = wmf_record(0x02fc, &[0, 0xff, 0, 0]);
    let select_brush = wmf_record(0x012d, &[0]);
    let prefix = || vec![red_brush.clone(), select_brush.clone(), block.clone()];
    let sequence = |extra: &[Vec<u8>]| {
        let mut records = prefix();
        records.extend_from_slice(extra);
        records
    };
    let mut base = prefix();
    assert_wmf_work(&base, 132);

    let two_bands = wmf_region_record(
        [0, 0, 96, 48],
        &[(0, 24, vec![8, 40]), (24, 48, vec![56, 88])],
    );
    assert_wmf_work(std::slice::from_ref(&two_bands), 136);
    let extreme = wmf_region_record(
        [i16::MIN, i16::MIN, i16::MAX, i16::MAX],
        &[(i16::MIN, i16::MAX, vec![i16::MIN, i16::MAX])],
    );
    assert_wmf_work(std::slice::from_ref(&extreme), 132);

    let operations = [
        wmf_record(0x0228, &[1, 0]),
        wmf_record(0x0429, &[1, 0, 4, 4]),
        wmf_record(0x012a, &[1]),
        wmf_record(0x012b, &[1]),
        wmf_record(0x012c, &[1]),
    ];
    for operation in operations {
        let mut records = prefix();
        records.push(operation);
        assert_wmf_work(&records, 260);
    }
    let clear_clip = wmf(&[wmf_record(0x012c, &[0])], 96, 48);
    assert_eq!(inspect(&clear_clip).unwrap().primitive_work, 128);
    base.push(wmf_record(0x012d, &[1]));
    assert_wmf_work(&base, 132);

    let mut copied_clip = sequence(&[wmf_record(0x012c, &[1]), wmf_record(0x01f0, &[1])]);
    assert_wmf_work(&copied_clip, 260);
    copied_clip.push(wmf_record(0x012a, &[1]));
    assert_wmf_rejected(&copied_clip);

    let mut invalid = Vec::new();
    extend16(
        &mut invalid,
        &block,
        &[
            (8, 5u16),
            (14, 34),
            (16, 0),
            (18, 4),
            (24, 8),
            (30, 7),
            (32, 8),
            (34, 40),
            (38, 0),
        ],
    );
    invalid.push(wmf_region_record([8, 8, 40, 32], &[(8, 32, vec![4, 40])]));
    invalid.push(wmf_region_record([8, 8, 40, 32], &[(8, 33, vec![8, 40])]));
    invalid.push(wmf_region_record(
        [0, 0, 80, 40],
        &[(8, 32, vec![8, 40, 32, 60])],
    ));
    invalid.push(wmf_region_record([8, 8, 40, 32], &[]));
    let mut trailing = block.clone();
    trailing.extend_from_slice(&[0, 0]);
    let words = trailing.len() as u32 / 2;
    put32(&mut trailing, 0, words);
    invalid.push(trailing);
    let mut truncated = block.clone();
    truncated.truncate(block.len() - 2);
    let words = truncated.len() as u32 / 2;
    put32(&mut truncated, 0, words);
    invalid.push(truncated);
    let mut max_mismatch = wmf_region_record(
        [0, 0, 96, 48],
        &[(0, 24, vec![8, 40]), (24, 48, vec![56, 88])],
    );
    put16(&mut max_mismatch, 18, 4);
    invalid.push(max_mismatch);
    assert_wmf_invalid(&invalid, 96, 48);

    let mut invalid_sequences = vec![
        sequence(&[wmf_record(0x0228, &[2, 0])]),
        sequence(&[wmf_record(0x0228, &[1, 2])]),
        sequence(&[wmf_record(0x0228, &[1, 1])]),
        sequence(&[wmf_record(0x0228, &[0, 0])]),
        sequence(&[wmf_record(0x01f0, &[1]), wmf_record(0x012a, &[1])]),
        sequence(&[wmf_record(0x012c, &[2])]),
    ];
    for dimensions in [
        [1, 0, 0, 4],
        [1, 0, 4, 0],
        [1, 0, 0xffff, 4],
        [1, 0, 4, 4097],
    ] {
        invalid_sequences.push(sequence(&[wmf_record(0x0429, &dimensions)]));
    }
    for record in [
        wmf_record(0x0228, &[1]),
        wmf_record(0x0228, &[1, 0, 0]),
        wmf_record(0x0429, &[1, 0, 4]),
        wmf_record(0x0429, &[1, 0, 4, 4, 0]),
        wmf_record(0x012a, &[]),
        wmf_record(0x012a, &[1, 0]),
        wmf_record(0x012b, &[]),
        wmf_record(0x012b, &[1, 0]),
        wmf_record(0x012c, &[]),
        wmf_record(0x012c, &[1, 0]),
    ] {
        invalid_sequences.push(sequence(&[record]));
    }
    assert_wmf_sequences_invalid(&invalid_sequences, 96, 48);

    let mut framed = sequence(&[wmf_record(0x0228, &[1, 0])]);
    assert!(inspect(&recorded_frame_wmf(&framed, [0, 0, 96, 48])).is_ok());
    framed.extend([wmf_record(0x020b, &[1, 1]), wmf_record(0x0228, &[1, 0])]);
    assert!(inspect(&recorded_frame_wmf(&framed, [0, 0, 96, 48])).is_err());

    let dense_scanlines: Vec<i16> = (0..2048).collect();
    let dense = wmf_region_record([0, 0, 2048, 1], &[(0, 1, dense_scanlines)]);
    assert_wmf_work_at(std::slice::from_ref(&dense), 1, 1, 4224);
    let too_dense_scanlines: Vec<i16> = (0..2050).collect();
    let too_dense = wmf_region_record([0, 0, 2050, 1], &[(0, 1, too_dense_scanlines)]);
    assert_wmf_rejected_at(&[too_dense], 1, 1);

    let fill = wmf_record(0x0228, &[1, 0]);
    let mut work = prefix();
    work.extend(vec![fill.clone(); 254]);
    assert_wmf_work_at(&work, 1, 1, 32644);
    work.push(fill);
    assert_wmf_rejected_at(&work, 1, 1);
}

#[cfg(windows)]
#[test]
fn real_wmf_offset_clip_moves_private_memory_clip() {
    let pixels = decode_rgba(&wmf_with_red_brush(vec![
        wmf_record(0x0416, &[32, 40, 8, 8]),
        wmf_record(0x0220, &[8, 8]),
        wmf_record(0x041b, &[48, 96, 0, 0]),
    ]));
    assert_eq!(pixels.dimensions(), (96, 48));
    assert_pixel_color(&pixels, &[(16, 16), (32, 24), (47, 39)], [255, 0, 0, 255]);
    assert_clear_alpha(&pixels, &[(8, 8), (12, 12), (48, 24), (32, 40)]);
}

#[cfg(windows)]
#[test]
fn real_wmf_scanline_regions_render_operations_in_private_memory() {
    let two_bands = wmf_region_record(
        [0, 0, 96, 48],
        &[(0, 24, vec![8, 40]), (24, 48, vec![56, 88])],
    );
    let fill = decode_rgba(&wmf_with_red_brush(vec![
        two_bands,
        wmf_record(0x0228, &[1, 0]),
    ]));
    assert_eq!(fill.dimensions(), (96, 48));
    assert_pixel_color(&fill, &[(24, 12), (72, 36)], [255, 0, 0, 255]);
    assert_clear_alpha(&fill, &[(4, 24), (72, 12), (24, 36)]);

    let block = wmf_region_record([24, 12, 72, 36], &[(12, 36, vec![24, 72])]);
    let frame = decode_rgba(&wmf_with_red_brush(vec![
        block.clone(),
        wmf_record(0x0429, &[1, 0, 4, 4]),
    ]));
    assert_eq!(frame.dimensions(), (96, 48));
    assert_pixel_color(&frame, &[(26, 24), (48, 14)], [255, 0, 0, 255]);
    assert_clear_alpha(&frame, &[(4, 4), (48, 24)]);

    let inverted = decode_rgba(&wmf_with_red_brush(vec![
        wmf_record(0x041b, &[48, 96, 0, 0]),
        block.clone(),
        wmf_record(0x012a, &[1]),
    ]));
    assert_eq!(inverted.dimensions(), (96, 48));
    for point in [(26, 24), (48, 24), (71, 35)] {
        let color = inverted.get_pixel(point.0, point.1).0;
        assert!(
            color[0] < 16 && color[1] > 239 && color[2] > 239,
            "expected inverted cyan at {point:?}, got {color:?}"
        );
    }
    assert_pixel_color(
        &inverted,
        &[(4, 4), (23, 12), (48, 11), (48, 36), (72, 24)],
        [255, 0, 0, 255],
    );

    let painted = decode_rgba(&wmf_with_red_brush(vec![
        block.clone(),
        wmf_record(0x012b, &[1]),
    ]));
    assert_eq!(painted.dimensions(), (96, 48));
    assert_eq!(painted.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(painted.get_pixel(4, 4).0[3], 0);

    let clipped = decode_rgba(&wmf_with_red_brush(vec![
        block.clone(),
        wmf_record(0x012c, &[1]),
        wmf_record(0x01f0, &[1]),
        wmf_record(0x041b, &[48, 96, 0, 0]),
    ]));
    assert_eq!(clipped.dimensions(), (96, 48));
    assert_eq!(clipped.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(clipped.get_pixel(4, 4).0[3], 0);
    assert_eq!(clipped.get_pixel(24, 12).0, [255, 0, 0, 255]);
    assert_eq!(clipped.get_pixel(23, 12).0[3], 0);

    let recorded_clip = decode_rgba(&wmf_with_red_brush(vec![
        block,
        wmf_record(0x012d, &[1]),
        wmf_record(0x01f0, &[1]),
        wmf_record(0x041b, &[48, 96, 0, 0]),
    ]));
    assert_eq!(recorded_clip.dimensions(), (96, 48));
    assert_eq!(recorded_clip.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(recorded_clip.get_pixel(4, 4).0[3], 0);
}

#[cfg(windows)]
#[test]
fn real_wmf_state_records_preserve_vector_output_in_private_memory() {
    let rectangle = wmf_record(0x041b, &[40, 88, 8, 8]);
    let baseline = decode_rgba(&wmf_with_red_brush(vec![rectangle]));
    let with_state = decode_rgba(&wmf_with_red_brush(vec![
        wmf_record(0x0107, &[4]),
        wmf_record(0x0108, &[3]),
        wmf_record(0x012e, &[0x11f]),
        wmf_record(0x0209, &[0x00ff, 0]),
        wmf_record(0x020a, &[2, 6]),
        wmf_record(0x0231, &[1, 0]),
        wmf_record(0x041b, &[40, 88, 8, 8]),
    ]));
    assert_eq!(baseline.dimensions(), (96, 48));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(baseline.as_raw(), with_state.as_raw());
}

#[cfg(windows)]
#[test]
fn real_wmf_set_pixel_renders_one_exact_pixel_in_private_memory() {
    let pixel = wmf_record(0x041f, &[0x00ff, 0, 24, 48]);
    let pixels = decode_rgba(&wmf_with_red_brush(vec![pixel]));
    assert_eq!(pixels.dimensions(), (96, 48));
    assert_eq!(pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(pixels.get_pixel(49, 24).0[3], 0);
    assert_eq!(pixels.get_pixel(48, 25).0[3], 0);
}

#[cfg(windows)]
#[test]
fn real_wmf_arcs_chords_pies_and_clips_render_in_private_memory() {
    for kind in [0x0817u16, 0x081au16, 0x0830u16] {
        let mut records = vec![
            wmf_record(0x02fa, &[0, 3, 0, 0x00ff, 0]),
            wmf_record(0x012d, &[1]),
        ];
        records.push(wmf_record(kind, &[40, 48, 8, 48, 40, 88, 8, 8]));
        let pixels = decode_rgba(&wmf_with_red_brush(records));
        assert_eq!(pixels.dimensions(), (96, 48));
        assert!(
            pixels.pixels().any(|pixel| {
                pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
            }),
            "WMF record {kind:#06x} must draw red pixels"
        );
        if matches!(kind, 0x081a | 0x0830) {
            assert_eq!(pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);
        }
    }
    let intersected = decode_rgba(&wmf_with_red_brush(vec![
        wmf_record(0x0416, &[40, 80, 8, 16]),
        wmf_record(0x041b, &[48, 96, 0, 0]),
    ]));
    assert_eq!(intersected.dimensions(), (96, 48));
    assert_eq!(intersected.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(intersected.get_pixel(12, 24).0[3], 0);
    assert_eq!(intersected.get_pixel(83, 24).0[3], 0);

    let excluded = decode_rgba(&wmf_with_red_brush(vec![
        wmf_record(0x0415, &[32, 64, 16, 32]),
        wmf_record(0x041b, &[48, 96, 0, 0]),
    ]));
    assert_eq!(excluded.dimensions(), (96, 48));
    assert_eq!(excluded.get_pixel(48, 24).0[3], 0);
    assert_eq!(excluded.get_pixel(8, 24).0, [255, 0, 0, 255]);
    assert_eq!(excluded.get_pixel(88, 24).0, [255, 0, 0, 255]);
}

#[cfg(windows)]
#[test]
fn real_wmf_polypolygons_fill_each_group_in_private_memory() {
    let record = wmf_polypolygon_record(&[
        vec![[8, 8], [40, 8], [40, 40], [8, 40]],
        vec![[56, 8], [88, 8], [88, 40], [56, 40]],
    ]);
    let pixels = decode_rgba(&wmf_with_red_brush(vec![record]));
    assert_eq!(pixels.dimensions(), (96, 48));
    assert_eq!(pixels.get_pixel(24, 24).0, [255, 0, 0, 255]);
    assert_eq!(pixels.get_pixel(72, 24).0, [255, 0, 0, 255]);
    for (x, y) in [(48, 24), (4, 24), (92, 24), (24, 4), (72, 44)] {
        assert_eq!(pixels.get_pixel(x, y).0[3], 0);
    }
}

#[cfg(windows)]
#[test]
fn real_placeable_wmf_scale_extents_change_private_memory_output() {
    let rectangle = wmf_record(0x041b, &[40, 88, 8, 8]);
    let baseline = decode_rgba(&wmf_with_red_brush(vec![rectangle.clone()]));
    assert_eq!(baseline.dimensions(), (96, 48));
    assert!(baseline.pixels().any(|pixel| {
        pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
    }));
    for kind in [0x0410u16, 0x0412u16] {
        let scaled = decode_rgba(&wmf_with_red_brush(vec![
            wmf_scale_extent_record(kind, [1, 2, 1, 2]),
            rectangle.clone(),
        ]));
        assert_eq!(scaled.dimensions(), (96, 48));
        assert!(scaled.pixels().any(|pixel| {
            pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
        }));
        assert_ne!(baseline.as_raw(), scaled.as_raw());
    }
}

#[cfg(windows)]
#[test]
fn real_placeable_wmf_offset_origins_change_private_memory_output() {
    let rectangle = wmf_record(0x041b, &[40, 88, 8, 8]);
    let baseline = decode_rgba(&wmf_with_red_brush(vec![rectangle.clone()]));
    assert_eq!(baseline.dimensions(), (96, 48));
    assert!(baseline.pixels().any(|pixel| {
        pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
    }));
    for kind in [0x020fu16, 0x0211u16] {
        let shifted = decode_rgba(&wmf_with_red_brush(vec![
            wmf_offset_origin_record(kind, [8, 12]),
            rectangle.clone(),
        ]));
        assert_eq!(shifted.dimensions(), (96, 48));
        assert!(shifted.pixels().any(|pixel| {
            pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
        }));
        assert_ne!(baseline.as_raw(), shifted.as_raw());
    }
}

#[test]
fn emf_color_adjustment_requires_exact_documented_ranges() {
    let neutral = [24, 0, 0, 10000, 10000, 10000, 0, 10000, 0, 0, 0, 0];
    let extreme = [
        24, 3, 8, 2500, 65000, 2500, 4000, 6000, -100, 100, -100, 100,
    ];
    for fields in [neutral, extreme] {
        let record = color_adjustment_record(fields);
        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 1);
        assert_emf_rejected_at(&[path_record(59), record, path_record(60)], 96, 48);
    }
    let valid = color_adjustment_record(neutral);
    let mutations = [
        (0, 23),
        (1, 4),
        (1, 0x8000),
        (2, 9),
        (3, 2499),
        (4, 65001),
        (5, 0),
        (6, 4001),
        (7, 5999),
        (7, 10001),
        (8, 0xff9b),
        (9, 101),
        (10, 0xff9b),
        (11, 101),
    ];
    for (field, value) in mutations {
        let mut record = valid.clone();
        put16(&mut record, 8 + field * 2, value);
        assert_emf_rejected_at(&[record], 96, 48);
    }
    for record in [valid[..28].to_vec(), [valid.as_slice(), &[0; 4]].concat()] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
}

#[test]
fn emf_color_adjustment_couples_with_bitmap_stretch_states() {
    let neutral_fields = [24, 0, 0, 10000, 10000, 10000, 0, 10000, 0, 0, 0, 0];
    let neutral = color_adjustment_record(neutral_fields);
    let non_neutral =
        color_adjustment_record([24, 1, 0, 10000, 10000, 10000, 0, 10000, 0, 0, 0, 0]);
    let dib = wmf_dib_24(3, 2, 0);
    let transfers = [
        emf_bitblt_record(&dib),
        emf_stretchblt_record(&dib),
        emf_stretchdibits_record(&dib),
        emf_setdibits_record(&dib),
    ];
    let stretch_mode = |mode: u32| emf_record(21, &[mode as i32]);

    for selected in [None, Some(1), Some(2), Some(3), Some(4)] {
        for transfer in &transfers {
            let mut records = vec![neutral.clone()];
            if let Some(selected) = selected {
                records.push(stretch_mode(selected));
            }
            records.push(transfer.clone());
            assert_emf_ok_at(&records, 96, 48);
        }
    }

    for (field, value) in [
        (1, 1),
        (2, 1),
        (3, 10001),
        (4, 9999),
        (5, 10001),
        (6, 1),
        (7, 9999),
        (8, 1),
        (9, -1),
        (10, 1),
        (11, -1),
    ] {
        let mut fields = neutral_fields;
        fields[field] = value;
        assert_emf_rejected_at(
            &[color_adjustment_record(fields), emf_stretchblt_record(&dib)],
            96,
            48,
        );
    }

    for selected in [None, Some(1), Some(2), Some(3), Some(4)] {
        let mut records = vec![non_neutral.clone()];
        if let Some(selected) = selected {
            records.push(stretch_mode(selected));
        }
        records.push(emf_bitblt_record(&dib));
        assert_emf_rejected_at(&records, 96, 48);
    }

    for transfer in [emf_stretchblt_record(&dib), emf_stretchdibits_record(&dib)] {
        for selected in [None, Some(1), Some(2), Some(3)] {
            let mut records = vec![non_neutral.clone()];
            if let Some(selected) = selected {
                records.push(stretch_mode(selected));
            }
            records.push(transfer.clone());
            assert_emf_rejected_at(&records, 96, 48);
        }
        assert_emf_ok_at(
            &[non_neutral.clone(), stretch_mode(4), transfer.clone()],
            96,
            48,
        );
    }

    for selected in [None, Some(1), Some(2), Some(3), Some(4)] {
        let mut records = vec![non_neutral.clone()];
        if let Some(selected) = selected {
            records.push(stretch_mode(selected));
        }
        records.push(emf_setdibits_record(&dib));
        assert_emf_ok_at(&records, 96, 48);
    }

    assert_emf_ok_at(
        &[non_neutral.clone(), neutral, emf_stretchblt_record(&dib)],
        96,
        48,
    );

    let save = emf_record(33, &[]);
    let restore = emf_record(34, &[-1]);
    assert_emf_ok_at(
        &[
            non_neutral.clone(),
            stretch_mode(4),
            save.clone(),
            stretch_mode(1),
            restore.clone(),
            emf_stretchblt_record(&dib),
        ],
        96,
        48,
    );
    assert_emf_rejected_at(
        &[
            non_neutral.clone(),
            save.clone(),
            stretch_mode(4),
            restore.clone(),
            emf_stretchblt_record(&dib),
        ],
        96,
        48,
    );
    assert_emf_ok_at(
        &[save, non_neutral, restore, emf_stretchblt_record(&dib)],
        96,
        48,
    );
}

#[cfg(windows)]
#[test]
fn real_emf_color_adjustment_preserves_vector_output_in_private_memory() {
    let baseline = decode_rgba(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]));
    let adjustment = color_adjustment_record([
        24, 3, 8, 2500, 65000, 2500, 4000, 6000, -100, 100, -100, 100,
    ]);
    let adjusted = decode_rgba(&red_rectangle_after_records(
        vec![adjustment],
        [8, 8, 88, 40],
    ));
    assert_eq!(baseline.dimensions(), (98, 50));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(baseline.as_raw(), adjusted.as_raw());
}

#[test]
fn emf_icm_mode_admits_enumeration_values() {
    for mode in 1..=4 {
        let record = emf_record(98, &[mode]);
        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 1);
        assert_emf_rejected_at(&[path_record(59), record, path_record(60)], 96, 48);
    }
    let valid = emf_record(98, &[1]);
    for record in [
        emf_record(98, &[0]),
        emf_record(98, &[5]),
        emf_record(98, &[u32::MAX as i32]),
        valid[..8].to_vec(),
        [valid.as_slice(), &[0; 4]].concat(),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_icm_modes_preserve_admitted_output() {
    let baseline = decode_rgba(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]));
    let dib_record = emf_alpha_blend_record(&alpha_blend_dib(3, 2, 0));
    let dib_baseline = decode_emf_rgba(std::slice::from_ref(&dib_record), 97, 49);
    let text_baseline = decode_rgba(&emf_with_text_font(
        emf_font_record("Arial"),
        1,
        0,
        emf_small_text_out_record(0x0100, "ICM"),
    ));
    assert_eq!(baseline.dimensions(), (98, 50));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    for mode in 1..=4 {
        let with_mode = decode_rgba(&red_rectangle_after_records(
            vec![emf_record(98, &[mode])],
            [8, 8, 88, 40],
        ));
        assert_eq!(
            baseline.as_raw(),
            with_mode.as_raw(),
            "ICM mode {mode} changed admitted vector output"
        );
        let dib_with_mode = decode_emf_rgba(&[emf_record(98, &[mode]), dib_record.clone()], 97, 49);
        assert_eq!(
            dib_baseline.as_raw(),
            dib_with_mode.as_raw(),
            "ICM mode {mode} changed admitted bitmap output"
        );
        let text_with_mode = decode_emf_rgba(
            &[
                emf_font_record("Arial"),
                emf_record(37, &[1]),
                emf_record(24, &[0x0000_00ff]),
                emf_record(18, &[1]),
                emf_record(98, &[mode]),
                emf_small_text_out_record(0x0100, "ICM"),
            ],
            96,
            48,
        );
        assert_eq!(
            text_baseline.as_raw(),
            text_with_mode.as_raw(),
            "ICM mode {mode} changed admitted text output"
        );
    }
}

#[test]
fn emf_gradient_fill_requires_exact_modes_vertices_indices_and_work_bounds() {
    let red = (8, 8, u16::MAX, 0, 0);
    let green = (88, 8, 0, u16::MAX, 0);
    let blue = (48, 40, 0, 0, u16::MAX);
    for mode in [0, 1] {
        let record = gradient_fill_record(mode, [8, 8, 88, 40], &[red, blue], &[vec![0, 1]]);
        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 18);
        let mut padded = record.clone();
        let padding = padded.len() - 4;
        put32(&mut padded, padding, u32::MAX);
        assert_emf_ok_at(&[padded], 96, 48);
    }
    let triangle = gradient_fill_record(2, [8, 8, 88, 40], &[red, green, blue], &[vec![0, 1, 2]]);
    assert_emf_work_at(std::slice::from_ref(&triangle), 96, 48, 19);
    assert_emf_rejected_at(
        &[path_record(59), triangle.clone(), path_record(60)],
        96,
        48,
    );

    let mut invalid = vec![
        gradient_fill_record(3, [8, 8, 88, 40], &[red, blue], &[vec![0, 1]]),
        gradient_fill_record(0, [8, 8, 88, 40], &[red, blue], &[]),
        gradient_fill_record(0, [8, 8, 88, 40], &[red], &[vec![0, 0]]),
        gradient_fill_record(2, [8, 8, 88, 40], &[red, blue], &[vec![0, 1, 0]]),
        gradient_fill_record(0, [8, 8, 88, 40], &[red, blue], &[vec![0, 2]]),
        gradient_fill_record(2, [8, 8, 88, 40], &[red, green, blue], &[vec![0, 1, 3]]),
    ];
    let mut outside = gradient_fill_record(0, [8, 8, 88, 40], &[red, blue], &[vec![0, 1]]);
    put32(&mut outside, 36, 1_000_001);
    invalid.push(outside);
    let mut outside_bounds = gradient_fill_record(0, [8, 8, 88, 40], &[red, blue], &[vec![0, 1]]);
    put32(&mut outside_bounds, 8, 1_000_001);
    invalid.push(outside_bounds);
    let valid = gradient_fill_record(0, [8, 8, 88, 40], &[red, blue], &[vec![0, 1]]);
    let mut truncated = valid.clone();
    truncated.truncate(valid.len() - 4);
    let length = truncated.len() as u32;
    put32(&mut truncated, 4, length);
    invalid.push(truncated);
    let mut trailing = valid.clone();
    trailing.extend_from_slice(&[0; 4]);
    let length = trailing.len() as u32;
    put32(&mut trailing, 4, length);
    invalid.push(trailing);
    invalid.push(mutated32(&valid, 24, 3));
    assert_emf_invalid(&invalid, 96, 48);

    let meshes = vec![vec![0, 1]; 2047];
    let maximum = gradient_fill_record(0, [8, 8, 88, 40], &[red, blue], &meshes);
    assert_emf_work_at(std::slice::from_ref(&maximum), 1, 1, 32754);
    let mut too_much = meshes;
    too_much.push(vec![0, 1]);
    let over = gradient_fill_record(0, [8, 8, 88, 40], &[red, blue], &too_much);
    assert_emf_rejected_at(&[over], 1, 1);
}

#[cfg(windows)]
#[test]
fn real_emf_gradient_fill_renders_rectangles_and_triangles_in_private_memory() {
    let red = (8, 8, u16::MAX, 0, 0);
    let green = (88, 8, 0, u16::MAX, 0);
    let blue = (48, 40, 0, 0, u16::MAX);
    let rectangle_blue = (88, 40, 0, 0, u16::MAX);
    for mode in [0, 1] {
        let record =
            gradient_fill_record(mode, [8, 8, 88, 40], &[red, rectangle_blue], &[vec![0, 1]]);
        let pixels = decode_emf_rgba(&[record], 97, 49);
        assert_eq!(pixels.dimensions(), (98, 50));
        let (first, second) = if mode == 0 {
            ((16, 24), (80, 24))
        } else {
            ((48, 14), (48, 34))
        };
        let first_color = pixels.get_pixel(first.0, first.1).0;
        let second_color = pixels.get_pixel(second.0, second.1).0;
        assert!(
            first_color[0] > 180 && first_color[2] < 80 && first_color[3] > 200,
            "mode {mode}, first point {first:?}: RGBA {first_color:?}"
        );
        assert!(
            second_color[2] > 180 && second_color[0] < 80 && second_color[3] > 200,
            "mode {mode}, second point {second:?}: RGBA {second_color:?}"
        );
    }
    let triangle = gradient_fill_record(2, [8, 8, 88, 40], &[red, green, blue], &[vec![0, 1, 2]]);
    let pixels = decode_emf_rgba(&[triangle], 97, 49);
    assert_eq!(pixels.dimensions(), (98, 50));
    for (point, channel) in [((14, 12), 0), ((82, 12), 1), ((48, 34), 2)] {
        let color = pixels.get_pixel(point.0, point.1).0;
        assert!(
            color[channel] > 120
                && color[3] > 200
                && (0..3)
                    .filter(|&index| index != channel)
                    .all(|index| color[index] < 100)
        );
    }
}

#[test]
fn emf_ext_create_pen_requires_bounded_extended_pen_without_dib_patterns() {
    let valid_records = [
        emf_ext_create_pen_record(1, 0, 1, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0001_0000, 0, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0001_0000, 4096, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(
            1,
            0x0001_0000 | 0x0000_0100 | 0x0000_2000,
            4,
            0,
            0x0000_00ff,
            0,
            &[],
        ),
        emf_ext_create_pen_record(
            1,
            0x0001_0000 | 0x0000_0200 | 0x0000_1000,
            6,
            0,
            0x0000_00ff,
            0,
            &[],
        ),
        emf_ext_create_pen_record(1, 0x0001_0005, 3, 1, 0, 0, &[]),
        emf_ext_create_pen_record(1, 0x0001_0005, 3, 0, 0, 0, &[]),
        emf_ext_create_pen_record(1, 0x0001_0000, 2, 2, 0x0000_00ff, 11, &[]),
        emf_ext_create_pen_record(1, 0x0001_0007, 2, 0, 0x0000_00ff, 0, &[3, 1, 2, 1]),
        emf_ext_create_pen_record(1, 0x0001_0007, 2, 0, 0x0000_00ff, 0, &[1; 16]),
        emf_ext_create_pen_record(1, 0x0000_0007, 1, 0, 0x0000_00ff, 0, &[1, 2]),
    ];
    for record in &valid_records {
        assert_emf_work_at(std::slice::from_ref(record), 96, 48, 1);
    }

    let mut invalid = vec![
        emf_ext_create_pen_record(0, 0x0001_0000, 2, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0000_0010, 1, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0000_0009, 1, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0000_0300, 1, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0000_3000, 1, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0002_0000, 1, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0001_0008, 1, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0000_0000, 0, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0000_0000, 2, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0001_0000, 4097, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0000_0000, 1, 2, 0x0000_00ff, 5, &[]),
        emf_ext_create_pen_record(1, 0x0001_0000, 2, 2, 0x0000_00ff, 12, &[]),
        emf_ext_create_pen_record(1, 0x0001_0000, 2, 3, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0001_0000, 2, 5, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0001_0000, 2, 1, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0001_0000, 2, 0, 0x0100_0000, 0, &[]),
        emf_ext_create_pen_record(1, 0x0000_0100, 1, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0000_1000, 1, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0000_0005, 1, 1, 0, 0, &[]),
        emf_ext_create_pen_record(1, 0x0001_0000, 2, 0, 0x0000_00ff, 0, &[1]),
        emf_ext_create_pen_record(1, 0x0001_0007, 2, 0, 0x0000_00ff, 0, &[]),
        emf_ext_create_pen_record(1, 0x0001_0007, 2, 0, 0x0000_00ff, 0, &[0]),
        emf_ext_create_pen_record(1, 0x0001_0007, 2, 0, 0x0000_00ff, 0, &[1_000_001]),
        emf_ext_create_pen_record(1, 0x0001_0007, 2, 0, 0x0000_00ff, 0, &[1; 17]),
    ];
    let valid = valid_records[0].clone();
    extend32(
        &mut invalid,
        &valid,
        &[12, 16, 20, 24].map(|offset| (offset, 4)),
    );
    let mut truncated = valid.clone();
    truncated.truncate(valid.len() - 4);
    let length = truncated.len() as u32;
    put32(&mut truncated, 4, length);
    invalid.push(truncated);
    let mut trailing = valid.clone();
    trailing.extend_from_slice(&[0; 4]);
    let length = trailing.len() as u32;
    put32(&mut trailing, 4, length);
    invalid.push(trailing);
    assert_emf_invalid(&invalid, 96, 48);

    let mut out_of_range = valid.clone();
    put32(&mut out_of_range, 8, 8);
    assert_emf_rejected_at(&[out_of_range], 96, 48);
    assert_emf_rejected_at(&[valid.clone(), valid.clone()], 96, 48);
    let draw = emf(
        &[
            valid.clone(),
            emf_record(37, &[1]),
            emf_record(37, &[0x8000_0005u32 as i32]),
            emf_record(43, &[8, 8, 88, 40]),
            emf_record(37, &[0x8000_0008u32 as i32]),
            emf_record(40, &[1]),
        ],
        96,
        48,
    );
    assert!(inspect(&draw).is_ok());
    let selected_delete = emf(
        &[valid.clone(), emf_record(37, &[1]), emf_record(40, &[1])],
        96,
        48,
    );
    assert!(inspect(&selected_delete).is_err());
    assert_emf_rejected_at(&[path_record(59), valid.clone(), path_record(60)], 96, 48);
}

#[cfg(windows)]
#[test]
fn real_emf_ext_create_pen_draws_geometric_stroke_in_private_memory() {
    let document = emf(
        &[
            emf_ext_create_pen_record(
                1,
                0x0001_0000 | 0x0000_0200 | 0x0000_2000,
                8,
                0,
                0x0000_00ff,
                0,
                &[],
            ),
            emf_record(37, &[1]),
            emf_record(37, &[0x8000_0005u32 as i32]),
            emf_record(43, &[24, 24, 72, 48]),
            emf_record(37, &[0x8000_0008u32 as i32]),
            emf_record(40, &[1]),
        ],
        97,
        49,
    );
    let pixels = decode_rgba(&document);
    assert_eq!(pixels.dimensions(), (98, 50));
    for (x, y) in [(24, 36), (27, 36), (48, 24), (48, 27)] {
        let color = pixels.get_pixel(x, y).0;
        assert!(
            color[0] > 200 && color[1] < 60 && color[2] < 60 && color[3] > 200,
            "{x},{y}: {color:?}"
        );
    }
    assert_eq!(pixels.get_pixel(48, 36).0, [0, 0, 0, 0]);
    assert_eq!(pixels.get_pixel(12, 12).0, [0, 0, 0, 0]);
}

#[test]
fn emf_ext_create_pen_admits_windows_padding_and_bounded_dib_patterns() {
    for (pen_style, entries) in [(0x0001_0000u32, &[][..]), (0x0001_0007, &[3, 1, 2, 1][..])] {
        let mut record = emf_ext_create_pen_record(1, pen_style, 8, 0, 0x0000_00ff, 0, entries);
        let padded = record.len() + 4;
        record.resize(padded, 0);
        put32(&mut record, 4, padded as u32);
        put32(&mut record, 12, padded as u32);
        put32(&mut record, 20, padded as u32);
        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 1);
    }

    for bits_per_pixel in [1u16, 4, 8, 16, 24, 32] {
        for top_down in [false, true] {
            let (dib, pixels) = match bits_per_pixel {
                1 => {
                    let (_, dib) = indexed_pattern_fixture(1, 8, top_down, 0, false);
                    (dib, 64)
                }
                4 => {
                    let (_, dib) = indexed_pattern_fixture(4, 4, top_down, 16, true);
                    (dib, 16)
                }
                8 => {
                    let (_, dib) = indexed_pattern_fixture(8, 4, top_down, 0, true);
                    (dib, 16)
                }
                16 => (direct_pattern_dib(16, top_down, 0, 4, 4, 0), 16),
                24 => (dib_crop_pattern(top_down, 0), 16),
                32 => (direct_pattern_dib(32, top_down, 0, 4, 4, 0x80), 16),
                _ => unreachable!(),
            };
            for brush_style in [5u32, 6] {
                for gap in [0usize, 4] {
                    let (pen_style, entries): (u32, &[u32]) = if gap == 4 {
                        (0x0001_0007, &[3, 1, 2, 1])
                    } else {
                        (0x0001_0000, &[])
                    };
                    let record = emf_ext_create_pen_dib_record(
                        1,
                        pen_style,
                        8,
                        brush_style,
                        0,
                        entries,
                        &dib,
                        gap,
                    );
                    assert_eq!(
                        inspect(&emf(std::slice::from_ref(&record), 96, 48))
                            .unwrap()
                            .primitive_work,
                        pixels,
                        "brush_style={brush_style} bits={bits_per_pixel} top_down={top_down} gap={gap}"
                    );
                }
            }
        }
    }
}

#[test]
fn emf_ext_create_pen_dib_patterns_reject_invalid_layouts_and_fields() {
    let dib = dib_crop_pattern(false, 0);
    let base = emf_ext_create_pen_dib_record(1, 0x0001_0000, 8, 6, 0, &[], &dib, 0);
    let header = 52usize;
    let mut invalid = Vec::new();

    extend32(
        &mut invalid,
        &base,
        &[
            (8usize, 0u32),
            (12, 48),
            (12, base.len() as u32),
            (16, 36),
            (20, 88),
            (24, 188),
            (28, 0),
            (28, 0x0001_0008),
            (36, 3),
            (36, 4),
            (36, 7),
            (36, 8),
            (36, 9),
            (40, 1),
            (40, 2),
            (40, 0x00ff_0000),
            (40, 0x0100_0000),
        ],
    );

    let mut missing_dib = base.clone();
    for offset in [12, 16, 20, 24] {
        put32(&mut missing_dib, offset, 0);
    }
    invalid.push(missing_dib);

    invalid.push(mutated32(&base, 20, 96));

    let mut trailing = base.clone();
    trailing.extend_from_slice(&[0; 4]);
    let size = trailing.len() as u32;
    put32(&mut trailing, 4, size);
    invalid.push(trailing);

    let mut truncated = base.clone();
    truncated.truncate(base.len() - 4);
    let size = truncated.len() as u32;
    put32(&mut truncated, 4, size);
    invalid.push(truncated);

    for (offset, value) in [(0usize, 39u32), (0, 41)] {
        invalid.push(mutated32(&base, header + offset, value));
    }
    for (offset, value) in [
        (4usize, 0u32),
        (4, i32::MIN as u32),
        (8, 0),
        (16, 1),
        (20, 1),
        (32, 1),
        (36, 1),
    ] {
        invalid.push(mutated32(&base, header + offset, value));
    }
    for (offset, value) in [(12usize, 2u16), (14, 2), (14, 12), (14, 48)] {
        invalid.push(mutated16(&base, header + offset, value));
    }

    let mut bad_style_entry =
        emf_ext_create_pen_dib_record(1, 0x0001_0007, 8, 6, 0, &[3, 1, 2, 1], &dib, 0);
    put32(&mut bad_style_entry, 52, 0);
    invalid.push(bad_style_entry);
    let mut overlap_styles =
        emf_ext_create_pen_dib_record(1, 0x0001_0007, 8, 6, 0, &[3, 1, 2, 1], &dib, 0);
    put32(&mut overlap_styles, 12, 64);
    invalid.push(overlap_styles);

    invalid.push(emf_ext_create_pen_dib_record(
        1,
        0x0001_0000,
        8,
        3,
        0,
        &[],
        &dib,
        0,
    ));

    let (_, indexed) = indexed_pattern_fixture(4, 4, false, 16, true);
    let indexed_base = emf_ext_create_pen_dib_record(1, 0x0001_0000, 8, 6, 0, &[], &indexed, 0);
    invalid.push(mutated32(&indexed_base, 52 + 32, 15));
    let mut bad_palette_entry = indexed_base;
    bad_palette_entry[52 + 40 + 3] = 1;
    invalid.push(bad_palette_entry);

    for (case, record) in invalid.into_iter().enumerate() {
        assert!(
            inspect(&emf(&[record], 96, 48)).is_err(),
            "invalid case {case} was admitted"
        );
    }

    assert_emf_rejected_at(&[path_record(59), base.clone(), path_record(60)], 96, 48);
    assert_emf_rejected_at(&[base.clone(), base.clone()], 96, 48);
    assert_emf_rejected_at(
        &[base.clone(), emf_record(37, &[1]), emf_record(40, &[1])],
        96,
        48,
    );
    assert_emf_ok_at(&[base.clone(), emf_record(40, &[1])], 96, 48);
}

#[test]
fn emf_ext_create_pen_dib_patterns_enforce_aggregate_and_joint_work_limits() {
    let maximum = emf_ext_create_pen_dib_record(
        1,
        0x0001_0000,
        8,
        6,
        0,
        &[],
        &pattern_dib(256, 128, 24, 0),
        0,
    );
    assert_emf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
    let over = emf_ext_create_pen_dib_record(
        1,
        0x0001_0000,
        8,
        6,
        0,
        &[],
        &pattern_dib(257, 128, 24, 0),
        0,
    );
    assert_emf_rejected_at(&[over], 1, 1);
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = emf_ext_create_pen_dib_record(
            1,
            0x0001_0000,
            8,
            6,
            0,
            &[],
            &pattern_dib(width, height, 24, 0),
            0,
        );
        assert_emf_rejected_at(&[oversized], 1, 1);
    }

    let repeated_dib = pattern_dib(200, 100, 24, 0);
    let first = emf_ext_create_pen_dib_record(1, 0x0001_0000, 8, 6, 0, &[], &repeated_dib, 0);
    let second = emf_ext_create_pen_dib_record(2, 0x0001_0000, 8, 6, 0, &[], &repeated_dib, 0);
    assert_emf_work_at(std::slice::from_ref(&first), 1, 1, 20000);
    assert_emf_rejected_at(&[first, second], 1, 1);

    let balanced =
        emf_ext_create_pen_dib_record(1, 0x0001_0000, 8, 6, 0, &[], &pattern_dib(8, 8, 24, 0), 0);
    assert_emf_work_at(std::slice::from_ref(&balanced), 1024, 1024, 64);
    assert_emf_rejected_at(&[balanced], 1025, 1024);
}

#[cfg(windows)]
#[test]
fn real_emf_ext_create_pen_draws_dib_pattern_geometric_stroke_in_private_memory() {
    for (top_down, image_size, gap) in [
        (false, 0u32, 0usize),
        (false, 48, 4),
        (true, 0, 4),
        (true, 48, 0),
    ] {
        let dib = dib_crop_pattern(top_down, image_size);
        let document = emf(
            &[
                emf_ext_create_pen_dib_record(1, 0x0001_0000, 8, 6, 0, &[], &dib, gap),
                emf_record(37, &[1]),
                emf_record(37, &[0x8000_0005u32 as i32]),
                emf_record(43, &[24, 24, 72, 48]),
                emf_record(37, &[0x8000_0008u32 as i32]),
                emf_record(40, &[1]),
            ],
            97,
            49,
        );
        let pixels = decode_rgba(&document);
        assert_eq!(pixels.dimensions(), (98, 50));
        for (x, y) in [
            (25usize, 22usize),
            (26, 22),
            (27, 22),
            (28, 22),
            (25, 26),
            (48, 22),
            (48, 25),
            (48, 26),
        ] {
            assert_eq!(
                pixels.get_pixel(x as u32, y as u32).0,
                dib_crop_color(x % 4, y % 4),
                "top_down={top_down} image_size={image_size} gap={gap} at ({x}, {y})"
            );
        }
        assert_transparent_pixels(&pixels, &[(48u32, 36u32), (12, 12)]);
    }
}

#[test]
fn emf_ext_flood_fill_requires_exact_layout_bounded_start_color_and_mode() {
    for mode in [0, 1] {
        for start in [[-1_000_000, 1_000_000], [0, 0]] {
            let record = emf_ext_flood_fill_record(start, 0x00ff_ffff, mode);
            assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 128);
        }
    }
    let valid = emf_ext_flood_fill_record([8, 8], 0x0000_00ff, 0);
    let invalid = [
        emf_ext_flood_fill_record([8, 8], 0x0000_00ff, 2),
        emf_ext_flood_fill_record([8, 8], 0x0000_00ff, u32::MAX),
        emf_ext_flood_fill_record([8, 8], 0x0100_0000, 0),
        emf_ext_flood_fill_record([1_000_001, 8], 0x0000_00ff, 0),
        emf_ext_flood_fill_record([8, -1_000_001], 0x0000_00ff, 0),
        valid[..20].to_vec(),
        [valid.as_slice(), &[0; 4]].concat(),
    ];
    assert_emf_invalid(&invalid, 96, 48);
    assert_emf_rejected_at(&[path_record(59), valid.clone(), path_record(60)], 96, 48);
    let mut fills = vec![valid.clone(); 256];
    assert_emf_work_at(&fills, 1, 1, 32768);
    fills.push(valid);
    assert_emf_rejected_at(&fills, 1, 1);
}

#[cfg(windows)]
#[test]
fn real_emf_ext_flood_fill_renders_border_and_surface_modes_in_private_memory() {
    let border_fill = emf(
        &[
            emf_record(38, &[2, 0, 3, 0, 0x00ff_0000]),
            emf_record(39, &[1, 0, 0x0000_00ff, 0]),
            emf_record(37, &[2]),
            emf_record(37, &[0x8000_0005u32 as i32]),
            emf_record(43, &[16, 16, 80, 48]),
            emf_record(37, &[1]),
            emf_ext_flood_fill_record([48, 32], 0x00ff_0000, 0),
            emf_record(37, &[0x8000_0000u32 as i32]),
            emf_record(37, &[0x8000_0008u32 as i32]),
            emf_record(40, &[1]),
            emf_record(40, &[2]),
        ],
        97,
        49,
    );
    let pixels = decode_rgba(&border_fill);
    assert_eq!(pixels.dimensions(), (98, 50));
    assert_eq!(pixels.get_pixel(48, 32).0, [255, 0, 0, 255]);
    let border = pixels.get_pixel(16, 32).0;
    assert!(border[2] > 200 && border[0] < 60 && border[3] > 200);
    assert_eq!(pixels.get_pixel(12, 32).0, [0, 0, 0, 0]);
    assert_eq!(pixels.get_pixel(4, 4).0, [0, 0, 0, 0]);

    let surface_fill = emf(
        &[
            emf_record(39, &[1, 0, 0x00ff_0000, 0]),
            emf_record(37, &[0x8000_0000u32 as i32]),
            emf_record(37, &[0x8000_0008u32 as i32]),
            emf_record(43, &[16, 16, 80, 48]),
            emf_record(37, &[1]),
            emf_ext_flood_fill_record([48, 32], 0x00ff_ffff, 1),
            emf_record(37, &[0x8000_0000u32 as i32]),
            emf_record(40, &[1]),
        ],
        97,
        49,
    );
    let pixels = decode_rgba(&surface_fill);
    assert_eq!(pixels.dimensions(), (98, 50));
    for point in [(48, 32), (20, 24)] {
        let color = pixels.get_pixel(point.0, point.1).0;
        assert!(color[2] > 200 && color[0] < 60 && color[3] > 200);
    }
    assert_eq!(pixels.get_pixel(12, 32).0, [0, 0, 0, 0]);
    assert_eq!(pixels.get_pixel(4, 4).0, [0, 0, 0, 0]);
}

#[test]
fn wmf_patblt_requires_bounded_rops_dimensions_and_stable_frame() {
    const PATCOPY: u32 = 0x00f0_0021;
    for rop in [PATCOPY, 0x0000_0042, 0x00ff_0062] {
        for (x, y, width, height) in [
            (i16::MIN, i16::MAX, 1, 4096),
            (i16::MAX, i16::MIN, 4096, 1),
            (0, 0, 96, 48),
        ] {
            let record = wmf_patblt_record(rop, x, y, width, height);
            assert_wmf_work(std::slice::from_ref(&record), 4);
        }
    }

    let valid = wmf_patblt_record(PATCOPY, 8, 12, 40, 20);
    for record in [
        wmf_patblt_record(0x0055_0009, 8, 12, 40, 20),
        wmf_patblt_record(0x005a_0049, 8, 12, 40, 20),
        wmf_patblt_record(0x0033_0008, 8, 12, 40, 20),
        wmf_patblt_record(PATCOPY, 8, 12, 0, 20),
        wmf_patblt_record(PATCOPY, 8, 12, -1, 20),
        wmf_patblt_record(PATCOPY, 8, 12, 4097, 20),
        wmf_patblt_record(PATCOPY, 8, 12, 40, 0),
        wmf_patblt_record(PATCOPY, 8, 12, 40, -1),
        wmf_patblt_record(PATCOPY, 8, 12, 40, 4097),
        valid[..16].to_vec(),
        [valid.as_slice(), &[0, 0]].concat(),
    ] {
        assert_wmf_rejected(&[record]);
    }

    let framed = recorded_frame_wmf(std::slice::from_ref(&valid), [0, 0, 96, 48]);
    assert_eq!(inspect(&framed).unwrap().primitive_work, 4);
    assert!(inspect(&recorded_frame_wmf(
        &[valid.clone(), wmf_record(0x020b, &[1, 1]), valid.clone()],
        [0, 0, 96, 48],
    ))
    .is_err());

    let repeated = vec![valid.clone(); 4095];
    assert_wmf_work_at(&repeated, 1, 1, 16_380);
    let mut too_many = repeated;
    too_many.push(valid);
    assert_wmf_rejected_at(&too_many, 1, 1);
}

#[test]
fn wmf_constant_blts_admit_only_exact_no_bitmap_layouts_and_constant_rops() {
    const BLACKNESS: u32 = 0x0000_0042;
    const WHITENESS: u32 = 0x00ff_0062;

    for rop in [BLACKNESS, WHITENESS] {
        for (x, y, width, height) in [
            (i16::MIN, i16::MAX, 1, 4096),
            (i16::MAX, i16::MIN, 4096, 1),
            (0, 0, 96, 48),
        ] {
            let bitblt = wmf_bitblt_no_bitmap_record(
                rop,
                [i16::MAX, i16::MIN],
                i16::MIN,
                [x, y, width, height],
            );
            let stretchblt = wmf_stretchblt_no_bitmap_record(
                rop,
                [0, -1],
                [i16::MIN, i16::MAX],
                i16::MAX,
                [x, y, width, height],
            );
            for record in [bitblt, stretchblt] {
                assert_wmf_work(std::slice::from_ref(&record), 4);
                assert_eq!(
                    inspect(&recorded_frame_wmf(
                        std::slice::from_ref(&record),
                        [0, 0, 96, 48]
                    ))
                    .unwrap()
                    .primitive_work,
                    4
                );
            }
        }
    }

    let bitblt = wmf_bitblt_no_bitmap_record(BLACKNESS, [0, 0], 0, [8, 12, 40, 20]);
    let stretchblt = wmf_stretchblt_no_bitmap_record(WHITENESS, [1, 1], [0, 0], 0, [8, 12, 40, 20]);
    let mut invalid = Vec::new();
    for rop in [0, 0x00cc_0020, 0x00f0_0021, 0x0055_0009] {
        invalid.push(wmf_bitblt_no_bitmap_record(rop, [0, 0], 0, [8, 12, 40, 20]));
        invalid.push(wmf_stretchblt_no_bitmap_record(
            rop,
            [1, 1],
            [0, 0],
            0,
            [8, 12, 40, 20],
        ));
    }
    for (width, height) in [(0, 20), (-1, 20), (4097, 20), (40, 0), (40, -1), (40, 4097)] {
        invalid.push(wmf_bitblt_no_bitmap_record(
            BLACKNESS,
            [0, 0],
            0,
            [8, 12, width, height],
        ));
        invalid.push(wmf_stretchblt_no_bitmap_record(
            WHITENESS,
            [1, 1],
            [0, 0],
            0,
            [8, 12, width, height],
        ));
    }
    for record in [bitblt.clone(), stretchblt.clone()] {
        invalid.push(record[..record.len() - 2].to_vec());
        invalid.push([record.as_slice(), &[0, 0]].concat());
    }
    let mut bitblt_with_high_byte = bitblt.clone();
    put16(&mut bitblt_with_high_byte, 4, 0x0a22);
    bitblt_with_high_byte.extend_from_slice(&[0, 0]);
    let words = (bitblt_with_high_byte.len() / 2) as u32;
    put32(&mut bitblt_with_high_byte, 0, words);
    invalid.push(bitblt_with_high_byte);
    let mut stretchblt_with_high_byte = stretchblt.clone();
    put16(&mut stretchblt_with_high_byte, 4, 0x0c23);
    stretchblt_with_high_byte.extend_from_slice(&[0; 4]);
    let words = (stretchblt_with_high_byte.len() / 2) as u32;
    put32(&mut stretchblt_with_high_byte, 0, words);
    invalid.push(stretchblt_with_high_byte);
    assert_wmf_invalid(&invalid, 96, 48);

    for record in [bitblt.clone(), stretchblt.clone()] {
        assert!(inspect(&recorded_frame_wmf(
            &[record.clone(), wmf_record(0x020b, &[1, 1]), record.clone(),],
            [0, 0, 96, 48],
        ))
        .is_err());
    }
    let mut records = vec![bitblt; 2047];
    records.extend(vec![stretchblt; 2048]);
    assert_wmf_work_at(&records, 1, 1, 16_380);
    records.push(wmf_bitblt_no_bitmap_record(
        0x0000_0042,
        [0, 0],
        0,
        [8, 12, 40, 20],
    ));
    assert_wmf_rejected_at(&records, 1, 1);
}

#[test]
fn wmf_constant_dib_blts_admit_only_exact_no_bitmap_layouts_and_constant_rops() {
    const BLACKNESS: u32 = 0x0000_0042;
    const WHITENESS: u32 = 0x00ff_0062;

    for rop in [BLACKNESS, WHITENESS] {
        for (x, y, width, height) in [
            (i16::MIN, i16::MAX, 1, 4096),
            (i16::MAX, i16::MIN, 4096, 1),
            (0, 0, 96, 48),
        ] {
            let bitblt = wmf_dib_bitblt_no_bitmap_record(
                rop,
                [i16::MAX, i16::MIN],
                i16::MIN,
                [x, y, width, height],
            );
            let stretchblt = wmf_dib_stretchblt_no_bitmap_record(
                rop,
                [0, -1],
                [i16::MIN, i16::MAX],
                i16::MAX,
                [x, y, width, height],
            );
            for record in [bitblt, stretchblt] {
                assert_wmf_work(std::slice::from_ref(&record), 4);
                assert_eq!(
                    inspect(&recorded_frame_wmf(
                        std::slice::from_ref(&record),
                        [0, 0, 96, 48]
                    ))
                    .unwrap()
                    .primitive_work,
                    4
                );
            }
        }
    }

    let bitblt = wmf_dib_bitblt_no_bitmap_record(BLACKNESS, [0, 0], 0, [8, 12, 40, 20]);
    let stretchblt =
        wmf_dib_stretchblt_no_bitmap_record(WHITENESS, [1, 1], [0, 0], 0, [8, 12, 40, 20]);
    let mut invalid = Vec::new();
    for rop in [0, 0x00cc_0020, 0x00f0_0021, 0x0055_0009] {
        invalid.push(wmf_dib_bitblt_no_bitmap_record(
            rop,
            [0, 0],
            0,
            [8, 12, 40, 20],
        ));
        invalid.push(wmf_dib_stretchblt_no_bitmap_record(
            rop,
            [1, 1],
            [0, 0],
            0,
            [8, 12, 40, 20],
        ));
    }
    for (width, height) in [(0, 20), (-1, 20), (4097, 20), (40, 0), (40, -1), (40, 4097)] {
        invalid.push(wmf_dib_bitblt_no_bitmap_record(
            BLACKNESS,
            [0, 0],
            0,
            [8, 12, width, height],
        ));
        invalid.push(wmf_dib_stretchblt_no_bitmap_record(
            WHITENESS,
            [1, 1],
            [0, 0],
            0,
            [8, 12, width, height],
        ));
    }
    for record in [bitblt.clone(), stretchblt.clone()] {
        invalid.push(record[..record.len() - 2].to_vec());
        invalid.push([record.as_slice(), &[0, 0]].concat());
        let mut embedded = record;
        embedded.extend_from_slice(&[0; 40]);
        let words = (embedded.len() / 2) as u32;
        put32(&mut embedded, 0, words);
        invalid.push(embedded);
    }
    let mut bitblt_with_high_byte = bitblt.clone();
    put16(&mut bitblt_with_high_byte, 4, 0x0a40);
    bitblt_with_high_byte.extend_from_slice(&[0, 0]);
    let words = (bitblt_with_high_byte.len() / 2) as u32;
    put32(&mut bitblt_with_high_byte, 0, words);
    invalid.push(bitblt_with_high_byte);
    let mut stretchblt_with_high_byte = stretchblt.clone();
    put16(&mut stretchblt_with_high_byte, 4, 0x0c41);
    stretchblt_with_high_byte.extend_from_slice(&[0; 4]);
    let words = (stretchblt_with_high_byte.len() / 2) as u32;
    put32(&mut stretchblt_with_high_byte, 0, words);
    invalid.push(stretchblt_with_high_byte);
    assert_wmf_invalid(&invalid, 96, 48);

    for record in [bitblt, stretchblt] {
        assert!(inspect(&recorded_frame_wmf(
            &[record.clone(), wmf_record(0x020b, &[1, 1]), record,],
            [0, 0, 96, 48],
        ))
        .is_err());
    }
}

#[cfg(windows)]
#[test]
fn real_wmf_constant_blts_and_dib_blts_render_black_and_white_rectangles_in_private_memory() {
    const BLACKNESS: u32 = 0x0000_0042;
    const WHITENESS: u32 = 0x00ff_0062;
    let expected = [
        (
            wmf_bitblt_no_bitmap_record(BLACKNESS, [-123, 456], 0x5a5a, [8, 12, 40, 20]),
            [0u8, 0, 0, 255],
        ),
        (
            wmf_bitblt_no_bitmap_record(WHITENESS, [123, -456], -0x5a5a, [8, 12, 40, 20]),
            [255u8, 255, 255, 255],
        ),
        (
            wmf_stretchblt_no_bitmap_record(
                BLACKNESS,
                [0, 0],
                [-123, 456],
                0x5a5a,
                [8, 12, 40, 20],
            ),
            [0u8, 0, 0, 255],
        ),
        (
            wmf_stretchblt_no_bitmap_record(
                WHITENESS,
                [20, 10],
                [123, -456],
                -0x5a5a,
                [8, 12, 40, 20],
            ),
            [255u8, 255, 255, 255],
        ),
        (
            wmf_dib_bitblt_no_bitmap_record(BLACKNESS, [-123, 456], 0x5a5a, [8, 12, 40, 20]),
            [0u8, 0, 0, 255],
        ),
        (
            wmf_dib_bitblt_no_bitmap_record(WHITENESS, [123, -456], -0x5a5a, [8, 12, 40, 20]),
            [255u8, 255, 255, 255],
        ),
        (
            wmf_dib_stretchblt_no_bitmap_record(
                BLACKNESS,
                [0, 0],
                [-123, 456],
                0x5a5a,
                [8, 12, 40, 20],
            ),
            [0u8, 0, 0, 255],
        ),
        (
            wmf_dib_stretchblt_no_bitmap_record(
                WHITENESS,
                [20, 10],
                [123, -456],
                -0x5a5a,
                [8, 12, 40, 20],
            ),
            [255u8, 255, 255, 255],
        ),
    ];
    for (record, color) in expected {
        let pixels = decode_wmf_rgba(
            &[
                wmf_record(0x0103, &[8]),
                wmf_record(0x020c, &[48, 96]),
                wmf_record(0x020e, &[48, 96]),
                record,
            ],
            96,
            48,
        );
        assert_eq!(pixels.dimensions(), (96, 48));
        for y in 12u32..32 {
            for x in 8u32..48 {
                assert_eq!(pixels.get_pixel(x, y).0, color);
            }
        }
        assert_transparent_pixels(
            &pixels,
            &[(7u32, 12u32), (48, 12), (8, 11), (8, 32), (4, 4)],
        );
    }
}

#[test]
fn wmf_ext_flood_fill_requires_exact_layout_bounded_color_and_mode() {
    for mode in [0, 1] {
        for start in [[i16::MIN, i16::MAX], [0, 0]] {
            let record = wmf_ext_flood_fill_record(start, 0x00ff_ffff, mode);
            assert_wmf_work(std::slice::from_ref(&record), 128);
        }
    }
    let valid = wmf_ext_flood_fill_record([8, 8], 0x0000_00ff, 0);
    for record in [
        wmf_ext_flood_fill_record([8, 8], 0x0000_00ff, 2),
        wmf_ext_flood_fill_record([8, 8], 0x0000_00ff, u16::MAX),
        wmf_ext_flood_fill_record([8, 8], 0x0100_0000, 0),
        valid[..14].to_vec(),
        [valid.as_slice(), &[0, 0]].concat(),
    ] {
        assert_wmf_rejected(&[record]);
    }
    let framed = recorded_frame_wmf(std::slice::from_ref(&valid), [0, 0, 96, 48]);
    assert_eq!(inspect(&framed).unwrap().primitive_work, 128);
    assert!(inspect(&recorded_frame_wmf(
        &[valid.clone(), wmf_record(0x020b, &[1, 1]), valid.clone(),],
        [0, 0, 96, 48],
    ))
    .is_err());
    let mut fills = vec![valid.clone(); 256];
    assert_wmf_work_at(&fills, 1, 1, 32768);
    fills.push(valid);
    assert_wmf_rejected_at(&fills, 1, 1);
}

#[test]
fn wmf_flood_fill_requires_exact_layout_bounded_color_and_stable_frame() {
    for start in [[i16::MIN, i16::MAX], [0, 0]] {
        let record = wmf_flood_fill_record(start, 0x00ff_ffff);
        assert_wmf_work(std::slice::from_ref(&record), 128);
    }
    let valid = wmf_flood_fill_record([8, 8], 0x0000_00ff);
    for record in [
        wmf_flood_fill_record([8, 8], 0x0100_0000),
        valid[..12].to_vec(),
        [valid.as_slice(), &[0, 0]].concat(),
    ] {
        assert_wmf_rejected(&[record]);
    }
    let framed = recorded_frame_wmf(std::slice::from_ref(&valid), [0, 0, 96, 48]);
    assert_eq!(inspect(&framed).unwrap().primitive_work, 128);
    assert!(inspect(&recorded_frame_wmf(
        &[valid.clone(), wmf_record(0x020b, &[1, 1]), valid.clone(),],
        [0, 0, 96, 48],
    ))
    .is_err());
    let mut fills = vec![valid.clone(); 256];
    assert_wmf_work_at(&fills, 1, 1, 32768);
    fills.push(valid);
    assert_wmf_rejected_at(&fills, 1, 1);
}

#[cfg(windows)]
#[test]
fn real_wmf_extended_and_legacy_flood_fills_render_in_private_memory() {
    let border_fill = wmf(
        &[
            wmf_record(0x0103, &[8]),
            wmf_record(0x020c, &[48, 96]),
            wmf_record(0x020e, &[48, 96]),
            wmf_record(0x02fc, &[0, 0x00ff, 0, 0]),
            wmf_record(0x02fa, &[0, 1, 0, 0, 0x00ff]),
            wmf_record(0x012d, &[0x8005]),
            wmf_record(0x012d, &[1]),
            wmf_record(0x041b, &[48, 80, 16, 16]),
            wmf_record(0x012d, &[0]),
            wmf_ext_flood_fill_record([48, 32], 0x00ff_0000, 0),
        ],
        96,
        48,
    );
    let pixels = decode_rgba(&border_fill);
    assert_eq!(pixels.dimensions(), (96, 48));
    assert_eq!(pixels.get_pixel(48, 32).0, [255, 0, 0, 255]);
    let border = pixels.get_pixel(16, 32).0;
    assert!(border[2] > 200 && border[0] < 60 && border[3] > 200);
    assert_eq!(pixels.get_pixel(12, 32).0, [0, 0, 0, 0]);
    assert_eq!(pixels.get_pixel(4, 4).0, [0, 0, 0, 0]);

    let legacy_border_fill = wmf(
        &[
            wmf_record(0x0103, &[8]),
            wmf_record(0x020c, &[48, 96]),
            wmf_record(0x020e, &[48, 96]),
            wmf_record(0x02fc, &[0, 0x00ff, 0, 0]),
            wmf_record(0x02fa, &[0, 1, 0, 0, 0x00ff]),
            wmf_record(0x012d, &[0x8005]),
            wmf_record(0x012d, &[1]),
            wmf_record(0x041b, &[48, 80, 16, 16]),
            wmf_record(0x012d, &[0]),
            wmf_flood_fill_record([48, 32], 0x00ff_0000),
        ],
        96,
        48,
    );
    let pixels = decode_rgba(&legacy_border_fill);
    assert_eq!(pixels.dimensions(), (96, 48));
    assert_eq!(pixels.get_pixel(48, 32).0, [255, 0, 0, 255]);
    let border = pixels.get_pixel(16, 32).0;
    assert!(border[2] > 200 && border[0] < 60 && border[3] > 200);
    assert_eq!(pixels.get_pixel(12, 32).0, [0, 0, 0, 0]);
    assert_eq!(pixels.get_pixel(4, 4).0, [0, 0, 0, 0]);

    let surface_fill = wmf(
        &[
            wmf_record(0x0103, &[8]),
            wmf_record(0x020c, &[48, 96]),
            wmf_record(0x020e, &[48, 96]),
            wmf_record(0x02fc, &[0, 0, 0x00ff, 0]),
            wmf_record(0x012d, &[0x8000]),
            wmf_record(0x012d, &[0x8007]),
            wmf_record(0x041b, &[48, 80, 16, 16]),
            wmf_record(0x012d, &[0]),
            wmf_ext_flood_fill_record([48, 32], 0x00ff_ffff, 1),
        ],
        96,
        48,
    );
    let pixels = decode_rgba(&surface_fill);
    assert_eq!(pixels.dimensions(), (96, 48));
    for point in [(48, 32), (20, 24)] {
        let color = pixels.get_pixel(point.0, point.1).0;
        assert!(color[2] > 200 && color[0] < 60 && color[3] > 200);
    }
    assert_eq!(pixels.get_pixel(12, 32).0, [0, 0, 0, 0]);
    assert_eq!(pixels.get_pixel(4, 4).0, [0, 0, 0, 0]);
}

#[cfg(windows)]
#[test]
fn real_wmf_patblt_deterministic_operations_render_in_private_memory() {
    let pixels = decode_rgba(&wmf_with_red_brush(vec![wmf_patblt_record(
        0x00f0_0021,
        8,
        12,
        40,
        20,
    )]));
    assert_eq!(pixels.dimensions(), (96, 48));
    assert_pixel_color(&pixels, &[(8, 12), (24, 20), (47, 31)], [255, 0, 0, 255]);
    assert_clear_alpha(&pixels, &[(7, 12), (48, 12), (8, 11), (8, 32), (4, 4)]);

    let black = decode_rgba(&wmf_with_red_brush(vec![wmf_patblt_record(
        0x0000_0042,
        8,
        12,
        40,
        20,
    )]));
    assert_eq!(black.get_pixel(24, 20).0, [0, 0, 0, 255]);
    assert_eq!(black.get_pixel(4, 4).0[3], 0);

    let white = decode_rgba(&wmf_with_red_brush(vec![wmf_patblt_record(
        0x00ff_0062,
        8,
        12,
        40,
        20,
    )]));
    assert_eq!(white.get_pixel(24, 20).0, [255, 255, 255, 255]);
    assert_eq!(white.get_pixel(4, 4).0[3], 0);
}

#[test]
fn emf_set_text_justification_requires_exact_layout_and_bounded_values() {
    for (extra, count) in [(0, 0), (-1_000_000, 1_000_000), (1_000_000, 0)] {
        let record = emf_record(120, &[extra, count]);
        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 1);
    }
    let valid = emf_record(120, &[4, 2]);
    for record in [
        emf_record(120, &[1_000_001, 0]),
        emf_record(120, &[-1_000_001, 0]),
        emf_record(120, &[0, -1]),
        emf_record(120, &[0, 1_000_001]),
        valid[..8].to_vec(),
        valid[..12].to_vec(),
        [valid.as_slice(), &[0; 4]].concat(),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
    assert_emf_rejected_at(&[path_record(59), valid, path_record(60)], 96, 48);
}

#[test]
fn emf_and_wmf_layout_records_admit_only_default_ltr_state() {
    let emf_layout = emf_record(115, &[0]);
    assert_emf_work_at(std::slice::from_ref(&emf_layout), 96, 48, 1);
    for reserved in [0, 0xabcd, u16::MAX] {
        let wmf_layout = wmf_record(0x0149, &[0, reserved]);
        assert_wmf_work(std::slice::from_ref(&wmf_layout), 1);
    }
    for record in [
        emf_record(115, &[1]),
        emf_record(115, &[2]),
        emf_record(115, &[8]),
        emf_record(115, &[9]),
        emf_record(115, &[u32::MAX as i32]),
        emf_record(115, &[]),
        emf_record(115, &[0, 0]),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
    for record in [
        wmf_record(0x0149, &[1, 0]),
        wmf_record(0x0149, &[8, 0]),
        wmf_record(0x0149, &[9, 0]),
        wmf_record(0x0149, &[u16::MAX, 0]),
        wmf_record(0x0149, &[]),
        wmf_record(0x0149, &[0]),
        wmf_record(0x0149, &[0, 0, 0]),
    ] {
        assert_wmf_rejected(&[record]);
    }
    assert_emf_rejected_at(&[path_record(59), emf_layout, path_record(60)], 96, 48);
}

#[cfg(windows)]
#[test]
fn real_emf_set_text_justification_preserves_vector_output_in_private_memory() {
    let baseline = decode_rgba(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]));
    let with_state = decode_rgba(&red_rectangle_after_records(
        vec![emf_record(120, &[8, 2])],
        [8, 8, 88, 40],
    ));
    assert_eq!(baseline.dimensions(), (98, 50));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(baseline.as_raw(), with_state.as_raw());
}

#[cfg(windows)]
#[test]
fn real_emf_text_justification_spaces_small_text_and_restores_state() {
    fn render(prefix: &[Vec<u8>], text: &str) -> (Vec<u8>, u32) {
        let mut records = vec![
            emf_font_record("Arial"),
            emf_record(37, &[1]),
            emf_record(24, &[0x0000_00ff]),
            emf_record(18, &[1]),
        ];
        records.extend_from_slice(prefix);
        records.push(emf_small_text_out_record(0x0100, text));
        let pixels = decode_emf_rgba(&records, 96, 48);
        let right_edge = pixels
            .enumerate_pixels()
            .filter(|(_, _, pixel)| pixel.0[3] != 0)
            .map(|(x, _, _)| x)
            .max()
            .expect("small text must render visible glyphs");
        (pixels.into_raw(), right_edge)
    }

    let baseline = render(&[], "A B");
    let wider = render(&[emf_record(120, &[8, 2])], "A B");
    let widest = render(&[emf_record(120, &[20, 2])], "A B");
    let one_break = render(&[emf_record(120, &[20, 1])], "A B");
    let narrower = render(&[emf_record(120, &[-8, 2])], "A B");
    assert!(wider.1 > baseline.1);
    assert!(widest.1 > wider.1);
    assert!(one_break.1 > widest.1);
    assert!(narrower.1 < baseline.1);

    let zero = render(&[emf_record(120, &[20, 0])], "A B");
    let excessive = render(&[emf_record(120, &[20, 1_000_000])], "A B");
    assert_eq!(baseline.0, zero.0);
    assert_eq!(baseline.0, excessive.0);

    let plain_baseline = render(&[], "ABC");
    let plain_justified = render(&[emf_record(120, &[20, 2])], "ABC");
    assert_eq!(plain_baseline.0, plain_justified.0);

    let restored = render(
        &[
            emf_record(33, &[]),
            emf_record(120, &[20, 2]),
            emf_record(34, &[-1]),
        ],
        "A B",
    );
    assert_eq!(baseline.0, restored.0);
}

#[test]
fn emf_color_space_records_admit_bounded_state_and_lifecycles() {
    const EMF_COLORSPACE_SRGB: u32 = 0x7352_4742;
    const EMF_COLORSPACE_WINDOWS: u32 = 0x5769_6e20;

    for wide in [false, true] {
        let expected_length = if wide { 608 } else { 340 };
        let record = emf_color_space_record(1, wide, EMF_COLORSPACE_SRGB, 2);
        assert_eq!(record.len(), expected_length);
        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 8);
        for color_space in [EMF_COLORSPACE_SRGB, EMF_COLORSPACE_WINDOWS] {
            for intent in [1, 2, 4, 8] {
                let record = emf_color_space_record(1, wide, color_space, intent);
                assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 8);
            }
        }
    }

    let ansi = emf_color_space_record(1, false, EMF_COLORSPACE_SRGB, 2);
    let second = emf_color_space_record(2, true, EMF_COLORSPACE_WINDOWS, 4);
    assert_emf_work_at(&[ansi.clone(), emf_record(100, &[1])], 96, 48, 8);
    assert_emf_work_at(&[ansi.clone(), emf_record(101, &[1])], 96, 48, 8);
    assert_emf_work_at(
        &[
            ansi.clone(),
            second.clone(),
            emf_record(100, &[1]),
            emf_record(101, &[2]),
        ],
        96,
        48,
        16,
    );
    assert_emf_work_at(
        &[
            ansi.clone(),
            emf_record(33, &[]),
            emf_record(100, &[1]),
            emf_record(34, &[-1]),
            emf_record(101, &[1]),
        ],
        96,
        48,
        8,
    );
}

#[test]
fn emf_color_space_records_reject_invalid_layouts_and_lifecycles() {
    const SRGB: u32 = 0x7352_4742;

    let ansi = emf_color_space_record(1, false, SRGB, 2);
    let wide = emf_color_space_record(1, true, SRGB, 2);
    assert_emf_rejected_at(&[emf_color_space_record(0, false, SRGB, 2)], 96, 48);
    assert_emf_rejected_at(&[emf_color_space_record(256, false, SRGB, 2)], 96, 48);

    let mut invalid = Vec::new();
    extend32(
        &mut invalid,
        &ansi,
        &[
            (12usize, 0x4241_4421u32),
            (16, 0x0000_0401),
            (20, 324),
            (24, 0),
            (24, 0x1234_5678),
            (28, 0),
            (28, 3),
            (28, 5),
            (28, 16),
        ],
    );
    for is_wide in [false, true] {
        let base = if is_wide { &wide } else { &ansi };
        let metadata_end = if is_wide { 600 } else { 340 };
        extend8(
            &mut invalid,
            &base,
            &[80, metadata_end - 1].map(|offset| (offset, 1)),
        );
        let mut truncated = base.clone();
        let truncated_size = truncated.len() as u32;
        put32(&mut truncated, 4, truncated_size);
        truncated.pop();
        invalid.push(truncated);
        let mut trailing = base.clone();
        let trailing_size = trailing.len() as u32 + 4;
        put32(&mut trailing, 4, trailing_size);
        trailing.extend_from_slice(&[0; 4]);
        invalid.push(trailing);
    }
    extend32(
        &mut invalid,
        &wide,
        &[(20usize, 584u32), (600, 1), (604, 4)],
    );
    let mut wide_data = wide.clone();
    let wide_data_size = wide_data.len() as u32 + 4;
    put32(&mut wide_data, 4, wide_data_size);
    put32(&mut wide_data, 604, 4);
    wide_data.extend_from_slice(&[0; 4]);
    invalid.push(wide_data);

    assert_emf_invalid(&invalid, 96, 48);

    let set = emf_record(100, &[1]);
    let delete = emf_record(101, &[1]);
    for records in [
        vec![set.clone()],
        vec![delete.clone()],
        vec![ansi.clone(), ansi.clone()],
        vec![ansi.clone(), emf_record(37, &[1])],
        vec![ansi.clone(), emf_record(40, &[1])],
        vec![ansi.clone(), emf_record(100, &[1]), emf_record(101, &[1])],
        vec![
            ansi.clone(),
            emf_record(100, &[1]),
            emf_record(33, &[]),
            emf_record(101, &[1]),
        ],
        vec![emf_record(39, &[1, 0, 0x00ff, 0]), delete.clone()],
        vec![path_record(59), ansi.clone(), path_record(60)],
        vec![path_record(59), set.clone(), path_record(60)],
        vec![path_record(59), emf_record(100, &[1]), path_record(60)],
        vec![path_record(59), delete.clone(), path_record(60)],
        vec![
            path_record(59),
            emf_color_space_record(1, true, SRGB, 2),
            path_record(60),
        ],
    ] {
        assert_emf_rejected_at(&records, 96, 48);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_color_space_records_preserve_private_memory_output() {
    let baseline = decode_rgba(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]));
    assert_eq!(baseline.dimensions(), (98, 50));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);

    let ansi = emf_color_space_record(2, false, 0x7352_4742, 2);
    let variants = [
        vec![ansi.clone(), emf_record(100, &[2])],
        vec![
            emf_color_space_record(2, true, 0x7352_4742, 2),
            emf_record(100, &[2]),
        ],
        vec![
            emf_color_space_record(2, false, 0x5769_6e20, 4),
            emf_record(100, &[2]),
        ],
        vec![
            ansi.clone(),
            emf_color_space_record(3, false, 0x7352_4742, 1),
            emf_record(101, &[3]),
        ],
        vec![
            ansi,
            emf_record(100, &[2]),
            emf_record(33, &[]),
            emf_record(34, &[-1]),
        ],
    ];
    for records in variants {
        let pixels = decode_rgba(&red_rectangle_after_records(records, [8, 8, 88, 40]));
        assert_eq!(baseline.as_raw(), pixels.as_raw());
    }
}

#[cfg(windows)]
#[test]
fn real_emf_and_wmf_default_layout_state_preserve_vector_output() {
    let emf_baseline = decode_rgba(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]));
    let emf_with_layout = decode_rgba(&red_rectangle_after_records(
        vec![emf_record(115, &[0])],
        [8, 8, 88, 40],
    ));
    assert_eq!(emf_baseline.dimensions(), (98, 50));
    assert_eq!(emf_baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(emf_baseline.as_raw(), emf_with_layout.as_raw());

    let rectangle = wmf_record(0x041b, &[40, 88, 8, 8]);
    let wmf_baseline = decode_rgba(&wmf_with_red_brush(vec![rectangle.clone()]));
    let wmf_with_layout = decode_rgba(&wmf_with_red_brush(vec![
        wmf_record(0x0149, &[0, 0]),
        rectangle,
    ]));
    assert_eq!(wmf_baseline.dimensions(), (96, 48));
    assert_eq!(wmf_baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(wmf_baseline.as_raw(), wmf_with_layout.as_raw());
}

#[test]
fn emf_region_fills_frames_inversion_and_paint_require_bounded_rectangles_and_brushes() {
    let block = [[24, 12, 72, 36]];
    let blue_brush = emf_record(39, &[1, 0, 0x00ff_0000, 0]);
    let fill = emf_region_record(71, [16, 8, 80, 40], Some(1), None, &block);
    let frame = emf_region_record(72, [16, 8, 80, 40], Some(0x8000_0000), Some([4, 3]), &block);
    let paint = emf_region_record(74, [16, 8, 80, 40], None, None, &block);
    let invert = emf_region_record(73, [16, 8, 80, 40], None, None, &block);
    assert_emf_work_at(&[blue_brush.clone(), fill.clone()], 96, 48, 132);
    assert_emf_work_at(std::slice::from_ref(&frame), 96, 48, 132);
    assert_emf_work_at(std::slice::from_ref(&paint), 96, 48, 132);
    assert_emf_work_at(std::slice::from_ref(&invert), 96, 48, 132);
    let two = [[0, 0, 8, 8], [16, 16, 24, 24]];
    let invert_two = emf_region_record(73, [0, 0, 24, 24], None, None, &two);
    assert_emf_work_at(&[invert_two], 96, 48, 136);
    assert_emf_work_at(
        &[
            blue_brush.clone(),
            emf_region_record(71, [0, 0, 24, 24], Some(1), None, &two),
            emf_region_record(74, [0, 0, 24, 24], None, None, &two),
        ],
        96,
        48,
        272,
    );

    let mut invalid = vec![
        emf_region_record(71, [16, 8, 80, 40], Some(1), None, &[]),
        emf_region_record(71, [16, 8, 80, 40], Some(2), None, &block),
        emf_region_record(71, [16, 8, 80, 40], Some(8), None, &block),
        emf_region_record(71, [16, 8, 80, 40], Some(0x8000_0008), None, &block),
        emf_region_record(73, [16, 8, 80, 40], None, None, &[]),
        emf_region_record(72, [16, 8, 80, 40], Some(0x8000_0000), Some([0, 3]), &block),
        emf_region_record(72, [16, 8, 80, 40], Some(0x8000_0000), Some([4, 0]), &block),
        emf_region_record(
            72,
            [16, 8, 80, 40],
            Some(0x8000_0000),
            Some([-1, 3]),
            &block,
        ),
        emf_region_record(
            72,
            [16, 8, 80, 40],
            Some(0x8000_0000),
            Some([4097, 3]),
            &block,
        ),
        emf_region_record(74, [16, 8, 80, 40], None, None, &[[24, 12, 24, 36]]),
    ];
    invalid.push(mutated32(&paint, 24, 44));
    let mut truncated = paint.clone();
    truncated.truncate(paint.len() - 4);
    let length = truncated.len() as u32;
    put32(&mut truncated, 4, length);
    invalid.push(truncated);
    let mut trailing = paint.clone();
    trailing.extend_from_slice(&[0; 4]);
    let length = trailing.len() as u32;
    put32(&mut trailing, 4, length);
    invalid.push(trailing);
    extend32(
        &mut invalid,
        &paint,
        &[(28, 28), (32, 2), (36, 0), (40, 12), (44, 76), (60, 4)],
    );
    invalid.push(mutated32(&paint, 8, 1_000_001));
    assert_emf_invalid(&invalid, 96, 48);

    let pen_at_one = emf_record(38, &[1, 0, 1, 0, 0x0000_00ff]);
    assert_emf_rejected_at(&[pen_at_one, fill.clone()], 96, 48);
    assert_emf_rejected_at(
        &[blue_brush.clone(), emf_record(40, &[1]), fill.clone()],
        96,
        48,
    );
    assert_emf_rejected_at(
        &[blue_brush, path_record(59), fill.clone(), path_record(60)],
        96,
        48,
    );
    assert_emf_rejected_at(&[path_record(59), frame, path_record(60)], 96, 48);
    assert_emf_rejected_at(&[path_record(59), paint.clone(), path_record(60)], 96, 48);
    assert_emf_rejected_at(&[path_record(59), invert, path_record(60)], 96, 48);

    let records = vec![paint.clone(); 248];
    assert_emf_work_at(&records, 1, 1, 32736);
    let mut over = records;
    over.push(paint);
    assert_emf_rejected_at(&over, 1, 1);
}

#[cfg(windows)]
#[test]
fn real_emf_region_fills_frames_inversion_and_paint_render_in_private_memory() {
    let block = [[24, 12, 72, 36]];
    let blue_brush = emf_record(39, &[1, 0, 0x00ff_0000, 0]);

    let fill = emf(
        &[
            blue_brush.clone(),
            emf_region_record(71, [16, 8, 80, 40], Some(1), None, &block),
            emf_record(40, &[1]),
        ],
        97,
        49,
    );
    let pixels = decode_rgba(&fill);
    assert_eq!(pixels.dimensions(), (98, 50));
    let center = pixels.get_pixel(48, 24).0;
    assert!(center[2] > 200 && center[0] < 60 && center[3] > 200);
    assert_eq!(pixels.get_pixel(4, 4).0, [0, 0, 0, 0]);

    let frame = emf(
        &[
            blue_brush.clone(),
            emf_region_record(72, [16, 8, 80, 40], Some(1), Some([4, 4]), &block),
            emf_record(40, &[1]),
        ],
        97,
        49,
    );
    let pixels = decode_rgba(&frame);
    assert_eq!(pixels.dimensions(), (98, 50));
    for point in [(26, 24), (48, 14)] {
        let color = pixels.get_pixel(point.0, point.1).0;
        assert!(color[2] > 200 && color[0] < 60 && color[3] > 200);
    }
    assert_eq!(pixels.get_pixel(48, 24).0, [0, 0, 0, 0]);
    assert_eq!(pixels.get_pixel(4, 4).0, [0, 0, 0, 0]);

    let red_brush = emf_record(39, &[1, 0, 0x0000_00ff, 0]);
    let paint = emf(
        &[
            red_brush,
            emf_record(37, &[1]),
            emf_region_record(74, [16, 8, 80, 40], None, None, &block),
            emf_record(37, &[0x8000_0000u32 as i32]),
            emf_record(40, &[1]),
        ],
        97,
        49,
    );
    let pixels = decode_rgba(&paint);
    assert_eq!(pixels.dimensions(), (98, 50));
    assert_eq!(pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(pixels.get_pixel(4, 4).0, [0, 0, 0, 0]);

    let inverted = emf(
        &[
            emf_record(39, &[1, 0, 0x000000ff, 0]),
            emf_record(37, &[1]),
            emf_record(37, &[0x80000008u32 as i32]),
            emf_record(43, &[0, 0, 96, 48]),
            emf_region_record(73, [16, 8, 80, 40], None, None, &block),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(40, &[1]),
        ],
        97,
        49,
    );
    let pixels = decode_rgba(&inverted);
    assert_eq!(pixels.dimensions(), (98, 50));
    for point in [(24, 12), (48, 24), (71, 35)] {
        let color = pixels.get_pixel(point.0, point.1).0;
        assert!(
            color[0] < 16 && color[1] > 239 && color[2] > 239,
            "expected inverted cyan at {point:?}, got {color:?}"
        );
    }
    for point in [(4, 4), (23, 12), (48, 11), (48, 36), (72, 24)] {
        assert_eq!(
            pixels.get_pixel(point.0, point.1).0,
            [255, 0, 0, 255],
            "expected retained red at {point:?}"
        );
    }
    assert_eq!(pixels.get_pixel(96, 24).0[3], 0);
}

#[test]
fn emf_ufi_mapping_state_records_require_exact_bounded_layouts() {
    for ufi in [[0, 0], [0x1234_5678, 0x9abc_def0], [u32::MAX; 2]] {
        let record = emf_force_ufi_mapping_record(ufi);
        assert_eq!(record.len(), 16);
        assert_emf_work_at(&[record], 96, 48, 1);
    }

    let force = emf_force_ufi_mapping_record([0x1234_5678, 1]);
    for record in [
        force[..12].to_vec(),
        [force.as_slice(), &[0, 0, 0, 0]].concat(),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }

    let empty = emf_set_linked_ufis_record(&[], [u32::MAX; 2]);
    assert_eq!(empty.len(), 20);
    assert_emf_work_at(&[empty], 96, 48, 1);

    let exact = vec![[0x1234_5678, 1]; 64];
    let full = emf_set_linked_ufis_record(&exact, [u32::MAX; 2]);
    assert_eq!(full.len(), 20 + 64 * 8);
    assert_emf_work_at(std::slice::from_ref(&full), 96, 48, 1);

    let too_many = emf_set_linked_ufis_record(&vec![[1, 2]; 65], [0, 0]);
    assert_eq!(too_many.len(), 20 + 65 * 8);
    assert_emf_rejected_at(&[too_many], 96, 48);

    let mut wrong_count = full.clone();
    put32(&mut wrong_count, 8, 63);
    let mut truncated = full.clone();
    truncated.truncate(full.len() - 4);
    let mut trailing = full;
    trailing.extend_from_slice(&[0, 0, 0, 0]);
    let huge_count = emf_record(119, &[u32::MAX as i32, 0, 0]);
    assert_eq!(huge_count.len(), 20);
    for record in [wrong_count, truncated, trailing, huge_count] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_ufi_mapping_state_records_preserve_private_memory_output() {
    let drawing = vec![
        emf_record(39, &[1, 0, 0x0000_00ff, 0]),
        emf_record(37, &[1]),
        emf_record(43, &[8, 8, 88, 40]),
        emf_record(37, &[0x8000_0000u32 as i32]),
        emf_record(40, &[1]),
    ];
    let baseline = decode_emf_rgba(&drawing, 96, 48);
    assert!(baseline.pixels().any(|pixel| pixel.0 == [255, 0, 0, 255]));

    let mut with_state = vec![
        emf_force_ufi_mapping_record([0x1234_5678, 1]),
        emf_set_linked_ufis_record(
            &[[0x89ab_cdef, 2], [0x1357_2468, 3]],
            [0xffff_ffff, 0xffff_ffff],
        ),
    ];
    with_state.extend(drawing);
    let preserved = decode_emf_rgba(&with_state, 96, 48);
    assert_eq!(baseline.as_raw(), preserved.as_raw());
}

#[test]
fn emf_and_wmf_set_rop2_accept_only_deterministic_modes() {
    for mode in [1u32, 4, 11, 13, 16] {
        assert_emf_work_at(&[emf_record(20, &[mode as i32])], 96, 48, 1);
        assert_wmf_work(&[wmf_record(0x0104, &[mode as u16])], 1);
    }

    for mode in [0u32, 2, 3, 5, 6, 7, 8, 9, 10, 12, 14, 15, 17, 255] {
        assert_emf_rejected_at(&[emf_record(20, &[mode as i32])], 96, 48);
        assert_wmf_rejected(&[wmf_record(0x0104, &[mode as u16])]);
    }
    assert_emf_rejected_at(&[emf_record(20, &[-1])], 96, 48);
    for record in [
        emf_record(20, &[13])[..8].to_vec(),
        [emf_record(20, &[13]).as_slice(), &[0, 0, 0, 0]].concat(),
    ] {
        assert_emf_rejected_at(&[record], 96, 48);
    }
    for record in [wmf_record(0x0104, &[]), wmf_record(0x0104, &[13, 0])] {
        assert_wmf_rejected(&[record]);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_and_wmf_rop2_modes_render_deterministically_in_private_memory() {
    for (mode, expected) in [
        (1u32, [0, 0, 0, 255]),
        (4, [0, 255, 255, 255]),
        (11, [0, 0, 0, 0]),
        (13, [255, 0, 0, 255]),
        (16, [255, 255, 255, 255]),
    ] {
        for (format, encoded) in [
            ("WMF", wmf_red_outline_with_rop2(mode as u16)),
            ("EMF", emf_red_outline_with_rop2(mode)),
        ] {
            let pixels = decode_rgba(&encoded);
            if mode == 11 {
                assert!(
                    pixels.pixels().all(|pixel| pixel.0[3] == 0),
                    "{format} R2_NOP must make no visible changes"
                );
            } else {
                let count = pixels.pixels().filter(|pixel| pixel.0 == expected).count();
                assert!(
                    count > 50,
                    "{format} R2 mode {mode} must contain opaque pixels {expected:?}, got {count}"
                );
            }
        }
    }
}

#[test]
fn wmf_embedded_dib_transfers_admit_packed_24_bit_src_copy_variants() {
    for stretch in [false, true] {
        for height in [2, -2] {
            for image_size in [0, 24] {
                let record = wmf_dib_record(stretch, &wmf_dib_24(3, height, image_size));
                assert_wmf_placeable(std::slice::from_ref(&record), 6);
                assert_wmf_framed(std::slice::from_ref(&record), 6);
            }
        }
    }

    let mut dib = wmf_dib_24(3, 2, 0);
    put32(&mut dib, 24, i32::MIN as u32);
    put32(&mut dib, 28, i32::MAX as u32);
    assert_wmf_work(std::slice::from_ref(&wmf_dib_record(false, &dib)), 6);

    for stretch in [false, true] {
        for coordinate in [i16::MIN, i16::MAX] {
            let mut record = wmf_dib_record(stretch, &wmf_dib_24(3, 2, 0));
            let (x, y) = if stretch { (26, 24) } else { (20, 18) };
            put16(&mut record, x, coordinate as u16);
            put16(&mut record, y, coordinate as u16);
            assert_wmf_work(std::slice::from_ref(&record), 6);
        }
    }
}

#[test]
fn wmf_stretchdib_admits_signed_destination_mirrors() {
    for top_down in [false, true] {
        for image_size in [0u32, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            let full = wmf_dib_record(true, &dib);
            for (height, width) in [(4i16, 4i16), (4, -4), (-4, 4), (-4, -4)] {
                let mut mirrored = full.clone();
                put16(&mut mirrored, 20, height as u16);
                put16(&mut mirrored, 22, width as u16);
                assert_wmf_work(std::slice::from_ref(&mirrored), 16);
            }
            let crop = wmf_dib_crop_record(true, &dib, [1, 1, 2, 2], [10, 10, 2, 2]);
            for (height, width) in [(2i16, 2i16), (2, -2), (-2, 2), (-2, -2)] {
                let mut mirrored = crop.clone();
                put16(&mut mirrored, 20, height as u16);
                put16(&mut mirrored, 22, width as u16);
                assert_wmf_work(std::slice::from_ref(&mirrored), 16);
            }
        }
    }
}

#[test]
fn wmf_dib_crops_admit_bounded_1_to_1_source_rectangles() {
    for stretch in [false, true] {
        for top_down in [false, true] {
            for image_size in [0, 48] {
                let dib = dib_crop_pattern(top_down, image_size);
                for (x, y, width, height) in [
                    (0, 0, 4, 4),
                    (1, 1, 2, 2),
                    (1, 0, 3, 1),
                    (0, 1, 1, 3),
                    (0, 2, 4, 2),
                    (3, 3, 1, 1),
                ] {
                    let record = wmf_dib_crop_record(
                        stretch,
                        &dib,
                        [x, y, width, height],
                        [8, 10, width, height],
                    );
                    assert_wmf_placeable(std::slice::from_ref(&record), 16);
                    assert_wmf_framed(std::slice::from_ref(&record), 16);
                }
            }
        }
    }

    for stretch in [false, true] {
        for coordinate in [i16::MIN, i16::MAX] {
            let mut record =
                wmf_dib_crop_record(stretch, &wmf_dib_24(4, 4, 0), [1, 1, 2, 2], [8, 10, 2, 2]);
            let (x, y) = if stretch { (26, 24) } else { (20, 18) };
            put16(&mut record, x, coordinate as u16);
            put16(&mut record, y, coordinate as u16);
            assert_wmf_work(std::slice::from_ref(&record), 16);
        }
    }
}

#[test]
fn wmf_dib_crops_reject_out_of_bounds_or_scaled_rectangles() {
    let dib = dib_crop_pattern(false, 0);
    for stretch in [false, true] {
        let base = wmf_dib_crop_record(stretch, &dib, [1, 1, 2, 2], [8, 10, 2, 2]);
        let mut invalid = vec![mutated32(&base, 6, 0x0066_0046)];

        let (source_x, source_y, source_width, source_height) = if stretch {
            (18, 16, 14, 12)
        } else {
            (12, 10, 16, 14)
        };
        for offset in [source_x, source_y] {
            extend16(
                &mut invalid,
                &base,
                &[-1i16, 3, i16::MIN, i16::MAX].map(|value| (offset, value as u16)),
            );
        }
        for offset in [source_width, source_height] {
            extend16(
                &mut invalid,
                &base,
                &[0i16, -1, 4, i16::MIN, i16::MAX].map(|value| (offset, value as u16)),
            );
        }
        for source in [
            [2, 1, 3, 2],
            [1, 2, 2, 3],
            [4, 0, 1, 1],
            [0, 4, 1, 1],
            [1, 1, 0, 1],
            [1, 1, 1, 0],
        ] {
            invalid.push(wmf_dib_crop_record(
                stretch,
                &dib,
                source,
                [8, 10, source[2], source[3]],
            ));
        }

        if stretch {
            invalid.push(mutated16(&base, 10, 1));
            for (offset, values) in [
                (22usize, &[0i16, -1, 1, 3, 4, i16::MIN, i16::MAX][..]),
                (20usize, &[0i16, -1, 1, 3, 4, i16::MIN, i16::MAX][..]),
            ] {
                for &value in values {
                    invalid.push(mutated16(&base, offset, value as u16));
                }
            }
            for destination in [
                [8, 10, 3, 2],
                [8, 10, 1, 2],
                [8, 10, 2, 3],
                [8, 10, 2, 1],
                [8, 10, 4, 4],
                [8, 10, 0, 0],
            ] {
                invalid.push(wmf_dib_crop_record(true, &dib, [1, 1, 2, 2], destination));
            }
        }

        assert_wmf_invalid_in(&invalid, 96, 48, &format!("stretch={stretch}"));
    }
}

#[test]
fn wmf_dib_crops_keep_full_dib_work_and_limits() {
    for stretch in [false, true] {
        let cropped = wmf_dib_crop_record(
            stretch,
            &wmf_dib_24(256, 128, 0),
            [255, 127, 1, 1],
            [8, 10, 1, 1],
        );
        assert_wmf_work_at(std::slice::from_ref(&cropped), 1, 1, 32768);
        assert_wmf_rejected_at(&[cropped.clone(), cropped], 1, 1);

        let repeated = wmf_dib_crop_record(
            stretch,
            &wmf_dib_24(200, 100, 0),
            [199, 99, 1, 1],
            [8, 10, 1, 1],
        );
        assert_wmf_work_at(std::slice::from_ref(&repeated), 1, 1, 20000);
        assert_wmf_rejected_at(&[repeated.clone(), repeated], 1, 1);

        let balanced = wmf_dib_crop_record(
            stretch,
            &wmf_dib_24(256, 8, 0),
            [255, 7, 1, 1],
            [8, 10, 1, 1],
        );
        assert_wmf_work_at(std::slice::from_ref(&balanced), 128, 256, 2048);
        assert_wmf_rejected_at(&[balanced], 129, 256);
    }
}

#[test]
fn wmf_embedded_dib_transfers_reject_noncanonical_formats_operations_and_sizes() {
    for stretch in [false, true] {
        let dib = wmf_dib_24(3, 2, 0);
        let base = wmf_dib_record(stretch, &dib);
        let dib_at = if stretch { 28 } else { 22 };
        let mut invalid = vec![
            mutated32(&base, 6, 0x0066_0046),
            mutated16(&base, 4, if stretch { 0x0c43 } else { 0x0840 }),
        ];

        let (source_y, source_x) = if stretch { (16, 18) } else { (10, 12) };
        invalid.push(mutated16(&base, source_y, 1));
        invalid.push(mutated16(&base, source_x, 1));

        let dimensions_at: &[usize] = if stretch {
            &[12, 14, 20, 22]
        } else {
            &[14, 16]
        };
        for offset in dimensions_at {
            extend16(
                &mut invalid,
                &base,
                &[0i16, -1, 4].map(|value| (*offset, value as u16)),
            );
        }
        if stretch {
            extend16(
                &mut invalid,
                &base,
                &[(20, -3i16 as u16), (22, -2i16 as u16)],
            );
            invalid.push(mutated16(&base, 10, 1));
        }

        extend32(
            &mut invalid,
            &base,
            &[
                (dib_at, 41),
                (dib_at + 4, 0),
                (dib_at + 4, (-1i32) as u32),
                (dib_at + 8, 0),
                (dib_at + 16, 1),
                (dib_at + 20, 25),
            ],
        );
        extend16(&mut invalid, &base, &[(dib_at + 12, 2), (dib_at + 14, 32)]);
        for offset in [32usize, 36] {
            invalid.push(mutated32(&base, dib_at + offset, 1));
        }

        invalid.push(wmf_dib_record(stretch, &dib[..dib.len() - 2]));
        invalid.push(wmf_dib_record(stretch, &[dib.as_slice(), &[0, 0]].concat()));
        let mut packed = dib[..40].to_vec();
        for row in 0..2 {
            let start = 40 + row * 12;
            packed.extend_from_slice(&dib[start..start + 9]);
        }
        invalid.push(wmf_dib_record(stretch, &packed));

        assert_wmf_invalid_in(&invalid, 96, 48, &format!("stretch={stretch}"));
    }
}

#[test]
fn wmf_embedded_dib_transfers_count_pixels_against_aggregate_and_joint_limits() {
    let maximum = wmf_dib_record(false, &wmf_dib_24(256, 128, 0));
    assert_wmf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
    assert_wmf_rejected(std::slice::from_ref(&wmf_dib_record(
        false,
        &wmf_dib_24(183, 180, 0),
    )));
    for (width, height) in [(4097, 1), (1, 4097)] {
        assert_wmf_rejected(std::slice::from_ref(&wmf_dib_record(
            false,
            &wmf_dib_24(width, height, 0),
        )));
    }

    let repeated = wmf_dib_record(true, &wmf_dib_24(200, 100, 0));
    assert_wmf_work_at(std::slice::from_ref(&repeated), 1, 1, 20000);
    assert_wmf_rejected(&[repeated.clone(), repeated]);

    let balanced = wmf_dib_record(false, &wmf_dib_24(256, 8, 0));
    assert_wmf_work_at(std::slice::from_ref(&balanced), 128, 256, 2048);
    assert_wmf_rejected_at(std::slice::from_ref(&balanced), 129, 256);
}

#[test]
fn ordinary_wmf_embedded_dib_transfers_require_a_stable_recorded_frame() {
    for stretch in [false, true] {
        let draw = wmf_dib_record(stretch, &wmf_dib_24(3, 2, 0));
        let unframed = wmf(std::slice::from_ref(&draw), 96, 48)[22..].to_vec();
        assert!(inspect(&unframed).is_err());
        assert_wmf_framed(std::slice::from_ref(&draw), 6);
        let moved = recorded_frame_wmf(
            &[draw.clone(), wmf_record(0x020b, &[1, 1]), draw],
            [0, 0, 96, 48],
        );
        assert!(inspect(&moved).is_err());
    }
}

#[cfg(windows)]
#[test]
fn real_wmf_embedded_dib_transfers_render_exact_opaque_pixels() {
    for stretch in [false, true] {
        for top_down in [false, true] {
            for image_size in [0, 24] {
                let record = wmf_dib_record(stretch, &wmf_dib_test_pattern(top_down, image_size));
                let encoded = wmf(std::slice::from_ref(&record), 96, 48);
                let pixels = decode_rgba(&encoded);
                assert_eq!(pixels.dimensions(), (96, 48));
                assert_dib_test_pixels(
                    &pixels,
                    &format!("stretch={stretch} top_down={top_down} image_size={image_size}"),
                );
                let ordinary = recorded_frame_wmf(&[record], [0, 0, 96, 48]);
                assert_eq!(decode_rgba(&ordinary), pixels);
            }
        }
    }

    for top_down in [false, true] {
        let dib = wmf_dib_test_pattern(top_down, 0);
        let record = mutated16(
            &mutated16(
                &mutated16(&mutated16(&wmf_dib_record(true, &dib), 26, 10), 24, 10),
                22,
                (-3i16) as u16,
            ),
            20,
            (-2i16) as u16,
        );
        let pixels = decode_wmf_rgba(&[record], 96, 48);
        for (x, y, color) in [
            (10, 10, [255, 0, 0, 255]),
            (9, 10, [0, 255, 0, 255]),
            (8, 10, [0, 0, 255, 255]),
            (10, 9, [255, 255, 0, 255]),
            (9, 9, [255, 0, 255, 255]),
            (8, 9, [0, 255, 255, 255]),
            (11, 10, [0, 0, 0, 0]),
            (7, 10, [0, 0, 0, 0]),
            (10, 11, [0, 0, 0, 0]),
            (10, 8, [0, 0, 0, 0]),
        ] {
            assert_eq!(
                pixels.get_pixel(x, y).0,
                color,
                "mirrored top_down={top_down} at ({x}, {y})"
            );
        }
    }

    let record = wmf_dib_record(false, &wmf_dib_test_pattern(false, 0));
    let clipped = wmf(
        &[
            wmf_record(0x0103, &[8]),
            wmf_record(0x020c, &[48, 96]),
            wmf_record(0x020e, &[48, 96]),
            wmf_record(0x0416, &[11, 9, 10, 8]),
            record,
        ],
        96,
        48,
    );
    let pixels = decode_rgba(&clipped);
    assert_eq!(pixels.get_pixel(8, 10).0, [255, 0, 0, 255]);
    assert_transparent_pixels(&pixels, &[(7, 10), (8, 9), (9, 10), (8, 11)]);
}

#[cfg(windows)]
#[test]
fn real_wmf_dib_crops_render_exact_opaque_pixels() {
    for stretch in [false, true] {
        for top_down in [false, true] {
            for image_size in [0, 48] {
                let dib = dib_crop_pattern(top_down, image_size);
                let record = wmf_dib_crop_record(stretch, &dib, [1, 1, 2, 2], [8, 10, 2, 2]);
                let encoded = wmf(std::slice::from_ref(&record), 96, 48);
                let pixels = decode_rgba(&encoded);
                assert_eq!(pixels.dimensions(), (96, 48));
                let source_y_offset = usize::from(!stretch && top_down);
                for y in 0..2usize {
                    for x in 0..2usize {
                        assert_eq!(
                            pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                            dib_crop_color(x + 1, y + 1 + source_y_offset),
                            "stretch={stretch} top_down={top_down} image_size={image_size} at ({x}, {y})"
                        );
                    }
                }
                assert_transparent_pixels_in(
                    &pixels,
                    &[(7, 10), (10, 10), (8, 9), (8, 12)],
                    &format!("stretch={stretch} top_down={top_down} image_size={image_size}"),
                );
                let ordinary = recorded_frame_wmf(&[record], [0, 0, 96, 48]);
                assert_eq!(decode_rgba(&ordinary), pixels);

                let record = wmf_dib_crop_record(stretch, &dib, [0, 2, 3, 1], [8, 10, 3, 1]);
                let pixels = decode_wmf_rgba(&[record], 96, 48);
                let row_y = if stretch {
                    1
                } else {
                    2 + usize::from(top_down)
                };
                for x in 0..3usize {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10).0,
                        dib_crop_color(x, row_y),
                        "stretch={stretch} top_down={top_down} image_size={image_size} row crop at x={x}"
                    );
                }
                assert_eq!(pixels.get_pixel(8, 11).0, [0, 0, 0, 0]);
            }
        }
    }

    for top_down in [false, true] {
        let dib = dib_crop_pattern(top_down, 0);
        let record = wmf_dib_crop_record(true, &dib, [1, 1, 2, 2], [10, 10, -2, -2]);
        let pixels = decode_wmf_rgba(&[record], 96, 48);
        for y in 0..2usize {
            for x in 0..2usize {
                assert_eq!(
                    pixels.get_pixel(10 - x as u32, 10 - y as u32).0,
                    dib_crop_color(x + 1, y + 1),
                    "mirrored crop top_down={top_down} at ({x}, {y})"
                );
            }
        }
        assert_transparent_pixels(&pixels, &[(11, 10), (8, 10), (10, 11), (10, 8)]);
    }

    let record = wmf_dib_crop_record(
        true,
        &dib_crop_pattern(false, 0),
        [1, 1, 2, 2],
        [8, 10, 2, 2],
    );
    let clipped = wmf(
        &[
            wmf_record(0x0103, &[8]),
            wmf_record(0x020c, &[48, 96]),
            wmf_record(0x020e, &[48, 96]),
            wmf_record(0x0416, &[11, 9, 10, 8]),
            record,
        ],
        96,
        48,
    );
    let pixels = decode_rgba(&clipped);
    assert_eq!(pixels.get_pixel(8, 10).0, dib_crop_color(1, 1));
    assert_transparent_pixels(&pixels, &[(7, 10), (8, 9), (9, 10), (8, 11), (9, 11)]);
}

#[test]
fn emf_stretchdibits_admit_packed_24_bit_src_copy_variants() {
    for height in [2, -2] {
        for image_size in [0, 24] {
            let record = emf_stretchdibits_record(&wmf_dib_24(3, height, image_size));
            assert_emf_admitted(std::slice::from_ref(&record), 6);
        }
    }

    let mut dib = wmf_dib_24(3, 2, 0);
    put32(&mut dib, 24, i32::MIN as u32);
    put32(&mut dib, 28, i32::MAX as u32);
    assert_emf_work(std::slice::from_ref(&emf_stretchdibits_record(&dib)), 6);

    let record = mutated_many32(
        &emf_stretchdibits_record(&wmf_dib_24(3, 2, 0)),
        &[
            (8, 999_997),
            (12, 999_998),
            (16, 999_999),
            (20, 999_999),
            (24, 999_997),
            (28, 999_998),
        ],
    );
    assert_emf_work(std::slice::from_ref(&record), 6);
}

#[test]
fn emf_stretchdibits_admit_paletted_and_direct_color_crops() {
    for bits in [4u16, 8] {
        let pixel_bytes = (4 * usize::from(bits)).div_ceil(32) * 4 * 4;
        for top_down in [false, true] {
            for full_palette in [false, true] {
                for image_size in [0, pixel_bytes as u32] {
                    let (_, dib) =
                        indexed_pattern_fixture(bits, 4, top_down, image_size, full_palette);
                    for (x, y, width, height) in [(0, 0, 4, 4), (1, 1, 2, 2), (3, 1, 1, 1)] {
                        let record = emf_stretchdibits_crop_record(
                            &dib, x, y, width, height, 8, 10, width, height,
                        );
                        assert_emf_admitted(std::slice::from_ref(&record), 16);
                    }
                }
            }
        }
    }

    for top_down in [false, true] {
        let signed_height = if top_down { -4 } else { 4 };
        for image_size in [0, 48] {
            let dib = wmf_dib_24(4, signed_height, image_size);
            let record = emf_stretchdibits_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
            assert_emf_admitted(std::slice::from_ref(&record), 16);
        }

        for image_size in [0, 64] {
            let mut dib = wmf_dib_direct(4, signed_height, 32, image_size);
            for row in 0..4 {
                for x in 0..4 {
                    dib[40 + row * 16 + x * 4 + 3] = 0x80;
                }
            }
            for (x, y, width, height) in [(0, 0, 4, 4), (1, 1, 2, 2), (3, 1, 1, 1)] {
                let record =
                    emf_stretchdibits_crop_record(&dib, x, y, width, height, 8, 10, width, height);
                assert_emf_admitted(std::slice::from_ref(&record), 16);
            }
        }
    }
}

#[test]
fn emf_stretchdibits_reject_monochrome_and_16_bit_sources() {
    for top_down in [false, true] {
        let (_, mono) = indexed_pattern_fixture(1, 4, top_down, 0, false);
        assert_emf_rejected(&[emf_stretchdibits_crop_record(
            &mono, 1, 1, 2, 2, 8, 10, 2, 2,
        )]);

        let signed_height = if top_down { -4 } else { 4 };
        let dib = wmf_dib_direct(4, signed_height, 16, 0);
        assert_emf_rejected(&[emf_stretchdibits_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2)]);
    }
}

#[test]
fn emf_stretchdibits_reject_noncanonical_palettes_and_missing_palette_bytes() {
    let mut invalid = Vec::new();
    for bits in [4u16, 8] {
        let palette_bytes = match bits {
            4 => 64,
            8 => 1024,
            _ => unreachable!(),
        };
        let cb_bmi = 40 + palette_bytes;
        let pixel_bytes = (4 * usize::from(bits)).div_ceil(32) * 4 * 4;
        let (_, dib) = indexed_pattern_fixture(bits, 4, false, 0, false);
        let base = emf_stretchdibits_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);

        extend32(
            &mut invalid,
            &base,
            &[
                (52, 40),
                (52, cb_bmi as u32 + 4),
                (56, 80u32 + cb_bmi as u32 - 4),
                (56, 80u32 + cb_bmi as u32 + 4),
                (60, pixel_bytes as u32 - 1),
                (60, pixel_bytes as u32 + 1),
                (64, 1),
            ],
        );

        let insert_at = 80 + cb_bmi;
        let mut extra_palette = base[..insert_at].to_vec();
        extra_palette.extend_from_slice(&[0, 0, 0, 0]);
        extra_palette.extend_from_slice(&base[insert_at..]);
        let length = extra_palette.len() as u32;
        put32(&mut extra_palette, 4, length);
        put32(&mut extra_palette, 52, cb_bmi as u32 + 4);
        put32(&mut extra_palette, 56, 80u32 + cb_bmi as u32 + 4);
        invalid.push(extra_palette);

        invalid.push(mutated32(&base, 120, 0x0100_0000));
        extend32(&mut invalid, &base, &[(100, 1), (112, 1), (116, 1)]);
        extend16(&mut invalid, &base, &[(92, 2), (96, 1)]);

        let missing = 80 + cb_bmi - 4;
        let mut missing_palette = base.clone();
        missing_palette.drain(missing..missing + 4).for_each(drop);
        let length = missing_palette.len() as u32;
        put32(&mut missing_palette, 4, length);
        invalid.push(missing_palette);
    }

    let direct = wmf_dib_direct(4, 4, 32, 0);
    let base = emf_stretchdibits_crop_record(&direct, 1, 1, 2, 2, 8, 10, 2, 2);
    extend32(
        &mut invalid,
        &base,
        &[(52, 44), (56, 124), (60, 63), (96, 1), (112, 1), (116, 1)],
    );

    assert_emf_rejected(&invalid);
}

#[test]
fn emf_stretchdibits_reject_noncanonical_layouts_operations_and_sizes() {
    let dib = wmf_dib_24(3, 2, 0);
    let base = emf_stretchdibits_record(&dib);
    let mut invalid = Vec::new();

    for offset in [8usize, 12, 16, 20, 24, 28] {
        extend32(
            &mut invalid,
            &base,
            &[-1_000_001i32, 1_000_001].map(|value| (offset, value as u32)),
        );
    }
    extend32(
        &mut invalid,
        &base,
        &[32usize, 36].map(|offset| (offset, 1)),
    );
    extend32(
        &mut invalid,
        &base,
        &[
            (48, 84),
            (48, 79),
            (52, 44),
            (56, 124),
            (56, 116),
            (60, 25),
            (64, 1),
            (68, 0x0066_0046),
        ],
    );
    for offset in [40usize, 44, 72, 76] {
        extend32(
            &mut invalid,
            &base,
            &[0i32, -1, 4].map(|value| (offset, value as u32)),
        );
    }
    extend32(
        &mut invalid,
        &base,
        &[
            (80, 41),
            (84, 0),
            (84, u32::MAX),
            (88, 0),
            (96, 1),
            (100, 25),
            (112, 1),
            (116, 1),
        ],
    );
    extend16(&mut invalid, &base, &[(92, 2), (94, 2), (94, 12), (94, 48)]);

    let mut truncated = base[..116].to_vec();
    put32(&mut truncated, 4, 116);
    invalid.push(truncated);
    invalid.push(mutated32(
        &emf_stretchdibits_record(&dib[..dib.len() - 4]),
        60,
        24,
    ));
    invalid.push(mutated32(
        &emf_stretchdibits_record(&[dib.as_slice(), &[0, 0, 0, 0]].concat()),
        60,
        24,
    ));
    let mut packed = dib[..40].to_vec();
    for row in 0..2 {
        let start = 40 + row * 12;
        packed.extend_from_slice(&dib[start..start + 9]);
    }
    packed.extend_from_slice(&[0, 0]);
    invalid.push(emf_stretchdibits_record(&packed));

    assert_emf_rejected(&invalid);
    assert_emf_rejected(&[
        path_record(59),
        emf_stretchdibits_record(&dib),
        path_record(60),
    ]);
}

#[test]
fn emf_stretchdibits_count_pixels_against_aggregate_and_joint_limits() {
    assert_emf_dib_common_work_limits(emf_stretchdibits_record);

    for bits in [4u16, 8] {
        let palette = indexed_pattern_palette(bits);
        let dib = indexed_pattern_dib(256, 128, bits, &palette, 0, 0);
        let cropped = emf_stretchdibits_crop_record(&dib, 255, 127, 1, 1, 8, 10, 1, 1);
        assert_emf_work_at(std::slice::from_ref(&cropped), 1, 1, 32768);
        assert_emf_rejected_at(&[cropped.clone(), cropped], 1, 1);
    }

    let direct = wmf_dib_direct(256, 128, 32, 0);
    let cropped = emf_stretchdibits_crop_record(&direct, 255, 127, 1, 1, 8, 10, 1, 1);
    assert_emf_work_at(std::slice::from_ref(&cropped), 1, 1, 32768);
    assert_emf_rejected_at(&[cropped.clone(), cropped], 1, 1);
}

#[cfg(windows)]
#[test]
fn real_emf_stretchdibits_render_exact_opaque_pixels() {
    for top_down in [false, true] {
        for image_size in [0, 24] {
            let record = emf_stretchdibits_record(&wmf_dib_test_pattern(top_down, image_size));
            let pixels = decode_emf_rgba(&[record], 97, 49);
            assert_eq!(pixels.dimensions(), (98, 50));
            assert_dib_test_pixels(
                &pixels,
                &format!("top_down={top_down} image_size={image_size}"),
            );
        }
    }

    let record = emf_stretchdibits_record(&wmf_dib_test_pattern(false, 0));
    let clipped = emf(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    let pixels = decode_rgba(&clipped);
    assert_eq!(pixels.get_pixel(8, 10).0, [255, 0, 0, 255]);
    assert_transparent_pixels(&pixels, &[(7, 10), (8, 9), (9, 10), (8, 11)]);
}

#[test]
fn emf_setdibits_admit_bounded_scan_bands_and_horizontal_crops() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            for (source_x, width) in [(0, 4), (1, 3), (1, 2), (3, 1)] {
                for height in 1..=4 {
                    let record = emf_setdibits_crop_record(&dib, source_x, width, height, 8, 10);
                    let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                    assert_eq!(admitted.kind, Kind::Emf);
                    assert_eq!(admitted.primitive_work, 16);
                }
            }
        }
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_setdibits_crop_record(&dib, 3, 1, 2, -1_000_000, 999_999);
    assert_emf_work(&[record], 16);
}

#[test]
fn emf_setdibits_admit_paletted_and_direct_color_bands() {
    for bits in [1u16, 4, 8] {
        for top_down in [false, true] {
            for full_palette in [false, true] {
                for image_size in [0, 16] {
                    let (_, dib) =
                        indexed_pattern_fixture(bits, 4, top_down, image_size, full_palette);
                    let record = emf_setdibits_crop_record(&dib, 1, 2, 2, 8, 10);
                    let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                    assert_eq!(admitted.kind, Kind::Emf);
                    assert_eq!(admitted.primitive_work, 16);
                }
            }
        }
    }

    for bits in [16u16, 32] {
        let stride = (4 * usize::from(bits)).div_ceil(32) * 4;
        let pixel_bytes = (stride * 4) as u32;
        for height in [4i32, -4] {
            for image_size in [0, pixel_bytes] {
                let dib = wmf_dib_direct(4, height, bits, image_size);
                let record = emf_setdibits_crop_record(&dib, 3, 1, 2, -1_000_000, 999_999);
                let admitted = inspect(&emf(&[record], 97, 49)).unwrap();
                assert_eq!(admitted.kind, Kind::Emf);
                assert_eq!(admitted.primitive_work, 16);
            }
        }
    }
}

#[test]
fn emf_setdibits_admit_complete_packed_24_bit_sources() {
    for height in [2, -2] {
        for image_size in [0, 24] {
            let record = emf_setdibits_record(&wmf_dib_24(3, height, image_size));
            let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
            assert_eq!(admitted.kind, Kind::Emf);
            assert_eq!(admitted.primitive_work, 6);
        }
    }

    let mut dib = wmf_dib_24(3, 2, 0);
    put32(&mut dib, 24, i32::MIN as u32);
    put32(&mut dib, 28, i32::MAX as u32);
    let record = emf_setdibits_record(&dib);
    assert_emf_work(&[record], 6);

    let mut record = emf_setdibits_record(&wmf_dib_24(3, 2, 0));
    for (offset, value) in [
        (8usize, 999_997u32),
        (12, 999_998),
        (16, 999_999),
        (20, 999_999),
        (24, 999_997),
        (28, 999_998),
    ] {
        put32(&mut record, offset, value);
    }
    assert_emf_work(&[record], 6);
}

#[test]
fn emf_setdibits_reject_partial_noncanonical_and_oversized_sources() {
    let dib = wmf_dib_24(3, 2, 0);
    let base = emf_setdibits_record(&dib);
    let mut invalid = Vec::new();

    extend32_grid_i32(
        &mut invalid,
        &base,
        &[8usize, 12, 16, 20],
        &[-1_000_001i32, 1_000_001],
    );
    extend32_grid_i32(
        &mut invalid,
        &base,
        &[24usize, 28],
        &[-1_000_001i32, 1_000_001],
    );
    extend32(
        &mut invalid,
        &base,
        &[32usize, 36].map(|offset| (offset, 1)),
    );
    extend32_grid_i32(&mut invalid, &base, &[40usize, 44], &[0i32, -1, 4]);
    extend32(
        &mut invalid,
        &base,
        &[
            (48usize, 80u32),
            (48, 72),
            (52, 44),
            (56, 120),
            (56, 112),
            (60, 25),
            (64, 1),
            (68, 1),
            (72, 0),
            (72, 1),
            (72, 3),
        ],
    );

    for (offset, value) in [
        (0usize, 41u32),
        (4, 0),
        (4, u32::MAX),
        (8, 0),
        (16, 1),
        (20, 25),
        (32, 1),
        (36, 1),
    ] {
        invalid.push(mutated32(&base, 76 + offset, value));
    }
    for (offset, value) in [(12usize, 2u16), (14, 2), (14, 12), (14, 48)] {
        invalid.push(mutated16(&base, 76 + offset, value));
    }

    let mut truncated = base[..112].to_vec();
    put32(&mut truncated, 4, 112);
    invalid.push(truncated);
    let mut truncated = emf_setdibits_record(&dib[..dib.len() - 4]);
    put32(&mut truncated, 60, 24);
    invalid.push(truncated);
    let mut trailing = emf_setdibits_record(&[dib.as_slice(), &[0, 0, 0, 0]].concat());
    put32(&mut trailing, 60, 24);
    invalid.push(trailing);
    let mut packed = dib[..40].to_vec();
    for row in 0..2 {
        let start = 40 + row * 12;
        packed.extend_from_slice(&dib[start..start + 9]);
    }
    packed.extend_from_slice(&[0, 0]);
    invalid.push(emf_setdibits_record(&packed));

    assert_emf_invalid(&invalid, 97, 49);
    assert_emf_rejected(&[path_record(59), emf_setdibits_record(&dib), path_record(60)]);
}

#[test]
fn emf_setdibits_reject_out_of_bounds_or_mismatched_scan_bands() {
    let dib = dib_crop_pattern(false, 0);
    let base = emf_setdibits_crop_record(&dib, 1, 2, 2, 8, 10);
    let mut invalid = Vec::new();

    extend32_i32(
        &mut invalid,
        &base,
        &[
            (32usize, -1i32),
            (32, 3),
            (32, i32::MIN),
            (32, i32::MAX),
            (36, -1),
            (36, 1),
            (40, -1),
            (40, 0),
            (40, 4),
            (40, i32::MAX),
            (44, -1),
            (44, 0),
            (44, 5),
            (44, i32::MAX),
            (68, 1),
            (68, i32::MAX),
            (72, 0),
            (72, 1),
            (72, 3),
        ],
    );

    for (source_x, width, height) in [
        (-1, 1, 1),
        (0, 0, 1),
        (0, 1, 0),
        (0, 5, 1),
        (0, 1, 5),
        (3, 2, 1),
    ] {
        invalid.push(emf_setdibits_crop_record(
            &dib, source_x, width, height, 8, 10,
        ));
    }

    assert_emf_invalid(&invalid, 97, 49);
}

#[test]
fn emf_setdibits_reject_noncanonical_palettes_and_missing_palette_bytes() {
    let mut invalid = Vec::new();
    for bits in [1u16, 4, 8] {
        let palette_bytes = match bits {
            1 => 8,
            4 => 64,
            8 => 1024,
            _ => unreachable!(),
        };
        let cb_bmi = 40usize + palette_bytes;
        let (_, dib) = indexed_pattern_fixture(bits, 4, false, 0, false);
        let base = emf_setdibits_crop_record(&dib, 1, 2, 2, 8, 10);

        extend32(
            &mut invalid,
            &base,
            &[
                (52usize, 40u32),
                (52, cb_bmi as u32 + 4),
                (56, 76u32 + cb_bmi as u32 - 4),
                (56, 76u32 + cb_bmi as u32 + 4),
                (60, 15),
                (60, 17),
                (64, 1),
            ],
        );

        let insert_at = 76 + cb_bmi;
        let mut extra_palette = base[..insert_at].to_vec();
        extra_palette.extend_from_slice(&[0, 0, 0, 0]);
        extra_palette.extend_from_slice(&base[insert_at..]);
        let length = extra_palette.len() as u32;
        put32(&mut extra_palette, 4, length);
        put32(&mut extra_palette, 52, cb_bmi as u32 + 4);
        put32(&mut extra_palette, 56, 76u32 + cb_bmi as u32 + 4);
        invalid.push(extra_palette);

        invalid.push(mutated32(&base, 76 + 40, 0x0100_0000));

        for (offset, value) in [(32usize, 1u32), (36, 1), (20, 1)] {
            invalid.push(mutated32(&base, 76 + offset, value));
        }

        let mut missing_palette = dib[..40 + palette_bytes - 4].to_vec();
        missing_palette.extend_from_slice(&dib[40 + palette_bytes..]);
        invalid.push(emf_setdibits_crop_record(&missing_palette, 1, 2, 2, 8, 10));
    }

    assert_emf_invalid(&invalid, 97, 49);
}

#[test]
fn emf_setdibits_count_pixels_against_aggregate_and_joint_limits() {
    let maximum = emf_setdibits_record(&wmf_dib_24(256, 128, 0));
    assert_emf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
    let over = emf_setdibits_record(&wmf_dib_24(183, 180, 0));
    assert_emf_rejected_at(&[over], 1, 1);
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = emf_setdibits_record(&wmf_dib_24(width, height, 0));
        assert_emf_rejected_at(&[oversized], 1, 1);
    }

    let repeated = emf_setdibits_record(&wmf_dib_24(200, 100, 0));
    assert_emf_work_at(std::slice::from_ref(&repeated), 1, 1, 20000);
    assert_emf_rejected_at(&[repeated.clone(), repeated], 1, 1);

    let balanced = emf_setdibits_record(&wmf_dib_24(256, 8, 0));
    assert_emf_work_at(std::slice::from_ref(&balanced), 128, 256, 2048);
    assert_emf_rejected_at(&[balanced], 129, 256);
}

#[test]
fn emf_setdibits_cropping_keeps_full_dib_work_and_limits() {
    let cropped = emf_setdibits_crop_record(&wmf_dib_24(256, 128, 0), 255, 1, 1, 8, 10);
    assert_emf_work_at(std::slice::from_ref(&cropped), 1, 1, 32768);
    assert_emf_rejected_at(&[cropped.clone(), cropped], 1, 1);

    let oversized = emf_setdibits_crop_record(&wmf_dib_24(4097, 1, 0), 4096, 1, 1, 8, 10);
    assert_emf_rejected_at(&[oversized], 1, 1);

    let repeated = emf_setdibits_crop_record(&wmf_dib_24(200, 100, 0), 199, 1, 1, 8, 10);
    assert_emf_work_at(std::slice::from_ref(&repeated), 1, 1, 20000);
    assert_emf_rejected_at(&[repeated.clone(), repeated], 1, 1);

    let balanced = emf_setdibits_crop_record(&wmf_dib_24(256, 8, 0), 255, 1, 1, 8, 10);
    assert_emf_work_at(std::slice::from_ref(&balanced), 128, 256, 2048);
    assert_emf_rejected_at(&[balanced], 129, 256);

    for bits in [1u16, 4, 8] {
        let palette = indexed_pattern_palette(bits);
        let dib = indexed_pattern_dib(256, 128, bits, &palette, 0, 0);
        let cropped = emf_setdibits_crop_record(&dib, 255, 1, 1, 8, 10);
        assert_emf_work_at(std::slice::from_ref(&cropped), 1, 1, 32768);
        assert_emf_rejected_at(&[cropped.clone(), cropped], 1, 1);
    }
    for bits in [16u16, 32] {
        let dib = wmf_dib_direct(256, 128, bits, 0);
        let cropped = emf_setdibits_crop_record(&dib, 255, 1, 1, 8, 10);
        assert_emf_work_at(std::slice::from_ref(&cropped), 1, 1, 32768);
        assert_emf_rejected_at(&[cropped.clone(), cropped], 1, 1);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_setdibits_render_exact_opaque_pixels() {
    let expected = [
        (8, 10, [255, 0, 0, 255]),
        (9, 10, [0, 255, 0, 255]),
        (10, 10, [0, 0, 255, 255]),
        (8, 11, [255, 255, 0, 255]),
        (9, 11, [255, 0, 255, 255]),
        (10, 11, [0, 255, 255, 255]),
        (7, 10, [0, 0, 0, 0]),
        (11, 10, [0, 0, 0, 0]),
        (8, 9, [0, 0, 0, 0]),
        (8, 12, [0, 0, 0, 0]),
    ];
    for top_down in [false, true] {
        for image_size in [0, 24] {
            let record = emf_setdibits_record(&wmf_dib_test_pattern(top_down, image_size));
            let pixels = decode_emf_rgba(&[record], 97, 49);
            assert_eq!(pixels.dimensions(), (98, 50));
            for (x, y, color) in expected {
                assert_eq!(
                    pixels.get_pixel(x, y).0,
                    color,
                    "top_down={top_down} image_size={image_size} at ({x}, {y})"
                );
            }
        }
    }

    let record = emf_setdibits_record(&wmf_dib_test_pattern(false, 0));
    let clipped = emf(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    let pixels = decode_rgba(&clipped);
    assert_eq!(pixels.get_pixel(8, 10).0, [255, 0, 0, 255]);
    assert_transparent_pixels(&pixels, &[(7, 10), (8, 9), (9, 10), (8, 11)]);
}

#[cfg(windows)]
#[test]
fn real_emf_setdibits_render_bounded_bands_and_horizontal_crops() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            for height in 1..=4usize {
                for (source_x, width) in [(0usize, 4usize), (1, 3), (1, 2), (3, 1)] {
                    let record = emf_setdibits_crop_record(
                        &dib,
                        source_x as i32,
                        width as i32,
                        height as i32,
                        8,
                        10,
                    );
                    let pixels = decode_emf_rgba(std::slice::from_ref(&record), 97, 49);
                    assert_eq!(pixels.dimensions(), (98, 50));
                    let source_y = if top_down { 0 } else { 4 - height };
                    for y in 0..height {
                        for x in 0..width {
                            assert_eq!(
                                pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                                dib_crop_color(source_x + x, source_y + y),
                                "top_down={top_down} image_size={image_size} height={height} source_x={source_x} width={width} at ({x}, {y})"
                            );
                        }
                    }
                    assert_transparent_pixels_in(
                        &pixels,
                        &[(7, 10),
                        (8 + width as u32, 10),
                        (8, 9),
                        (8, 10 + height as u32),],
                        &format!("top_down={top_down} image_size={image_size} height={height} source_x={source_x} width={width}"),
                    );
                }
            }
        }
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_setdibits_crop_record(&dib, 1, 2, 2, 8, 10);
    let clipped = emf(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    let pixels = decode_rgba(&clipped);
    assert_eq!(pixels.get_pixel(8, 10).0, dib_crop_color(1, 2));
    assert_transparent_pixels(&pixels, &[(7, 10), (8, 9), (9, 10), (8, 11)]);
}

#[cfg(windows)]
#[test]
fn real_emf_setdibits_render_paletted_and_direct_color_bands() {
    for bits in [1u16, 4, 8] {
        for top_down in [false, true] {
            for full_palette in [false, true] {
                for image_size in [0, 16] {
                    let (palette, dib) =
                        indexed_pattern_fixture(bits, 4, top_down, image_size, full_palette);
                    let record = emf_setdibits_crop_record(&dib, 1, 2, 2, 8, 10);
                    let pixels = decode_emf_rgba(std::slice::from_ref(&record), 97, 49);
                    assert_eq!(pixels.dimensions(), (98, 50));
                    let source_y = if top_down { 0 } else { 2 };
                    assert_wmf_indexed_dib_pixels(
                        &pixels, &palette, bits, 1, source_y, 2, 2, 8, 10,
                    );
                    assert_transparent_pixels_in(
                        &pixels,
                        &[(7, 10), (10, 10), (8, 9), (8, 12)],
                        &format!("bits={bits} top_down={top_down} full_palette={full_palette} image_size={image_size}"),
                    );
                }
            }

            let (palette, dib) = indexed_pattern_fixture(bits, 4, top_down, 0, false);
            for (source_x, width, height) in [(0, 4, 1), (1, 3, 3), (3, 1, 4)] {
                let record = emf_setdibits_crop_record(&dib, source_x, width, height, 8, 10);
                let pixels = decode_emf_rgba(std::slice::from_ref(&record), 97, 49);
                let source_y = if top_down { 0 } else { 4 - height };
                assert_wmf_indexed_dib_pixels(
                    &pixels,
                    &palette,
                    bits,
                    source_x as usize,
                    source_y as usize,
                    width as usize,
                    height as usize,
                    8,
                    10,
                );
                assert_transparent_pixels_in(
                    &pixels,
                    &[(7, 10),
                    (8 + width as u32, 10),
                    (8, 9),
                    (8, 10 + height as u32),],
                    &format!("bits={bits} top_down={top_down} source_x={source_x} width={width} height={height}"),
                );
            }
        }
    }

    for bits in [16u16, 32] {
        for top_down in [false, true] {
            let mut dib = wmf_dib_direct_crop_pattern(bits, top_down, 0);
            if bits == 32 {
                for row in 0..4 {
                    for x in 0..4 {
                        dib[40 + row * 16 + x * 4 + 3] = 0x80;
                    }
                }
            }
            for height in 1..=4 {
                for (source_x, width) in [(0, 4), (1, 2), (3, 1)] {
                    let record = emf_setdibits_crop_record(&dib, source_x, width, height, 8, 10);
                    let pixels = decode_emf_rgba(std::slice::from_ref(&record), 97, 49);
                    let source_y = if top_down { 0 } else { 4 - height };
                    for y in 0..height as usize {
                        for x in 0..width as usize {
                            let color =
                                dib_crop_color(source_x as usize + x, source_y as usize + y);
                            let expected = if bits == 16 {
                                direct_color_16(color)
                            } else {
                                color
                            };
                            assert_eq!(
                                pixels
                                    .get_pixel(8 + x as u32, 10 + y as u32)
                                    .0,
                                expected,
                                "bits={bits} top_down={top_down} height={height} source_x={source_x} width={width} at ({x}, {y})"
                            );
                        }
                    }
                    assert_transparent_pixels_in(
                        &pixels,
                        &[(7, 10),
                        (8 + width as u32, 10),
                        (8, 9),
                        (8, 10 + height as u32),],
                        &format!("bits={bits} top_down={top_down} height={height} source_x={source_x} width={width}"),
                    );
                }
            }
        }
    }
}

#[test]
fn emf_bitblt_admit_identity_24_bit_src_copy_transfers() {
    for height in [2, -2] {
        for image_size in [0, 24] {
            let record = emf_bitblt_record(&wmf_dib_24(3, height, image_size));
            assert_emf_admitted(&[record], 6);
        }
    }

    let mut dib = wmf_dib_24(3, 2, 0);
    put32(&mut dib, 24, i32::MIN as u32);
    put32(&mut dib, 28, i32::MAX as u32);
    assert_emf_work(&[emf_bitblt_record(&dib)], 6);

    let base = emf_bitblt_record(&wmf_dib_24(3, 2, 0));
    for (offset, value) in [
        (8usize, 999_997u32),
        (12, 999_998),
        (16, 999_999),
        (20, 999_999),
        (24, 999_997),
        (28, 999_998),
        (76, 0x0012_3456),
    ] {
        assert_emf_work(&[mutated32(&base, offset, value)], 6);
    }
}

#[test]
fn emf_bitblt_and_stretchblt_admit_paletted_and_direct_color_sources() {
    for bits in [4u16, 8] {
        let pixel_bytes = (4 * usize::from(bits)).div_ceil(32) * 4 * 4;
        for top_down in [false, true] {
            for full_palette in [false, true] {
                for image_size in [0, pixel_bytes as u32] {
                    let (_, dib) =
                        indexed_pattern_fixture(bits, 4, top_down, image_size, full_palette);
                    assert_bitblt_pair_work(&dib, 16);
                    if !top_down {
                        let row = emf_stretchblt_crop_record(&dib, 0, 2, 3, 1, 8, 10, 3, 1);
                        assert_emf_work(std::slice::from_ref(&row), 16);
                    }
                }
            }
        }
    }

    for top_down in [false, true] {
        let signed_height = if top_down { -4 } else { 4 };
        let mut direct = wmf_dib_direct(4, signed_height, 32, 0);
        for row in 0..4 {
            for x in 0..4 {
                direct[40 + row * 16 + x * 4 + 3] = 0x80;
            }
        }
        for image_size in [0, 64] {
            put32(&mut direct, 20, image_size);
            assert_bitblt_pair_work(&direct, 16);
        }
    }
}

#[test]
fn emf_bitblt_and_stretchblt_reject_monochrome_and_16_bit_sources() {
    for top_down in [false, true] {
        let (_, mono) = indexed_pattern_fixture(1, 4, top_down, 0, false);
        assert_bitblt_pair_rejected(&mono);
        let signed_height = if top_down { -4 } else { 4 };
        let direct = wmf_dib_direct(4, signed_height, 16, 0);
        assert_bitblt_pair_rejected(&direct);
    }
}

#[test]
fn emf_bitblt_and_stretchblt_reject_noncanonical_palettes_and_direct_color_layouts() {
    let mut invalid = Vec::new();
    for bits in [4u16, 8] {
        let (_, dib) = indexed_pattern_fixture(bits, 4, false, 0, false);
        let bitblt = emf_bitblt_crop_record(&dib, 1, 0, 2, 4, 8, 10);
        invalid.extend(emf_bitmap_dib_invalid_records(&dib, 100, bitblt));
        let stretchblt = emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
        invalid.extend(emf_bitmap_dib_invalid_records(&dib, 108, stretchblt));
    }
    let direct = wmf_dib_direct(4, 4, 32, 0);
    let bitblt = emf_bitblt_crop_record(&direct, 1, 0, 2, 4, 8, 10);
    invalid.extend(emf_bitmap_dib_invalid_records(&direct, 100, bitblt));
    let stretchblt = emf_stretchblt_crop_record(&direct, 1, 1, 2, 2, 8, 10, 2, 2);
    invalid.extend(emf_bitmap_dib_invalid_records(&direct, 108, stretchblt));

    assert_emf_invalid(&invalid, 97, 49);
}

#[test]
fn emf_bitblt_reject_nonidentity_operations_transforms_and_sizes() {
    let dib = wmf_dib_24(3, 2, 0);
    let base = emf_bitblt_record(&dib);
    let mut invalid = mutated32_matrix(&base, &[8, 12, 16, 20], &[-1_000_001i32 as u32, 1_000_001]);
    invalid.extend(mutated32_matrix(
        &base,
        &[24, 28],
        &[-1_000_001i32 as u32, 1_000_001],
    ));
    invalid.extend(mutated32_matrix(&base, &[32, 36], &[0, u32::MAX, 4]));
    extend32(
        &mut invalid,
        &base,
        &[
            (40, 0x0066_0046),
            (44, 1),
            (48, 1),
            (52, 0),
            (56, 0x3f80_0000),
            (60, 0x3f80_0000),
            (64, 0),
            (68, 0x3f80_0000),
            (72, 0x3f80_0000),
            (76, 0x0100_0000),
            (80, 1),
            (84, 104),
            (88, 44),
            (92, 144),
            (96, 25),
        ],
    );
    extend32(
        &mut invalid,
        &base,
        &[
            (100, 41),
            (104, 0),
            (104, u32::MAX),
            (108, 0),
            (116, 1),
            (120, 25),
            (132, 1),
            (136, 1),
        ],
    );
    extend16(
        &mut invalid,
        &base,
        &[(112, 2), (114, 2), (114, 12), (114, 48)],
    );

    invalid.push(mutated32(&base[..136], 4, 136));
    invalid.push(mutated32(&emf_bitblt_record(&dib[..dib.len() - 4]), 96, 24));
    invalid.push(mutated32(
        &emf_bitblt_record(&[dib.as_slice(), &[0, 0, 0, 0]].concat()),
        96,
        24,
    ));
    invalid.push(emf_bitblt_record(&packed_24_bit_two_row_dib(&dib)));

    assert_emf_invalid(&invalid, 97, 49);
    assert_emf_rejected(&[path_record(59), emf_bitblt_record(&dib), path_record(60)]);
}

#[test]
fn emf_bitblt_count_pixels_against_aggregate_and_joint_limits() {
    assert_emf_dib_common_work_limits(emf_bitblt_record);
}

#[cfg(windows)]
#[test]
fn real_emf_bitblt_render_exact_opaque_pixels() {
    for top_down in [false, true] {
        for image_size in [0, 24] {
            let record = emf_bitblt_record(&wmf_dib_test_pattern(top_down, image_size));
            let pixels = decode_emf_rgba(&[record], 97, 49);
            assert_eq!(pixels.dimensions(), (98, 50));
            assert_dib_test_pixels(
                &pixels,
                &format!("top_down={top_down} image_size={image_size}"),
            );
        }
    }

    let record = emf_bitblt_record(&wmf_dib_test_pattern(false, 0));
    let pixels = decode_emf_rgba(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    assert_eq!(pixels.get_pixel(8, 10).0, [255, 0, 0, 255]);
    assert_transparent_pixels(&pixels, &[(7, 10), (8, 9), (9, 10), (8, 11)]);
}

#[test]
fn emf_stretchdibits_and_stretchblt_admit_bounded_1_to_1_source_crops() {
    for kind in [EmfDibCropKind::StretchDibits, EmfDibCropKind::StretchBlt] {
        for top_down in [false, true] {
            for image_size in [0, 48] {
                let dib = dib_crop_pattern(top_down, image_size);
                let sources: &[(i32, i32, i32, i32)] = match (kind, top_down) {
                    (EmfDibCropKind::StretchDibits, true) => &[
                        (0, 0, 4, 4),
                        (1, 1, 2, 2),
                        (0, 1, 1, 3),
                        (0, 2, 4, 2),
                        (3, 3, 1, 1),
                    ],
                    (_, true) => &[(0, 0, 4, 4), (1, 1, 2, 2)],
                    _ => &[
                        (0, 0, 4, 4),
                        (1, 1, 2, 2),
                        (1, 0, 3, 1),
                        (0, 1, 1, 3),
                        (0, 2, 4, 2),
                        (3, 3, 1, 1),
                    ],
                };
                for &(x, y, width, height) in sources {
                    let record = kind.crop(&dib, x, y, width, height, 8, 10, width, height);
                    assert_emf_admitted(std::slice::from_ref(&record), 16);
                }
            }
        }

        for top_down in [false, true] {
            let dib = wmf_dib_24(4, if top_down { -8 } else { 8 }, 0);
            for y in 0..8i32 {
                for height in 1..=8 - y {
                    let record = kind.crop(&dib, 0, y, 4, height, 8, 10, 4, height);
                    let valid = !top_down
                        || match kind {
                            EmfDibCropKind::StretchDibits => y > 0 || height == 8,
                            EmfDibCropKind::StretchBlt => 2 * y + height == 8,
                        };
                    let file = emf(&[record], 97, 49);
                    if valid {
                        assert_eq!(
                            inspect(&file).unwrap().primitive_work,
                            32,
                            "{kind:?} top_down={top_down} y={y} height={height}"
                        );
                    } else {
                        assert!(
                            inspect(&file).is_err(),
                            "{kind:?} top_down={top_down} y={y} height={height}"
                        );
                    }
                }
            }
        }

        let dib = dib_crop_pattern(false, 0);
        let record = kind.crop(&dib, 3, 2, 1, 2, -1_000_000, 999_999, 1, 2);
        assert_emf_work(std::slice::from_ref(&record), 16);
    }
}

#[test]
fn emf_stretchdibits_and_stretchblt_admit_signed_destination_mirrors() {
    for kind in [EmfDibCropKind::StretchDibits, EmfDibCropKind::StretchBlt] {
        for top_down in [false, true] {
            for image_size in [0, 48] {
                let dib = dib_crop_pattern(top_down, image_size);
                for (x, y, width, height) in [(0, 0, 4, 4), (1, 1, 2, 2)] {
                    for [mirror_x, mirror_y] in
                        [[false, false], [true, false], [false, true], [true, true]]
                    {
                        let record = kind.crop(
                            &dib,
                            x,
                            y,
                            width,
                            height,
                            10,
                            10,
                            if mirror_x { -width } else { width },
                            if mirror_y { -height } else { height },
                        );
                        assert_emf_admitted(std::slice::from_ref(&record), 16);
                    }
                }
            }
        }

        for bits in [4u16, 8] {
            for top_down in [false, true] {
                let (_, dib) = indexed_pattern_fixture(bits, 4, top_down, 0, false);
                for (x, y, width, height) in [(0, 0, 4, 4), (1, 1, 2, 2)] {
                    let record = kind.crop(&dib, x, y, width, height, 10, 10, -width, -height);
                    assert_emf_work(std::slice::from_ref(&record), 16);
                }
            }
        }
        for top_down in [false, true] {
            let dib = wmf_dib_direct(4, if top_down { -4 } else { 4 }, 32, 0);
            let record = kind.crop(&dib, 0, 0, 4, 4, 10, 10, -4, -4);
            assert_emf_work(std::slice::from_ref(&record), 16);
        }

        let dib = dib_crop_pattern(false, 0);
        let record = kind.crop(&dib, 3, 2, 1, 2, -1_000_000, 999_999, -1, -2);
        assert_emf_work(std::slice::from_ref(&record), 16);
    }
}

#[test]
fn emf_stretchdibits_and_stretchblt_cropping_keeps_full_dib_work_and_limits() {
    for kind in [EmfDibCropKind::StretchDibits, EmfDibCropKind::StretchBlt] {
        let cropped = kind.crop(&wmf_dib_24(256, 128, 0), 255, 127, 1, 1, 8, 10, 1, 1);
        assert_emf_work_at(std::slice::from_ref(&cropped), 1, 1, 32768);
        assert_emf_rejected_at(&[cropped.clone(), cropped], 1, 1);

        let oversized = kind.crop(&wmf_dib_24(4097, 1, 0), 0, 0, 1, 1, 8, 10, 1, 1);
        assert_emf_rejected_at(std::slice::from_ref(&oversized), 1, 1);

        let repeated = kind.crop(&wmf_dib_24(200, 100, 0), 199, 99, 1, 1, 8, 10, 1, 1);
        assert_emf_work_at(std::slice::from_ref(&repeated), 1, 1, 20000);
        assert_emf_rejected_at(&[repeated.clone(), repeated], 1, 1);

        let balanced = kind.crop(&wmf_dib_24(256, 8, 0), 255, 7, 1, 1, 8, 10, 1, 1);
        assert_emf_work_at(std::slice::from_ref(&balanced), 128, 256, 2048);
        assert_emf_rejected_at(std::slice::from_ref(&balanced), 129, 256);
    }
}

#[test]
fn emf_bitblt_admit_only_full_height_horizontal_source_crops() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            for (x, width) in [(0, 4), (1, 2), (2, 2), (3, 1)] {
                let record = emf_bitblt_crop_record(&dib, x, 0, width, 4, 8, 10);
                assert_emf_admitted(&[record], 16);
            }
        }
    }
    let dib = dib_crop_pattern(false, 0);
    let record = emf_bitblt_crop_record(&dib, 3, 0, 1, 4, -1_000_000, 999_997);
    assert_emf_work(&[record], 16);
}

#[test]
fn emf_bitblt_reject_vertical_and_out_of_bounds_source_crops() {
    let dib = dib_crop_pattern(false, 0);
    let base = emf_bitblt_crop_record(&dib, 1, 0, 2, 4, 8, 10);
    let mut invalid = mutated32_matrix(
        &base,
        &[44],
        &[u32::MAX, 3, i32::MIN as u32, i32::MAX as u32],
    );
    invalid.extend(mutated32_matrix(
        &base,
        &[48],
        &[u32::MAX, 1, i32::MIN as u32, i32::MAX as u32],
    ));
    invalid.extend(mutated32_matrix(
        &base,
        &[36],
        &[0, u32::MAX, 1, 3, 5, i32::MIN as u32, i32::MAX as u32],
    ));
    invalid.extend(mutated32_matrix(
        &base,
        &[32],
        &[0, u32::MAX, 4, 5, i32::MIN as u32, i32::MAX as u32],
    ));
    for (x, y, width, height) in [
        (2, 0, 3, 4),
        (4, 0, 1, 4),
        (1, 1, 2, 4),
        (1, 0, 2, 3),
        (1, 0, 0, 4),
    ] {
        invalid.push(emf_bitblt_crop_record(&dib, x, y, width, height, 8, 10));
    }
    assert_emf_invalid(&invalid, 97, 49);
}

#[test]
fn emf_bitblt_cropping_keeps_full_dib_work_and_limits() {
    let cropped = emf_bitblt_crop_record(&wmf_dib_24(256, 128, 0), 255, 0, 1, 128, 8, 10);
    assert_emf_work_at(std::slice::from_ref(&cropped), 1, 1, 32768);
    assert_emf_rejected_at(&[cropped.clone(), cropped], 1, 1);
    let oversized = emf_bitblt_crop_record(&wmf_dib_24(4097, 1, 0), 0, 0, 1, 1, 8, 10);
    assert_emf_rejected_at(std::slice::from_ref(&oversized), 1, 1);
    let repeated = emf_bitblt_crop_record(&wmf_dib_24(200, 100, 0), 199, 0, 1, 100, 8, 10);
    assert_emf_work_at(std::slice::from_ref(&repeated), 1, 1, 20000);
    assert_emf_rejected_at(&[repeated.clone(), repeated], 1, 1);
    let balanced = emf_bitblt_crop_record(&wmf_dib_24(256, 8, 0), 255, 0, 1, 8, 8, 10);
    assert_emf_work_at(std::slice::from_ref(&balanced), 128, 256, 2048);
    assert_emf_rejected_at(std::slice::from_ref(&balanced), 129, 256);
}

#[cfg(windows)]
#[test]
fn real_emf_stretchdibits_render_cropped_source_regions() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            let context = format!("top_down={top_down} image_size={image_size}");
            let record = emf_stretchdibits_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
            let pixels = decode_emf_rgba(&[record], 97, 49);
            assert_eq!(pixels.dimensions(), (98, 50));
            assert_crop_pixels(
                &pixels,
                (8, 10),
                2,
                2,
                |x, y| dib_crop_color(x + 1, y + 1),
                &context,
            );
            assert_transparent_pixels_in(&pixels, &[(7, 10), (10, 10), (8, 9), (8, 12)], &context);

            let record = emf_stretchdibits_crop_record(&dib, 0, 2, 3, 1, 8, 10, 3, 1);
            let pixels = decode_emf_rgba(&[record], 97, 49);
            assert_crop_pixels(
                &pixels,
                (8, 10),
                3,
                1,
                |x, _| dib_crop_color(x, 1),
                &context,
            );
        }
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_stretchdibits_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
    let pixels = decode_emf_rgba(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    assert_eq!(pixels.get_pixel(8, 10).0, dib_crop_color(1, 1));
    assert_transparent_pixels(&pixels, &[(7, 10), (8, 9), (9, 10), (8, 11)]);
}

#[cfg(windows)]
#[test]
fn real_emf_stretchdibits_render_paletted_and_opaque_32_bit_sources() {
    let sources = [(0i32, 0, 4, 4, 0usize), (1, 1, 2, 2, 1), (3, 2, 1, 1, 1)];
    for bits in [4u16, 8] {
        for top_down in [false, true] {
            for full_palette in [false, true] {
                for image_size in [0, 16] {
                    let (palette, dib) =
                        indexed_pattern_fixture(bits, 4, top_down, image_size, full_palette);
                    for (x, y, width, height, source_y) in sources {
                        let record = emf_stretchdibits_crop_record(
                            &dib, x, y, width, height, 8, 10, width, height,
                        );
                        let pixels = decode_emf_rgba(&[record], 97, 49);
                        assert_eq!(pixels.dimensions(), (98, 50));
                        assert_wmf_indexed_dib_pixels(
                            &pixels,
                            &palette,
                            bits,
                            x as usize,
                            source_y,
                            width as usize,
                            height as usize,
                            8,
                            10,
                        );
                        assert_transparent_pixels_in(
                            &pixels,
                            &[
                                (7, 10),
                                (8 + width as u32, 10),
                                (8, 9),
                                (8, 10 + height as u32),
                            ],
                            &format!("bits={bits} top_down={top_down} full_palette={full_palette} image_size={image_size} source=({x},{y},{width},{height})"),
                        );
                    }
                }
            }
        }
    }

    for top_down in [false, true] {
        for image_size in [0, 64] {
            let mut dib = wmf_dib_direct_crop_pattern(32, top_down, image_size);
            for row in 0..4 {
                for x in 0..4 {
                    dib[40 + row * 16 + x * 4 + 3] = 0x80;
                }
            }
            for (x, y, width, height, source_y) in sources {
                let record =
                    emf_stretchdibits_crop_record(&dib, x, y, width, height, 8, 10, width, height);
                let pixels = decode_emf_rgba(&[record], 97, 49);
                assert_eq!(pixels.dimensions(), (98, 50));
                let context = format!(
                    "top_down={top_down} image_size={image_size} source=({x},{y},{width},{height})"
                );
                assert_crop_pixels(
                    &pixels,
                    (8, 10),
                    width as usize,
                    height as usize,
                    |dx, dy| dib_crop_color(x as usize + dx, source_y + dy),
                    &context,
                );
                assert_transparent_pixels_in(
                    &pixels,
                    &[
                        (7, 10),
                        (8 + width as u32, 10),
                        (8, 9),
                        (8, 10 + height as u32),
                    ],
                    &context,
                );
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn real_emf_stretchdibits_and_stretchblt_render_signed_destination_mirrors() {
    for kind in [EmfDibCropKind::StretchDibits, EmfDibCropKind::StretchBlt] {
        assert_real_emf_mirrors(kind);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_bitblt_render_horizontally_cropped_sources() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            let record = emf_bitblt_crop_record(&dib, 1, 0, 2, 4, 8, 10);
            let pixels = decode_emf_rgba(&[record], 97, 49);
            assert_eq!(pixels.dimensions(), (98, 50));
            let context = format!("top_down={top_down} image_size={image_size}");
            assert_crop_pixels(
                &pixels,
                (8, 10),
                2,
                4,
                |x, y| dib_crop_color(x + 1, y),
                &context,
            );
            assert_transparent_pixels_in(&pixels, &[(7, 10), (10, 10), (8, 9), (8, 14)], &context);
        }
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_bitblt_crop_record(&dib, 1, 0, 2, 4, 8, 10);
    let pixels = decode_emf_rgba(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    assert_eq!(pixels.get_pixel(8, 10).0, dib_crop_color(1, 0));
    assert_transparent_pixels(&pixels, &[(7, 10), (8, 9), (9, 10), (8, 11)]);
}

#[test]
fn emf_stretchblt_reject_out_of_bounds_or_scaled_source_crops() {
    let dib = dib_crop_pattern(false, 0);
    let base = emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
    let mut invalid = mutated32_matrix(
        &base,
        &[8, 12, 16, 20, 24, 28],
        &[-1_000_001i32 as u32, 1_000_001],
    );
    invalid.extend(mutated32_matrix(
        &base,
        &[32, 36],
        &[
            0,
            u32::MAX,
            -3i32 as u32,
            -4i32 as u32,
            1,
            3,
            i32::MIN as u32,
            i32::MAX as u32,
        ],
    ));
    invalid.extend(mutated32_matrix(
        &base,
        &[44, 48],
        &[u32::MAX, 3, i32::MIN as u32, i32::MAX as u32],
    ));
    invalid.extend(mutated32_matrix(
        &base,
        &[100, 104],
        &[0, u32::MAX, 3, i32::MIN as u32, i32::MAX as u32],
    ));
    extend32(
        &mut invalid,
        &base,
        &[
            (40, 0x0066_0046),
            (52, 0),
            (56, 0x3f80_0000),
            (60, 1),
            (64, 0),
            (68, 1),
            (72, 1),
            (76, 0x0100_0000),
            (80, 1),
            (84, 104),
            (88, 44),
            (92, 144),
            (96, 25),
        ],
    );
    for (x, y, width, height, destination_width, destination_height) in [
        (2, 1, 3, 2, 3, 2),
        (1, 2, 2, 3, 2, 3),
        (4, 0, 1, 1, 1, 1),
        (0, 4, 1, 1, 1, 1),
        (1, 1, 2, 2, 3, 2),
        (1, 1, 2, 2, 1, 2),
        (1, 1, 2, 2, 2, 3),
        (1, 1, 2, 2, 2, 1),
        (1, 1, 2, 2, 4, 4),
        (1, 1, 2, 2, -4, -4),
        (1, 1, 2, 2, -3, -2),
        (0, 0, 0, 0, 0, 0),
    ] {
        invalid.push(emf_stretchblt_crop_record(
            &dib,
            x,
            y,
            width,
            height,
            8,
            10,
            destination_width,
            destination_height,
        ));
    }

    invalid.push(mutated32(&base[..144], 4, 144));
    invalid.push(emf_stretchblt_crop_record(
        &mutated32(&dib, 4, 0),
        1,
        1,
        2,
        2,
        8,
        10,
        2,
        2,
    ));
    invalid.push(emf_stretchblt_record(&dib[..dib.len() - 4]));
    let trailing_dib = [dib.as_slice(), &[0, 0, 0, 0]].concat();
    let trailing = emf_stretchblt_crop_record(&trailing_dib, 1, 1, 2, 2, 8, 10, 2, 2);
    invalid.push(mutated32(&trailing, 96, 48));
    let source = wmf_dib_24(3, 2, 0);
    invalid.push(emf_stretchblt_record(&packed_24_bit_two_row_dib(&source)));

    assert_emf_invalid(&invalid, 97, 49);
    assert_emf_rejected(&[
        path_record(59),
        emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2),
        path_record(60),
    ]);

    let top_down = dib_crop_pattern(true, 0);
    for (x, y, width, height) in [(1, 0, 3, 1), (0, 1, 1, 3), (0, 2, 4, 2), (3, 3, 1, 1)] {
        let record =
            emf_stretchblt_crop_record(&top_down, x, y, width, height, 8, 10, width, height);
        assert!(
            inspect(&emf(&[record], 97, 49)).is_err(),
            "top-down asymmetric band x={x} y={y} width={width} height={height}"
        );
    }
}

#[cfg(windows)]
#[test]
fn real_emf_stretchblt_render_full_and_cropped_sources() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            let record = emf_stretchblt_record(&dib);
            let pixels = decode_emf_rgba(&[record], 97, 49);
            assert_eq!(pixels.dimensions(), (98, 50));
            for y in 0..4usize {
                for x in 0..4usize {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                        dib_crop_color(x, y),
                        "top_down={top_down} image_size={image_size} full at ({x}, {y})"
                    );
                }
            }
            assert_transparent_pixels_in(
                &pixels,
                &[(7, 10), (12, 10), (8, 9), (8, 14)],
                &format!("top_down={top_down} image_size={image_size} full"),
            );

            let record = emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
            let pixels = decode_emf_rgba(&[record], 97, 49);
            for y in 0..2usize {
                for x in 0..2usize {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                        dib_crop_color(x + 1, y + 1),
                        "top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
            }
            assert_transparent_pixels_in(
                &pixels,
                &[(7, 10), (10, 10), (8, 9), (8, 12)],
                &format!("top_down={top_down} image_size={image_size}"),
            );

            let record = emf_stretchblt_crop_record(&dib, 0, 2, 3, 1, 8, 10, 3, 1);
            if top_down {
                assert_emf_rejected(&[record]);
            } else {
                let pixels = decode_emf_rgba(&[record], 97, 49);
                for x in 0..3usize {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10).0,
                        dib_crop_color(x, 2),
                        "image_size={image_size} bottom-up row crop at x={x}"
                    );
                }
            }
        }
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
    let clipped = emf(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    let pixels = decode_rgba(&clipped);
    assert_eq!(pixels.get_pixel(8, 10).0, dib_crop_color(1, 1));
    assert_transparent_pixels(&pixels, &[(7, 10), (8, 9), (9, 10), (8, 11), (9, 11)]);
}

#[cfg(windows)]
#[test]
fn real_emf_bitblt_and_stretchblt_render_paletted_and_opaque_32_bit_sources() {
    for bits in [4u16, 8] {
        for top_down in [false, true] {
            for full_palette in [false, true] {
                for image_size in [0, 16] {
                    let (palette, dib) =
                        indexed_pattern_fixture(bits, 4, top_down, image_size, full_palette);

                    let bitblt = emf_bitblt_crop_record(&dib, 1, 0, 2, 4, 8, 10);
                    let pixels = decode_emf_rgba(&[bitblt], 97, 49);
                    assert_wmf_indexed_dib_pixels(&pixels, &palette, bits, 1, 0, 2, 4, 8, 10);
                    assert_transparent_pixels_in(
                        &pixels,
                        &[(7, 10), (10, 10), (8, 9), (8, 14)],
                        &format!("BITBLT bits={bits} top_down={top_down} full_palette={full_palette} image_size={image_size}"),
                    );

                    let stretchblt = emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
                    let pixels = decode_emf_rgba(&[stretchblt], 97, 49);
                    assert_wmf_indexed_dib_pixels(&pixels, &palette, bits, 1, 1, 2, 2, 8, 10);
                    assert_transparent_pixels_in(
                        &pixels,
                        &[(7, 10), (10, 10), (8, 9), (8, 12)],
                        &format!("STRETCHBLT bits={bits} top_down={top_down} full_palette={full_palette} image_size={image_size}"),
                    );
                }
            }
        }
    }

    for top_down in [false, true] {
        for image_size in [0, 64] {
            let mut dib = wmf_dib_direct_crop_pattern(32, top_down, image_size);
            for row in 0..4 {
                for x in 0..4 {
                    dib[40 + row * 16 + x * 4 + 3] = 0x80;
                }
            }

            let bitblt = emf_bitblt_crop_record(&dib, 1, 0, 2, 4, 8, 10);
            let pixels = decode_emf_rgba(&[bitblt], 97, 49);
            for y in 0..4usize {
                for x in 0..2usize {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                        dib_crop_color(x + 1, y),
                        "BITBLT top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
            }
            assert_transparent_pixels_in(
                &pixels,
                &[(7, 10), (10, 10), (8, 9), (8, 14)],
                &format!("BITBLT top_down={top_down} image_size={image_size}"),
            );

            let stretchblt = emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
            let pixels = decode_emf_rgba(&[stretchblt], 97, 49);
            for y in 0..2usize {
                for x in 0..2usize {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                        dib_crop_color(x + 1, y + 1),
                        "STRETCHBLT top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
            }
            assert_transparent_pixels_in(
                &pixels,
                &[(7, 10), (10, 10), (8, 9), (8, 12)],
                &format!("STRETCHBLT top_down={top_down} image_size={image_size}"),
            );
        }
    }
}

#[test]
fn emf_pattern_brushes_admit_windows_layouts_and_charge_tile_pixels() {
    for off_bmi in [32usize, 36] {
        for image_size in [0u32, 32] {
            let record = emf_pattern_brush_record(93, 1, 2, &mono_pattern_dib(image_size), off_bmi);
            assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 64);
            let draw = [
                record,
                emf_record(37, &[1]),
                emf_record(43, &[8, 8, 20, 20]),
            ];
            assert_emf_work_at(&draw, 96, 48, 68);
        }
        for (top_down, image_size) in [(false, 0u32), (true, 48)] {
            let dib = dib_crop_pattern(top_down, image_size);
            let record = emf_pattern_brush_record(94, 1, 0, &dib, off_bmi);
            assert_emf_work_at(std::slice::from_ref(&record), 96, 48, 16);
            let draw = [
                record,
                emf_record(37, &[1]),
                emf_record(43, &[8, 8, 20, 20]),
            ];
            assert_emf_work_at(&draw, 96, 48, 20);
        }
    }
}

#[test]
fn emf_pattern_brushes_reject_invalid_layouts_types_and_lifecycles() {
    let dib = dib_crop_pattern(false, 48);
    let base = emf_pattern_brush_record(94, 1, 0, &dib, 36);
    let header = 36;
    let mut invalid = Vec::new();

    extend32(
        &mut invalid,
        &base,
        &[
            (8usize, 0u32),
            (12, 1),
            (16, 31),
            (20, 39),
            (24, 75),
            (28, 44),
        ],
    );
    for (offset, value) in [
        (0usize, 41u32),
        (4, 0),
        (4, i32::MIN as u32),
        (8, 0),
        (8, i32::MIN as u32),
        (16, 1),
        (20, 1),
        (32, 1),
        (36, 1),
    ] {
        invalid.push(mutated32(&base, header + offset, value));
    }
    for (offset, value) in [(12usize, 2u16), (14, 1)] {
        invalid.push(mutated16(&base, header + offset, value));
    }

    let mono = emf_pattern_brush_record(93, 1, 2, &mono_pattern_dib(0), 36);
    extend32(&mut invalid, &mono, &[(12usize, 0u32), (16, 0)]);
    for (offset, value) in [(8usize, -4i32), (14, 24i32)] {
        let mut record = mono.clone();
        if offset == 8 {
            put32(&mut record, header + 8, value as u32);
        } else {
            put16(&mut record, header + 14, value as u16);
        }
        invalid.push(record);
    }

    let mut trailing = base.clone();
    trailing.push(0);
    let size = trailing.len() as u32;
    put32(&mut trailing, 4, size);
    invalid.push(trailing);
    let mut truncated = base.clone();
    truncated.truncate(truncated.len() - 4);
    let size = truncated.len() as u32;
    put32(&mut truncated, 4, size);
    invalid.push(truncated);
    assert_emf_invalid(&invalid, 96, 48);
    assert_emf_rejected_at(&[path_record(59), base.clone(), path_record(60)], 96, 48);
    assert_emf_rejected_at(&[base.clone(), base, emf_record(40, &[1])], 96, 48);
    let brush = emf_pattern_brush_record(94, 1, 0, &dib, 36);
    assert_emf_rejected_at(
        &[brush.clone(), emf_record(37, &[1]), emf_record(40, &[1])],
        96,
        48,
    );
    assert_emf_ok_at(&[brush, emf_record(40, &[1])], 96, 48);
}

#[test]
fn emf_pattern_brushes_enforce_aggregate_and_joint_work_limits() {
    let maximum = emf_pattern_brush_record(94, 1, 0, &pattern_dib(256, 128, 24, 0), 36);
    assert_emf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
    let over = emf_pattern_brush_record(94, 1, 0, &pattern_dib(257, 128, 24, 0), 36);
    assert_emf_rejected_at(&[over], 1, 1);
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = emf_pattern_brush_record(94, 1, 0, &pattern_dib(width, height, 24, 0), 36);
        assert_emf_rejected_at(&[oversized], 1, 1);
    }

    let repeated_dib = pattern_dib(200, 100, 24, 0);
    let first = emf_pattern_brush_record(94, 1, 0, &repeated_dib, 36);
    let second = emf_pattern_brush_record(94, 2, 0, &repeated_dib, 36);
    assert_emf_work_at(std::slice::from_ref(&first), 1, 1, 20000);
    assert_emf_rejected_at(&[first, second], 1, 1);

    let balanced = emf_pattern_brush_record(93, 1, 2, &pattern_dib(8, 8, 1, 0), 36);
    assert_emf_work_at(std::slice::from_ref(&balanced), 1024, 1024, 64);
    assert_emf_rejected_at(&[balanced], 1025, 1024);
}

#[test]
fn emf_direct_pattern_brushes_admit_16_and_32_bit_rgb_and_charge_tile_pixels() {
    for bits_per_pixel in [16u16, 32] {
        for (width, height) in [(4usize, 4usize), (3, 2)] {
            let exact =
                u32::try_from((width * usize::from(bits_per_pixel)).div_ceil(32) * 4 * height)
                    .unwrap();
            for top_down in [false, true] {
                for (image_size, reserved) in [(0u32, 0u8), (exact, 0x80)] {
                    let dib = direct_pattern_dib(
                        bits_per_pixel,
                        top_down,
                        image_size,
                        width,
                        height,
                        reserved,
                    );
                    for off_bmi in [32usize, 36] {
                        let record = emf_pattern_brush_record(94, 1, 0, &dib, off_bmi);
                        assert_emf_work_at(std::slice::from_ref(&record), 96, 48, width * height);
                        let draw = [
                            record,
                            emf_record(37, &[1]),
                            emf_record(43, &[8, 8, 20, 20]),
                        ];
                        assert_emf_work_at(&draw, 96, 48, width * height + 4);
                    }
                }
            }
        }
        let maximum = direct_pattern_dib(bits_per_pixel, false, 0, 256, 128, 0);
        let record = emf_pattern_brush_record(94, 1, 0, &maximum, 36);
        assert_emf_work_at(std::slice::from_ref(&record), 1, 1, 32768);
    }
}

#[test]
fn emf_direct_pattern_brushes_reject_palette_and_header_violations() {
    for bits_per_pixel in [16u16, 32] {
        let dib = direct_pattern_dib(bits_per_pixel, false, 0, 4, 4, 0x80);
        let base = emf_pattern_brush_record(94, 1, 0, &dib, 36);
        let header = 36;
        let mut invalid = Vec::new();
        for (offset, value) in [(16usize, 3u32), (20, 1), (32, 1)] {
            invalid.push(mutated32(&base, header + offset, value));
        }
        for (offset, value) in [(12u16, 2u16), (14, 15)] {
            invalid.push(mutated16(&base, header + usize::from(offset), value));
        }
        let mut trailing = base;
        trailing.push(0);
        let size = trailing.len() as u32;
        put32(&mut trailing, 4, size);
        invalid.push(trailing);
        assert_emf_invalid_in(
            &invalid,
            96,
            48,
            &format!("bits_per_pixel={bits_per_pixel}"),
        );
    }
}

#[cfg(windows)]
#[test]
fn real_emf_pattern_brushes_render_monochrome_and_color_tiles_in_private_memory() {
    for image_size in [0u32, 32] {
        let brush = emf_pattern_brush_record(93, 1, 2, &mono_pattern_dib(image_size), 36);
        let pixels = decode_rgba(&pattern_brush_rectangle_emf(
            brush,
            [8, 8, 20, 20],
            Some(0x0000_00ff),
            None,
        ));
        assert_eq!(pixels.dimensions(), (97, 49));
        for y in 8usize..20 {
            for x in 8usize..20 {
                let red = x % 2 == 1;
                assert_eq!(
                    pixels.get_pixel(x as u32, y as u32).0,
                    if red {
                        [255, 0, 0, 255]
                    } else {
                        [255, 255, 255, 255]
                    },
                    "monochrome tile at ({x}, {y})"
                );
            }
        }
        assert_transparent_pixels(&pixels, &[(7u32, 8u32), (20, 8), (8, 7), (8, 20)]);
    }

    for top_down in [false, true] {
        for image_size in [0u32, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            let brush = emf_pattern_brush_record(94, 1, 0, &dib, if top_down { 32 } else { 36 });
            let pixels = decode_rgba(&pattern_brush_rectangle_emf(
                brush,
                [8, 8, 20, 20],
                None,
                None,
            ));
            for y in 0usize..12 {
                for x in 0usize..12 {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 8 + y as u32).0,
                        dib_crop_color(x % 4, y % 4),
                        "top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
            }
        }
    }

    let dib = dib_crop_pattern(false, 48);
    let brush = emf_pattern_brush_record(94, 1, 0, &dib, 36);
    let default = decode_rgba(&pattern_brush_rectangle_emf(
        brush.clone(),
        [8, 8, 20, 20],
        None,
        None,
    ));
    let shifted = decode_rgba(&pattern_brush_rectangle_emf(
        brush,
        [8, 8, 20, 20],
        None,
        Some([3, 5]),
    ));
    assert_ne!(default.as_raw(), shifted.as_raw());
    assert!(shifted.pixels().filter(|pixel| pixel.0[3] == 255).count() >= 144);
}

#[cfg(windows)]
#[test]
fn real_emf_direct_pattern_brushes_render_16_and_32_bit_tiles_in_private_memory() {
    for bits_per_pixel in [16u16, 32] {
        let reserved_values: &[u8] = if bits_per_pixel == 32 {
            &[0, 0x80, 0xff]
        } else {
            &[0]
        };
        let exact = u32::try_from((4 * usize::from(bits_per_pixel)).div_ceil(32) * 4 * 4).unwrap();
        for top_down in [false, true] {
            for &reserved in reserved_values {
                for image_size in [0u32, exact] {
                    let dib =
                        direct_pattern_dib(bits_per_pixel, top_down, image_size, 4, 4, reserved);
                    let brush =
                        emf_pattern_brush_record(94, 1, 0, &dib, if top_down { 32 } else { 36 });
                    let pixels = decode_rgba(&pattern_brush_rectangle_emf(
                        brush,
                        [8, 8, 20, 20],
                        None,
                        None,
                    ));
                    for y in 0usize..12 {
                        for x in 0usize..12 {
                            assert_eq!(
                                pixels.get_pixel(8 + x as u32, 8 + y as u32).0,
                                direct_pattern_color(x % 4, y % 4),
                                "bits={bits_per_pixel} top_down={top_down} reserved={reserved:#x} image_size={image_size} at ({x}, {y})"
                            );
                        }
                    }
                    assert_transparent_pixels(&pixels, &[(7u32, 8u32), (20, 8), (8, 7), (8, 20)]);
                }
            }
        }
    }
}

#[test]
fn indexed_pattern_brushes_admit_explicit_palettes_and_charge_tile_pixels() {
    for (bits_per_pixel, size, top_down, image_size, full_palette) in [
        (1u16, 8, false, 0u32, false),
        (4, 4, true, 16, true),
        (8, 4, false, 16, true),
    ] {
        let (_, dib) =
            indexed_pattern_fixture(bits_per_pixel, size, top_down, image_size, full_palette);
        let expected = size * size;
        let emf_brush = emf_pattern_brush_record(94, 1, 0, &dib, 36);
        assert_emf_work_at(std::slice::from_ref(&emf_brush), 96, 48, expected);
        let emf_draw = [
            emf_brush.clone(),
            emf_record(37, &[1]),
            emf_record(43, &[8, 8, 20, 20]),
        ];
        assert_emf_work_at(&emf_draw, 96, 48, expected + 4);
        let wmf_brush = wmf_pattern_brush_record(5, &dib);
        assert_wmf_work(std::slice::from_ref(&wmf_brush), expected);
        let wmf_draw = [
            wmf_brush.clone(),
            wmf_record(0x012d, &[0]),
            wmf_patblt_record(0x00f0_0021, 8, 8, 16, 16),
        ];
        assert_wmf_work(&wmf_draw, expected + 4);
        if bits_per_pixel == 1 {
            assert_emf_ok_at(
                &[
                    emf_brush,
                    emf_palette_create(2, 4, 0),
                    emf_palette_select(2),
                ],
                96,
                48,
            );
            assert_wmf_ok(&[wmf_brush, wmf_palette_create(4, 0), wmf_palette_select(1)]);
        }
    }
}

#[test]
fn indexed_pattern_brushes_reject_invalid_palettes_and_layouts() {
    let (_, dib) = indexed_pattern_fixture(4, 4, false, 16, false);
    let emf_base = emf_pattern_brush_record(94, 1, 0, &dib, 36);
    let wmf_base = wmf_pattern_brush_record(5, &dib);
    let emf_header = 36usize;
    let wmf_header = 10usize;
    let with16 = |record: &[u8], offset: usize, value: u16| {
        let mut record = record.to_vec();
        put16(&mut record, offset, value);
        record
    };
    let with32 = |record: &[u8], offset: usize, value: u32| {
        let mut record = record.to_vec();
        put32(&mut record, offset, value);
        record
    };
    let mut emf_no_palette = emf_base.clone();
    emf_no_palette.drain(76..140);
    put32(&mut emf_no_palette, 20, 40);
    put32(&mut emf_no_palette, 24, 76);
    let size = emf_no_palette.len() as u32;
    put32(&mut emf_no_palette, 4, size);
    let raw24 = pattern_dib(4, 4, 24, 0);
    let mut extra_palette = raw24[..40].to_vec();
    extra_palette.extend_from_slice(&[0; 4]);
    extra_palette.extend_from_slice(&raw24[40..]);
    let emf_invalid = [
        with16(&emf_base, emf_header + 14, 16),
        with32(&emf_base, emf_header + 32, 1),
        with32(&emf_base, emf_header + 44, 0x0100_0000),
        emf_no_palette,
        emf_pattern_brush_record(94, 1, 0, &extra_palette, 36),
    ];
    assert_emf_invalid(&emf_invalid, 96, 48);

    let wmf_missing_palette =
        wmf_pattern_brush_record(5, &indexed_pattern_dib(4, 4, 4, &[], 16, 0));
    let wmf_invalid = [
        with16(&wmf_base, wmf_header + 14, 16),
        with32(&wmf_base, wmf_header + 32, 1),
        with32(&wmf_base, wmf_header + 40, 0x0100_0000),
        wmf_missing_palette,
        wmf_pattern_brush_record(5, &extra_palette),
    ];
    assert_wmf_invalid(&wmf_invalid, 96, 48);
}

#[cfg(windows)]
#[test]
fn real_indexed_pattern_brushes_render_explicit_palettes() {
    for (bits_per_pixel, size, top_down, image_size, full_palette) in [
        (1u16, 8, false, 0u32, false),
        (4, 4, true, 16, true),
        (8, 4, false, 16, true),
    ] {
        let (palette, dib) =
            indexed_pattern_fixture(bits_per_pixel, size, top_down, image_size, full_palette);
        let emf_brush = emf_pattern_brush_record(94, 1, 0, &dib, 36);
        let emf_encoded = if bits_per_pixel == 4 {
            emf(
                &[
                    emf_brush,
                    emf_palette_create(2, 4, 0),
                    emf_palette_select(2),
                    emf_record(37, &[1]),
                    emf_record(37, &[0x8000_0008u32 as i32]),
                    emf_record(43, &[8, 8, 16, 16]),
                    emf_record(37, &[0x8000_0000u32 as i32]),
                    emf_record(40, &[1]),
                ],
                96,
                48,
            )
        } else {
            pattern_brush_rectangle_emf(emf_brush, [8, 8, 16, 16], Some(0x0000_00ff), None)
        };
        let pixels = decode_rgba(&emf_encoded);
        assert_eq!(pixels.dimensions(), (97, 49));
        assert_indexed_pattern_rectangle(&pixels, bits_per_pixel, size, &palette);

        let wmf_brush = wmf_pattern_brush_record(5, &dib);
        let wmf_encoded = if bits_per_pixel == 4 {
            wmf(
                &[
                    wmf_record(0x0103, &[8]),
                    wmf_record(0x020c, &[48, 96]),
                    wmf_record(0x020e, &[48, 96]),
                    wmf_brush,
                    wmf_palette_create(4, 0),
                    wmf_palette_select(1),
                    wmf_record(0x012d, &[0]),
                    wmf_patblt_record(0x00f0_0021, 8, 8, 16, 16),
                ],
                96,
                48,
            )
        } else {
            wmf_pattern_patblt(wmf_brush, [8, 8, 16, 16])
        };
        let pixels = decode_rgba(&wmf_encoded);
        assert_eq!(pixels.dimensions(), (96, 48));
        assert_indexed_pattern_rectangle(&pixels, bits_per_pixel, size, &palette);
    }
}

#[test]
fn wmf_pattern_brushes_admit_windows_layouts_and_charge_tile_pixels() {
    for image_size in [0u32, 32] {
        let dib = wmf_mono_pattern_dib(image_size, [0x0000_0000, 0x00ff_ffff]);
        let record = wmf_pattern_brush_record(3, &dib);
        assert_wmf_work(std::slice::from_ref(&record), 64);
        let draw = [
            record,
            wmf_record(0x012d, &[0]),
            wmf_patblt_record(0x00f0_0021, 8, 8, 16, 16),
        ];
        assert_wmf_work(&draw, 68);
    }
    for (top_down, image_size) in [(false, 0u32), (true, 48)] {
        let dib = dib_crop_pattern(top_down, image_size);
        let record = wmf_pattern_brush_record(5, &dib);
        assert_wmf_work(std::slice::from_ref(&record), 16);
        let draw = [
            record,
            wmf_record(0x012d, &[0]),
            wmf_patblt_record(0x00f0_0021, 8, 8, 16, 16),
        ];
        assert_wmf_work(&draw, 20);
    }
}

#[test]
fn wmf_pattern_brushes_reject_invalid_layouts_types_and_lifecycles() {
    let dib = dib_crop_pattern(false, 48);
    let base = wmf_pattern_brush_record(5, &dib);
    let dib_offset = 10usize;
    let mut invalid = Vec::new();

    for style in [0u32, 1, 2, 4, 6, 0x0100_0005] {
        invalid.push(mutated32(&base, 6, style));
    }
    for (offset, value) in [
        (0usize, 41u32),
        (4, 0),
        (4, (-4i32) as u32),
        (8, 0),
        (8, i32::MIN as u32),
        (16, 1),
        (20, 1),
        (32, 1),
        (36, 1),
    ] {
        invalid.push(mutated32(&base, dib_offset + offset, value));
    }
    for (offset, value) in [(12usize, 2u16), (14, 1)] {
        invalid.push(mutated16(&base, dib_offset + offset, value));
    }

    let mono_dib = wmf_mono_pattern_dib(0, [0x0000_0000, 0x00ff_ffff]);
    let mono = wmf_pattern_brush_record(3, &mono_dib);
    for (offset, value) in [
        (8usize, 0u32),
        (8, i32::MIN as u32),
        (20, 1),
        (32, 1),
        (36, 1),
    ] {
        invalid.push(mutated32(&mono, dib_offset + offset, value));
    }
    for (offset, value) in [(12usize, 2u16), (14, 24)] {
        invalid.push(mutated16(&mono, dib_offset + offset, value));
    }
    invalid.push(mutated32(&mono, dib_offset + 44, 0x0100_0000));

    let mut trailing = base.clone();
    trailing.extend_from_slice(&[0, 0]);
    let words = (trailing.len() / 2) as u32;
    put32(&mut trailing, 0, words);
    invalid.push(trailing);
    let mut truncated = base.clone();
    truncated.truncate(truncated.len() - 2);
    let words = (truncated.len() / 2) as u32;
    put32(&mut truncated, 0, words);
    invalid.push(truncated);
    assert_wmf_invalid(&invalid, 96, 48);

    let brush = wmf_pattern_brush_record(5, &dib_crop_pattern(false, 0));
    assert_wmf_rejected(&[
        brush.clone(),
        wmf_record(0x012d, &[0]),
        wmf_record(0x01f0, &[0]),
    ]);
    assert_wmf_rejected(&[
        brush.clone(),
        wmf_record(0x012d, &[0]),
        wmf_record(0x001e, &[]),
        wmf_record(0x012d, &[0x8000]),
        wmf_record(0x01f0, &[0]),
    ]);
    assert_wmf_ok(&[
        brush.clone(),
        wmf_record(0x012d, &[0]),
        wmf_record(0x012d, &[0x8000]),
        wmf_record(0x01f0, &[0]),
    ]);

    let one_pixel = wmf_pattern_brush_record(5, &pattern_dib(1, 1, 24, 0));
    let mut full = vec![one_pixel.clone(); 256];
    let mut encoded = wmf(&full, 1, 1);
    put16(&mut encoded, 32, 256);
    assert_eq!(inspect(&encoded).unwrap().primitive_work, 256);
    full.push(one_pixel);
    let mut encoded = wmf(&full, 1, 1);
    put16(&mut encoded, 32, 256);
    assert!(inspect(&encoded).is_err());
}

#[test]
fn wmf_pattern_brushes_enforce_aggregate_and_joint_work_limits() {
    let maximum = wmf_pattern_brush_record(5, &pattern_dib(256, 128, 24, 0));
    assert_wmf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
    let over = wmf_pattern_brush_record(5, &pattern_dib(257, 128, 24, 0));
    assert_wmf_rejected_at(&[over], 1, 1);
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = wmf_pattern_brush_record(5, &pattern_dib(width, height, 24, 0));
        assert_wmf_rejected_at(&[oversized], 1, 1);
    }

    let repeated_dib = pattern_dib(200, 100, 24, 0);
    let first = wmf_pattern_brush_record(5, &repeated_dib);
    let second = wmf_pattern_brush_record(5, &repeated_dib);
    assert_wmf_work_at(std::slice::from_ref(&first), 1, 1, 20000);
    assert_wmf_rejected_at(&[first, second], 1, 1);

    let dib = wmf_mono_pattern_dib(0, [0x0000_0000, 0x00ff_ffff]);
    let balanced = wmf_pattern_brush_record(3, &dib);
    assert_wmf_work_at(std::slice::from_ref(&balanced), 1024, 1024, 64);
    assert_wmf_rejected_at(&[balanced], 1025, 1024);
}

#[cfg(windows)]
#[test]
fn real_wmf_pattern_brushes_render_monochrome_and_color_tiles_in_private_memory() {
    for image_size in [0u32, 32] {
        let dib = wmf_mono_pattern_dib(image_size, [0x0000_0000, 0x00ff_ffff]);
        let brush = wmf_pattern_brush_record(3, &dib);
        let pixels = decode_rgba(&wmf_pattern_patblt(brush, [8, 8, 16, 16]));
        assert_eq!(pixels.dimensions(), (96, 48));
        for y in 8usize..24 {
            for x in 8usize..24 {
                assert_eq!(
                    pixels.get_pixel(x as u32, y as u32).0,
                    if x % 2 == 0 {
                        [255, 255, 255, 255]
                    } else {
                        [0, 0, 0, 255]
                    },
                    "monochrome tile at ({x}, {y})"
                );
            }
        }
        assert_transparent_pixels(&pixels, &[(7u32, 8u32), (24, 8), (8, 7), (8, 24)]);
    }

    let swapped = wmf_mono_pattern_dib(0, [0x00ff_ffff, 0x0000_0000]);
    let brush = wmf_pattern_brush_record(3, &swapped);
    let pixels = decode_rgba(&wmf_pattern_patblt(brush, [8, 8, 16, 16]));
    for x in 8usize..24 {
        assert_eq!(
            pixels.get_pixel(x as u32, 12).0,
            if x % 2 == 0 {
                [0, 0, 0, 255]
            } else {
                [255, 255, 255, 255]
            },
            "swapped monochrome palette at x={x}"
        );
    }

    for top_down in [false, true] {
        for image_size in [0u32, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            let brush = wmf_pattern_brush_record(5, &dib);
            let pixels = decode_rgba(&wmf_pattern_patblt(brush, [8, 8, 16, 16]));
            for y in 0usize..16 {
                for x in 0usize..16 {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 8 + y as u32).0,
                        dib_crop_color(x % 4, y % 4),
                        "top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
            }
        }
    }
}

#[test]
fn wmf_create_pattern_brush_admits_windows_layouts_stride_and_lifecycle() {
    for (width, height, width_bytes) in [
        (4i16, 4i16, 2i16),
        (4, 4, 4),
        (8, 2, 4),
        (17, 2, 4),
        (17, 2, 6),
        (32, 4, 4),
        (33, 2, 6),
    ] {
        let pattern = vec![0x5a; width_bytes as usize * height as usize];
        let record = wmf_create_pattern_brush(width, height, width_bytes, &pattern);
        let placeable = wmf(std::slice::from_ref(&record), 1, 1);
        assert_eq!(
            inspect(&placeable).unwrap().primitive_work,
            usize::from(width as u16) * height as usize
        );
        let ordinary = recorded_frame_wmf(&[record], [0, 0, 96, 48]);
        assert!(inspect(&ordinary).is_ok());
    }

    let brush = wmf_create_pattern_brush(8, 8, 2, &[0; 16]);
    assert_wmf_rejected(&[
        brush.clone(),
        wmf_record(0x012d, &[0]),
        wmf_record(0x01f0, &[0]),
    ]);
    assert_wmf_rejected(&[
        brush.clone(),
        wmf_record(0x012d, &[0]),
        wmf_record(0x001e, &[]),
        wmf_record(0x012d, &[0x8000]),
        wmf_record(0x01f0, &[0]),
    ]);
    assert_wmf_ok(&[
        brush.clone(),
        wmf_record(0x012d, &[0]),
        wmf_record(0x012d, &[0x8000]),
        wmf_record(0x01f0, &[0]),
    ]);
    assert_wmf_ok(&[
        brush,
        wmf_palette_create(2, 0),
        wmf_palette_select(1),
        wmf_record(0x012d, &[0]),
    ]);
}

#[test]
fn wmf_create_pattern_brush_rejects_noncanonical_layouts_fields_and_limits() {
    let base = wmf_create_pattern_brush(8, 8, 2, &[0; 16]);
    let mut invalid = Vec::new();
    extend16(
        &mut invalid,
        &base,
        &[
            (6usize, 1u16),
            (6, 0xffff),
            (8, 0),
            (8, 0xffff),
            (8, 4097),
            (10, 0),
            (10, 0xffff),
            (10, 4097),
            (12, 0),
            (12, 1),
            (12, 0xffff),
        ],
    );
    extend8(
        &mut invalid,
        &base,
        &[(14usize, 0u8), (14, 2), (15, 0), (15, 4), (15, 8), (15, 24)],
    );
    for (width, height, width_bytes) in [
        (4i16, 4i16, 1i16),
        (17, 2, 2),
        (17, 2, 3),
        (17, 2, 5),
        (32, 4, 2),
        (33, 2, 4),
    ] {
        let pattern = vec![0; width_bytes as usize * height as usize];
        invalid.push(wmf_create_pattern_brush(
            width,
            height,
            width_bytes,
            &pattern,
        ));
    }

    let mut documented_layout = base.clone();
    documented_layout.drain(38..42);
    let words = (documented_layout.len() / 2) as u32;
    put32(&mut documented_layout, 0, words);
    invalid.push(documented_layout);

    let mut trailing = base.clone();
    trailing.extend_from_slice(&[0, 0]);
    let words = (trailing.len() / 2) as u32;
    put32(&mut trailing, 0, words);
    invalid.push(trailing);
    let mut truncated = base.clone();
    truncated.truncate(truncated.len() - 2);
    let words = (truncated.len() / 2) as u32;
    put32(&mut truncated, 0, words);
    invalid.push(truncated);
    assert_wmf_invalid(&invalid, 96, 48);

    let maximum = wmf_create_pattern_brush(256, 128, 32, &[0; 32 * 128]);
    assert_wmf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
    assert_wmf_rejected_at(&[maximum.clone(), maximum], 1, 1);
    let over = wmf_create_pattern_brush(257, 128, 34, &[0; 34 * 128]);
    assert_wmf_rejected_at(&[over], 1, 1);
    for (width, height, width_bytes) in [(4097i16, 1i16, 514i16), (1, 4097, 2)] {
        let oversized = wmf_create_pattern_brush(
            width,
            height,
            width_bytes,
            &vec![0; width_bytes as usize * height as usize],
        );
        assert_wmf_rejected_at(&[oversized], 1, 1);
    }

    let balanced = wmf_create_pattern_brush(8, 8, 2, &[0; 16]);
    assert_wmf_ok_at(std::slice::from_ref(&balanced), 1024, 1024);
    assert_wmf_rejected_at(&[balanced], 1025, 1024);
}

#[cfg(windows)]
#[test]
fn real_wmf_create_pattern_brush_renders_text_background_and_stride_pixels() {
    for with_palette in [false, true] {
        for (pattern, expected) in [
            (vec![0xff; 16], [255u8, 0, 0, 255]),
            (vec![0x00; 16], [0u8, 0, 255, 255]),
        ] {
            let brush = wmf_create_pattern_brush(8, 8, 2, &pattern);
            let pixels = decode_rgba(&wmf_create_pattern_patblt(
                brush,
                [8, 8, 16, 16],
                with_palette,
            ));
            assert_eq!(pixels.dimensions(), (96, 48));
            for y in 8u32..24 {
                for x in 8u32..24 {
                    assert_eq!(pixels.get_pixel(x, y).0, expected);
                }
            }
            assert_transparent_pixels(&pixels, &[(7u32, 8u32), (24, 8), (8, 7), (8, 24)]);
        }

        let brush = wmf_create_pattern_brush(8, 8, 2, &[0xaa; 16]);
        let pixels = decode_rgba(&wmf_create_pattern_patblt(
            brush,
            [8, 8, 16, 16],
            with_palette,
        ));
        for y in 8u32..24 {
            for x in 8u32..24 {
                assert_eq!(
                    pixels.get_pixel(x, y).0,
                    if x % 2 == 0 {
                        [255u8, 0, 0, 255]
                    } else {
                        [0u8, 0, 255, 255]
                    },
                    "alternating pattern at ({x}, {y})"
                );
            }
        }

        let stride_pattern = [0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00];
        let brush = wmf_create_pattern_brush(8, 2, 4, &stride_pattern);
        let pixels = decode_rgba(&wmf_create_pattern_patblt(
            brush,
            [8, 8, 16, 4],
            with_palette,
        ));
        for y in 8u32..12 {
            for x in 8u32..24 {
                assert_eq!(
                    pixels.get_pixel(x, y).0,
                    if y % 2 == 0 {
                        [255u8, 0, 0, 255]
                    } else {
                        [0u8, 0, 255, 255]
                    },
                    "wide stride pattern at ({x}, {y})"
                );
            }
        }
    }
}

#[test]
fn wmf_setrelabs_admits_only_the_exact_empty_record() {
    let record = wmf_record(0x0105, &[]);
    assert_wmf_work(std::slice::from_ref(&record), 1);
    assert!(inspect(&recorded_frame_wmf(&[record], [0, 0, 96, 48])).is_ok());
    for payload in [&[0, 0][..], &[0, 0, 0, 0][..]] {
        let invalid = wmf_byte_record(0x0105, payload);
        assert_wmf_rejected(&[invalid]);
    }
}

#[cfg(windows)]
#[test]
fn real_wmf_setrelabs_leaves_private_memory_pixels_unchanged() {
    let baseline = decode_rgba(&red_wmf());
    let drawing_records = vec![
        wmf_record(0x0105, &[]),
        wmf_record(0x02fc, &[0, 0xff, 0, 0]),
        wmf_record(0x012d, &[0]),
        wmf_record(0x012d, &[0x8008]),
        wmf_record(0x041b, &[40, 88, 8, 8]),
        wmf_record(0x012d, &[0x8000]),
        wmf_record(0x01f0, &[0]),
    ];
    let mut placeable_records = vec![
        wmf_record(0x0103, &[8]),
        wmf_record(0x020c, &[48, 96]),
        wmf_record(0x020e, &[48, 96]),
    ];
    placeable_records.extend(drawing_records.clone());
    let pixels = decode_wmf_rgba(&placeable_records, 96, 48);
    assert_eq!(pixels.as_raw(), baseline.as_raw());

    let bounds = [0, 0, 96, 48];
    let ordinary = recorded_frame_wmf(&drawing_records, bounds);
    let ordinary_pixels = decode_rgba(&ordinary);
    assert_eq!(ordinary_pixels.as_raw(), baseline.as_raw());
}

#[test]
fn wmf_text_records_admit_bounded_fonts_strings_and_work() {
    let font = wmf_font_record(b"Arial");
    assert_wmf_work(std::slice::from_ref(&font), 8);
    for stock_font in 0x800a..=0x8011 {
        assert_wmf_ok(&[wmf_record(0x012d, &[stock_font])]);
    }
    let mut charset_and_pitch = font.clone();
    charset_and_pitch[19] = 0xff;
    charset_and_pitch[23] = 0xff;
    assert_wmf_ok(&[charset_and_pitch]);

    for (escapement, orientation) in [
        (-3600i16, -3600i16),
        (-900, 900),
        (0, 0),
        (900, 0),
        (1800, 1800),
        (3600, 3600),
    ] {
        let mut rotating = font.clone();
        put16(&mut rotating, 10, escapement as u16);
        put16(&mut rotating, 12, orientation as u16);
        assert_wmf_work(std::slice::from_ref(&rotating), 8);
    }

    let text = wmf_text_out_record(i16::MIN, i16::MAX, b"Ab9");
    assert_wmf_work(std::slice::from_ref(&text), 20);
    assert_wmf_work(&[font.clone(), wmf_record(0x012d, &[0]), text.clone()], 28);

    for (options, rectangle) in [
        (0u16, None),
        (2, Some([8, 8, 80, 40])),
        (4, Some([i16::MIN, i16::MIN, i16::MAX, i16::MAX])),
        (6, Some([8, 8, 80, 40])),
    ] {
        let record = wmf_ext_text_out_record(10, 12, options, rectangle, b"Ab9");
        assert_wmf_work(&[record], 20);
    }

    let stable = [
        wmf_record(0x0103, &[8]),
        wmf_record(0x020b, &[0, 0]),
        wmf_record(0x020c, &[48, 96]),
        font,
        wmf_record(0x012d, &[0]),
        text,
    ];
    assert!(inspect(&recorded_frame_wmf(&stable, [0, 0, 96, 48])).is_ok());
    assert!(inspect(&recorded_frame_wmf(
        &[
            stable[0].clone(),
            stable[1].clone(),
            stable[2].clone(),
            stable[3].clone(),
            stable[4].clone(),
            stable[5].clone(),
            wmf_record(0x020b, &[1, 1]),
            stable[5].clone(),
        ],
        [0, 0, 96, 48],
    ))
    .is_err());
}

#[test]
fn wmf_ext_text_out_admits_optional_dx_arrays_without_extra_work() {
    let font = wmf_font_record(b"Arial");
    for (options, rectangle) in [
        (0u16, None),
        (2, Some([8, 8, 80, 40])),
        (4, Some([i16::MIN, i16::MIN, i16::MAX, i16::MAX])),
        (6, Some([8, 8, 80, 40])),
    ] {
        for (text, dx) in [
            (&b"Ab9"[..], &[10i16, 14, 12][..]),
            (&b"AB"[..], &[-4i16, 18][..]),
            (&b"A"[..], &[i16::MIN][..]),
            (&b"Ab9"[..], &[i16::MIN, 0, i16::MAX][..]),
        ] {
            let record = wmf_ext_text_out_dx_record(10, 12, options, rectangle, text, dx);
            assert_wmf_work(std::slice::from_ref(&record), 8 + 4 * text.len());
            assert_eq!(
                inspect(&recorded_frame_wmf(
                    &[font.clone(), wmf_record(0x012d, &[0]), record.clone()],
                    [0, 0, 96, 48],
                ))
                .unwrap()
                .primitive_work,
                16 + 4 * text.len()
            );
        }
    }
    let stable = [
        font,
        wmf_record(0x012d, &[0]),
        wmf_ext_text_out_dx_record(10, 12, 0, None, b"Ab9", &[10, 14, 12]),
    ];
    assert_eq!(
        inspect(&recorded_frame_wmf(&stable, [0, 0, 96, 48]))
            .unwrap()
            .primitive_work,
        28
    );
    let mut changed = stable.to_vec();
    changed.push(wmf_record(0x020b, &[1, 1]));
    let duplicate = changed[2].clone();
    changed.push(duplicate);
    assert!(inspect(&recorded_frame_wmf(&changed, [0, 0, 96, 48])).is_err());
}

#[test]
fn wmf_ext_text_out_rejects_partial_extra_dx_entries_and_invalid_fields() {
    let valid = wmf_ext_text_out_dx_record(10, 12, 0, None, b"Ab9", &[10, 14, 12]);
    let mut invalid = Vec::new();
    for removed in [2usize, 4] {
        let mut record = valid.clone();
        record.truncate(record.len() - removed);
        let words = (record.len() / 2) as u32;
        put32(&mut record, 0, words);
        invalid.push(record);
    }
    for added in [2usize, 4] {
        let mut record = valid.clone();
        record.resize(record.len() + added, 0);
        let words = (record.len() / 2) as u32;
        put32(&mut record, 0, words);
        invalid.push(record);
    }
    let mut even_short = wmf_ext_text_out_dx_record(10, 12, 0, None, b"AB", &[-4, 18]);
    even_short.truncate(even_short.len() - 2);
    let words = (even_short.len() / 2) as u32;
    put32(&mut even_short, 0, words);
    invalid.push(even_short);
    let mut even_long = wmf_ext_text_out_dx_record(10, 12, 0, None, b"AB", &[-4, 18]);
    even_long.resize(even_long.len() + 2, 0);
    let words = (even_long.len() / 2) as u32;
    put32(&mut even_long, 0, words);
    invalid.push(even_long);
    let mut single_extra = wmf_ext_text_out_dx_record(10, 12, 0, None, b"A", &[15]);
    single_extra.resize(single_extra.len() + 2, 0);
    let words = (single_extra.len() / 2) as u32;
    put32(&mut single_extra, 0, words);
    invalid.push(single_extra);
    let mut rect_short =
        wmf_ext_text_out_dx_record(10, 12, 2, Some([8, 8, 80, 40]), b"Ab9", &[10, 14, 12]);
    rect_short.truncate(rect_short.len() - 2);
    let words = (rect_short.len() / 2) as u32;
    put32(&mut rect_short, 0, words);
    invalid.push(rect_short);
    let mut bad_rectangle =
        wmf_ext_text_out_dx_record(10, 12, 2, Some([8, 8, 80, 40]), b"Ab9", &[10, 14, 12]);
    put16(&mut bad_rectangle, 18, 8);
    invalid.push(bad_rectangle);
    invalid.push(mutated8(&valid, 15, 0x01));
    let mut del_text = valid;
    del_text[16] = 0x7f;
    invalid.push(del_text);

    assert_wmf_invalid(&invalid, 96, 48);
}

#[test]
fn wmf_text_records_reject_invalid_fonts_layouts_and_lifecycles() {
    let font = wmf_font_record(b"Arial");
    let mut invalid = Vec::new();
    extend16_i32(
        &mut invalid,
        &font,
        &[
            (6usize, -4097i16),
            (6, 4097),
            (8, -1),
            (8, 4097),
            (10, 3601),
            (10, -3601),
            (10, i16::MAX),
            (12, 3601),
            (12, -3601),
            (12, i16::MIN),
            (14, -1),
            (14, 1001),
        ],
    );
    extend8(
        &mut invalid,
        &font,
        &[
            (16usize, 2u8),
            (17, 2),
            (18, 2),
            (20, 10),
            (21, 0x04),
            (21, 0xc0),
            (22, 6),
            (24, 1),
        ],
    );
    let mut unterminated = font.clone();
    unterminated[24..56].fill(b'X');
    invalid.push(unterminated);
    invalid.push(mutated8(&font, 30, b'X'));
    let mut trailing = font.clone();
    trailing.extend_from_slice(&[0, 0]);
    let words = (trailing.len() / 2) as u32;
    put32(&mut trailing, 0, words);
    invalid.push(trailing);
    let mut truncated = font.clone();
    truncated.truncate(truncated.len() - 2);
    let words = (truncated.len() / 2) as u32;
    put32(&mut truncated, 0, words);
    invalid.push(truncated);
    assert_wmf_invalid(&invalid, 96, 48);

    assert_wmf_rejected(&[
        font.clone(),
        wmf_record(0x012d, &[0]),
        wmf_record(0x01f0, &[0]),
    ]);
    assert_wmf_rejected(&[
        font.clone(),
        wmf_record(0x012d, &[0]),
        wmf_record(0x001e, &[]),
        wmf_record(0x012d, &[0x800d]),
        wmf_record(0x01f0, &[0]),
    ]);
    assert_wmf_ok(&[
        font.clone(),
        wmf_record(0x012d, &[0]),
        wmf_record(0x012d, &[0x800d]),
        wmf_record(0x01f0, &[0]),
    ]);
    assert_wmf_rejected(&[wmf_record(0x012d, &[0x8009])]);

    let mut full = vec![font.clone(); 256];
    let mut encoded = wmf(&full, 1, 1);
    put16(&mut encoded, 32, 256);
    assert_eq!(inspect(&encoded).unwrap().primitive_work, 2048);
    full.push(font);
    let mut encoded = wmf(&full, 1, 1);
    put16(&mut encoded, 32, 256);
    assert!(inspect(&encoded).is_err());

    let text = wmf_text_out_record(10, 12, b"Ab9");
    let mut invalid_text = vec![
        wmf_text_out_record(10, 12, b""),
        wmf_text_out_record(10, 12, b"A\x01C"),
        wmf_text_out_record(10, 12, b"A\x7fC"),
        wmf_text_out_record(10, 12, &vec![b'A'; 4097]),
    ];
    let mut trailing = text.clone();
    trailing.extend_from_slice(&[0, 0]);
    let words = (trailing.len() / 2) as u32;
    put32(&mut trailing, 0, words);
    invalid_text.push(trailing);
    let mut truncated = text;
    truncated.truncate(truncated.len() - 2);
    let words = (truncated.len() / 2) as u32;
    put32(&mut truncated, 0, words);
    invalid_text.push(truncated);

    let ext = wmf_ext_text_out_record(10, 12, 2, Some([8, 8, 80, 40]), b"Ab9");
    for options in [1u16, 8, 0x10, 0x80, 0xffff] {
        invalid_text.push(mutated16(&ext, 12, options));
    }
    invalid_text.push(wmf_ext_text_out_record(10, 12, 2, None, b"Ab9"));
    for rectangle in [[8, 8, 8, 40], [8, 8, 80, 8], [80, 8, 8, 40], [8, 40, 80, 8]] {
        invalid_text.push(wmf_ext_text_out_record(10, 12, 2, Some(rectangle), b"Ab9"));
    }
    invalid_text.push(wmf_ext_text_out_record(
        10,
        12,
        4,
        Some([8, 8, 80, 40]),
        b"",
    ));
    invalid_text.push(wmf_ext_text_out_record(
        10,
        12,
        2,
        Some([8, 8, 80, 40]),
        b"A\x00C",
    ));
    let mut trailing = ext.clone();
    trailing.extend_from_slice(&[0, 0]);
    let words = (trailing.len() / 2) as u32;
    put32(&mut trailing, 0, words);
    invalid_text.push(trailing);
    let mut truncated = ext;
    truncated.truncate(truncated.len() - 2);
    let words = (truncated.len() / 2) as u32;
    put32(&mut truncated, 0, words);
    invalid_text.push(truncated);
    assert_wmf_invalid(&invalid_text, 96, 48);
}

#[test]
fn wmf_text_records_enforce_aggregate_and_joint_work_limits() {
    let long = wmf_text_out_record(0, 0, &vec![b'A'; 4096]);
    assert_wmf_work_at(std::slice::from_ref(&long), 64, 48, 16392);
    assert_wmf_rejected_at(&[long.clone(), long], 64, 48);
    let long_text = vec![b'A'; 4096];
    let long_dx = vec![1i16; 4096];
    let long_dx_record = wmf_ext_text_out_dx_record(0, 0, 0, None, &long_text, &long_dx);
    assert_wmf_work_at(std::slice::from_ref(&long_dx_record), 64, 48, 16392);
    assert_wmf_rejected_at(&[long_dx_record.clone(), long_dx_record], 64, 48);

    let medium = wmf_text_out_record(0, 0, &vec![b'A'; 2048]);
    assert_wmf_work_at(
        &[medium.clone(), medium.clone(), medium.clone()],
        48,
        48,
        24600,
    );
    assert_wmf_rejected_at(
        &[medium.clone(), medium.clone(), medium.clone(), medium],
        48,
        48,
    );

    let wide = wmf_text_out_record(0, 0, &vec![b'A'; 1024]);
    assert_wmf_rejected_at(&[wide], 1024, 16);
}

#[cfg(windows)]
#[test]
fn real_wmf_text_records_render_in_private_memory() {
    let font = wmf_font_record(b"Arial");
    let plain = wmf_with_text_font(font.clone(), 2, 0, wmf_text_out_record(10, 12, b"ABCD"));
    let pixels = decode_rgba(&plain);
    assert_eq!(pixels.dimensions(), (96, 48));
    assert_text_rendered(&pixels, 8);

    let opaque = wmf_with_text_font(
        font,
        1,
        0x0000_ff00,
        wmf_ext_text_out_record(10, 12, 2, Some([8, 8, 80, 40]), b"Hg"),
    );
    let pixels = decode_rgba(&opaque);
    assert_opaque_text_box(&pixels, 8..80, 8..40);
}

#[cfg(windows)]
#[test]
fn real_wmf_font_rotation_matches_cardinal_geometry_in_private_memory() {
    fn render(escapement: i16, orientation: i16, extended: bool) -> (Vec<u8>, u32, u32) {
        let mut font = wmf_font_record(b"Arial");
        put16(&mut font, 10, escapement as u16);
        put16(&mut font, 12, orientation as u16);
        let text = if extended {
            wmf_ext_text_out_record(10, 12, 0, None, b"A B")
        } else {
            wmf_text_out_record(10, 12, b"A B")
        };
        let pixels = decode_rgba(&wmf_with_text_font(font, 1, 0, text));
        let visible: Vec<_> = pixels
            .enumerate_pixels()
            .filter(|(_, _, pixel)| pixel.0[3] != 0)
            .collect();
        assert!(!visible.is_empty(), "rotated WMF text must render");
        let min_x = visible.iter().map(|(x, _, _)| *x).min().unwrap();
        let max_x = visible.iter().map(|(x, _, _)| *x).max().unwrap();
        let min_y = visible.iter().map(|(_, y, _)| *y).min().unwrap();
        let max_y = visible.iter().map(|(_, y, _)| *y).max().unwrap();
        drop(visible);
        (pixels.into_raw(), max_x - min_x + 1, max_y - min_y + 1)
    }

    let baseline = render(0, 0, false);
    let quarter = render(900, 900, false);
    let half = render(1800, 1800, false);
    let three_quarters = render(-900, -900, false);
    assert!(baseline.1 > baseline.2);
    assert!(three_quarters.2 > three_quarters.1);
    assert_ne!(baseline.0, quarter.0);
    assert_ne!(baseline.1, quarter.1);
    assert_ne!(quarter.0, half.0);
    assert_ne!(half.0, three_quarters.0);
    assert_ne!(baseline.0, three_quarters.0);

    assert_eq!(quarter.0, render(900, 0, false).0);
    assert_eq!(baseline.0, render(0, 900, false).0);
    assert_eq!(baseline.0, render(3600, 3600, false).0);
    assert_eq!(baseline.0, render(-3600, -3600, false).0);
    assert_eq!(three_quarters.0, render(2700, 2700, false).0);
    assert_eq!(quarter.0, render(900, 900, true).0);
}

#[cfg(windows)]
#[test]
fn real_wmf_ext_text_out_dx_arrays_drive_private_memory_pixels() {
    let font = wmf_font_record(b"Arial");
    let render = |color: u32, options: u16, rectangle: Option<[i16; 4]>, dx: &[i16]| {
        decode_rgba(&wmf_with_text_font(
            font.clone(),
            1,
            color,
            wmf_ext_text_out_dx_record(10, 12, options, rectangle, b"Ab9", dx),
        ))
    };
    let plain = decode_rgba(&wmf_with_text_font(
        font.clone(),
        1,
        0,
        wmf_ext_text_out_record(10, 12, 0, None, b"Ab9"),
    ));
    let dx = render(0, 0, None, &[10, 14, 12]);
    assert_eq!(dx.dimensions(), (96, 48));
    assert_ne!(dx.as_raw(), plain.as_raw());
    assert_red_text_pixels(&dx, 8);
    let zeros = render(0, 0, None, &[0, 0, 0]);
    assert_ne!(zeros.as_raw(), plain.as_raw());
    assert_ne!(zeros.as_raw(), dx.as_raw());

    let opaque = render(0x0000_ff00, 2, Some([8, 8, 80, 40]), &[10, 14, 12]);
    assert_opaque_text_box(&opaque, 8..80, 8..40);

    let clipped = render(0, 4, Some([20, 8, 60, 40]), &[10, 14, 12]);
    assert_eq!(count_visible_pixels_in(&clipped, 0..20, 8..40), 0);
    assert!(count_red_text_pixels_in(&clipped, 20..60, 8..40) >= 5);

    let ordinary = decode_rgba(&recorded_frame_wmf(
        &[
            font,
            wmf_record(0x012d, &[0]),
            wmf_record(0x0209, &[0x00ff, 0]),
            wmf_record(0x0201, &[0, 0]),
            wmf_record(0x0102, &[1]),
            wmf_ext_text_out_dx_record(10, 12, 0, None, b"Ab9", &[10, 14, 12]),
        ],
        [0, 0, 96, 48],
    ));
    assert_eq!(ordinary, dx);
}

#[cfg(windows)]
#[test]
fn real_wmf_text_spacing_changes_text_and_preserves_ext_text_out_state() {
    let font = wmf_font_record(b"Arial");
    let text = b"A B C D";
    let character_extra = || wmf_record(0x0108, &[5]);
    let justification = || wmf_record(0x020a, &[3, 12]);
    let render = |spacing: &[Vec<u8>]| {
        decode_rgba(&wmf_with_text_font_and_spacing(
            font.clone(),
            1,
            0,
            spacing,
            wmf_text_out_record(10, 12, text),
        ))
    };
    let baseline = render(&[]);
    let extra = render(&[character_extra()]);
    let justified = render(&[justification()]);
    let combined = render(&[character_extra(), justification()]);
    for pixels in [&baseline, &extra, &justified, &combined] {
        assert_eq!(pixels.dimensions(), (96, 48));
        assert_red_text_pixels(pixels, 8);
    }
    assert_ne!(extra.as_raw(), baseline.as_raw());
    assert_ne!(justified.as_raw(), baseline.as_raw());
    assert_ne!(combined.as_raw(), baseline.as_raw());
    assert_ne!(combined.as_raw(), extra.as_raw());
    assert_ne!(combined.as_raw(), justified.as_raw());

    let ext_text = || wmf_ext_text_out_dx_record(10, 12, 2, Some([8, 8, 80, 40]), text, &[14; 7]);
    let render_ext = |spacing: &[Vec<u8>]| {
        decode_rgba(&wmf_with_text_font_and_spacing(
            font.clone(),
            1,
            0x0000_ff00,
            spacing,
            ext_text(),
        ))
    };
    let ext = render_ext(&[]);
    let ext_extra = render_ext(&[character_extra()]);
    let ext_combined = render_ext(&[character_extra(), justification()]);
    assert_ne!(ext_extra.as_raw(), ext.as_raw());
    assert_ne!(ext_combined.as_raw(), ext.as_raw());
    for pixels in [&ext, &ext_extra, &ext_combined] {
        assert_eq!(pixels.dimensions(), (96, 48));
        assert_opaque_text_box(pixels, 8..80, 8..40);
    }
}

#[test]
fn emf_text_records_admit_bounded_fonts_strings_and_work() {
    let font = emf_font_record("Arial");
    assert_emf_work_at(std::slice::from_ref(&font), 96, 48, 8);
    let empty_face = emf_font_record("");
    assert_emf_work_at(std::slice::from_ref(&empty_face), 96, 48, 8);
    for stock_font in 0x8000_000au32..=0x8000_0011 {
        assert_emf_ok_at(&[emf_record(37, &[stock_font as i32])], 96, 48);
    }
    let mut charset_and_pitch = font.clone();
    charset_and_pitch[35] = 0xff;
    charset_and_pitch[39] = 0xff;
    assert_emf_ok_at(&[charset_and_pitch], 96, 48);
    let mut named = font.clone();
    put16(&mut named, 104, 0x0046);
    put16(&mut named, 232, 0x0053);
    put16(&mut named, 296, 0x0052);
    assert_emf_ok_at(&[named], 96, 48);
    assert_emf_ok_at(&[emf_font_record(&"A".repeat(31))], 96, 48);

    let text = emf_ext_text_out_record(-1_000_000, 1_000_000, 0, None, "Ab9");
    assert_emf_work_at(std::slice::from_ref(&text), 96, 48, 20);
    assert_emf_work_at(
        &[font.clone(), emf_record(37, &[1]), text.clone()],
        96,
        48,
        28,
    );

    for (options, rectangle) in [
        (0u32, None),
        (0, Some([8, 8, 80, 40])),
        (0, Some([0, 0, -1, -1])),
        (0, Some([80, 8, 8, 40])),
        (0, Some([1_000_001, 0, 2, 1])),
        (2, Some([8, 8, 80, 40])),
        (4, Some([-1_000_000, -1_000_000, 1_000_000, 1_000_000])),
        (6, Some([8, 8, 80, 40])),
    ] {
        let record = emf_ext_text_out_record(10, 12, options, rectangle, "Ab9");
        assert_emf_work_at(&[record], 96, 48, 20);
    }

    let unicode = emf_ext_text_out_record(10, 12, 0, None, "A\u{1f600}");
    assert_emf_work_at(std::slice::from_ref(&unicode), 96, 48, 20);
    let mut padded = text.clone();
    padded[82] = 0xaa;
    padded[83] = 0x55;
    assert_emf_ok_at(&[padded], 96, 48);
    let mut extremes = text.clone();
    let dx_offset = extremes.len() - 12;
    put32(&mut extremes, dx_offset, (-4096i32) as u32);
    put32(&mut extremes, dx_offset + 8, 4096);
    assert_emf_ok_at(&[extremes], 96, 48);

    assert_emf_rejected_at(
        &[font.clone(), emf_record(37, &[1]), emf_record(40, &[1])],
        96,
        48,
    );
    assert_emf_ok_at(
        &[
            font.clone(),
            emf_record(37, &[1]),
            emf_record(37, &[0x8000_000au32 as i32]),
            emf_record(40, &[1]),
        ],
        96,
        48,
    );
    assert_emf_rejected_at(
        &[
            font.clone(),
            emf_record(37, &[1]),
            emf_record(33, &[]),
            emf_record(37, &[0x8000_000au32 as i32]),
            emf_record(40, &[1]),
        ],
        96,
        48,
    );
    assert_emf_ok_at(
        &[
            font.clone(),
            emf_record(37, &[1]),
            emf_record(33, &[]),
            emf_record(37, &[0x8000_000au32 as i32]),
            emf_record(34, &[-1]),
            emf_record(37, &[0x8000_000au32 as i32]),
            emf_record(40, &[1]),
        ],
        96,
        48,
    );
    assert_emf_rejected_at(&[path_record(59), font.clone(), path_record(60)], 96, 48);

    let mut full = Vec::new();
    for index in 1..=255u32 {
        full.push(mutated32(&font, 8, index));
    }
    let mut encoded = emf(&full, 1, 1);
    put16(&mut encoded, 56, 256);
    assert_eq!(inspect(&encoded).unwrap().primitive_work, 2040);
    full.push(mutated32(&font, 8, 256));
    let mut encoded = emf(&full, 1, 1);
    put16(&mut encoded, 56, 256);
    assert!(inspect(&encoded).is_err());
}

#[test]
fn emf_font_record_variants_admit_classic_layouts_and_lifecycles() {
    let layouts = [
        (EmfFontLayout::Short, 104usize),
        (EmfFontLayout::Panose, 332),
        (EmfFontLayout::ExDv(0), 368),
        (EmfFontLayout::ExDv(1), 372),
        (EmfFontLayout::ExDv(16), 432),
    ];
    let mut batch = Vec::new();
    for (index, (layout, length)) in layouts.iter().copied().enumerate() {
        let mut font = emf_font_variant_record("Arial", layout);
        assert_eq!(font.len(), length);
        if let EmfFontLayout::ExDv(axes) = layout {
            assert_eq!(axes, (length - 368) / 4);
            if axes > 0 {
                put32(&mut font, 368, i32::MIN as u32);
                put32(&mut font, 368 + (axes - 1) * 4, i32::MAX as u32);
            }
        }
        assert_emf_work_at(std::slice::from_ref(&font), 96, 48, 8);
        assert_emf_rejected_at(
            &[font.clone(), emf_record(37, &[1]), emf_record(40, &[1])],
            96,
            48,
        );
        assert_emf_ok_at(
            &[
                font.clone(),
                emf_record(37, &[1]),
                emf_record(37, &[0x8000_000au32 as i32]),
                emf_record(40, &[1]),
            ],
            96,
            48,
        );
        let mut batch_font = font;
        put32(&mut batch_font, 8, index as u32 + 1);
        batch.push(batch_font);
    }
    assert_emf_work_at(&batch, 96, 48, 40);

    for layout in [
        EmfFontLayout::Short,
        EmfFontLayout::Panose,
        EmfFontLayout::ExDv(0),
        EmfFontLayout::ExDv(16),
    ] {
        let empty_face = emf_font_variant_record("", layout);
        assert_emf_work_at(std::slice::from_ref(&empty_face), 96, 48, 8);
    }

    let mut opaque_panose = emf_font_variant_record("Arial", EmfFontLayout::Panose);
    for (index, byte) in opaque_panose[296..332].iter_mut().enumerate() {
        *byte = (index as u8).wrapping_mul(37).wrapping_add(0x5a);
    }
    assert_emf_work_at(std::slice::from_ref(&opaque_panose), 96, 48, 8);

    for layout in layouts.map(|(layout, _)| layout) {
        let font = emf_font_variant_record("Arial", layout);
        assert_emf_rejected_at(&[font.clone(), font.clone()], 96, 48);
        assert_emf_rejected_at(&[path_record(59), font, path_record(60)], 96, 48);
    }

    for (escapement, orientation) in [
        (-3600, -3600),
        (-900, 900),
        (0, 0),
        (900, 0),
        (1800, 1800),
        (3600, 3600),
    ] {
        let mut font = emf_font_record("Arial");
        put32(&mut font, 20, escapement as u32);
        put32(&mut font, 24, orientation as u32);
        assert_emf_work_at(std::slice::from_ref(&font), 96, 48, 8);
    }
}

#[test]
fn emf_font_record_variants_reject_invalid_layouts_fields_and_axes() {
    let mut invalid = Vec::new();
    for length in [
        100usize, 108, 328, 336, 348, 364, 365, 366, 367, 369, 370, 371, 373, 375, 436, 1080,
    ] {
        let template = if length < 332 {
            emf_font_variant_record("Arial", EmfFontLayout::Short)
        } else if length < 368 {
            emf_font_variant_record("Arial", EmfFontLayout::Panose)
        } else {
            emf_font_variant_record("Arial", EmfFontLayout::ExDv(16))
        };
        let mut record = template;
        record.resize(length, 0);
        put32(&mut record, 4, length as u32);
        invalid.push(record);
    }

    for layout in [EmfFontLayout::Short, EmfFontLayout::Panose] {
        let font = emf_font_variant_record("Arial", layout);
        extend32(
            &mut invalid,
            &font,
            &[
                (8usize, 0u32),
                (12, (-4097i32) as u32),
                (12, 4097),
                (16, (-1i32) as u32),
                (20, 3601),
                (20, (-3601i32) as u32),
                (20, i32::MAX as u32),
                (24, 3601),
                (24, (-3601i32) as u32),
                (24, i32::MIN as u32),
                (28, 1001),
            ],
        );
        extend8(
            &mut invalid,
            &font,
            &[
                (32usize, 2u8),
                (33, 2),
                (34, 2),
                (36, 10),
                (37, 4),
                (37, 0xc0),
                (38, 6),
            ],
        );
    }

    for (layout, offset, units) in [
        (EmfFontLayout::Short, 40usize, 32usize),
        (EmfFontLayout::Panose, 40, 32),
        (EmfFontLayout::Panose, 104, 64),
        (EmfFontLayout::Panose, 232, 32),
    ] {
        let font = emf_font_variant_record("Arial", layout);
        let mut unterminated = font.clone();
        for index in 0..units {
            put16(&mut unterminated, offset + index * 2, 0x0041);
        }
        invalid.push(unterminated);
        invalid.push(mutated16(&font, offset + (units - 1) * 2, 0x0058));
        for unit in [1u16, 0x7f, 0x85, 0xd800, 0xdc00] {
            invalid.push(mutated16(&font, offset, unit));
        }
    }

    for axes in [0usize, 1, 16] {
        let font = emf_font_variant_record("Arial", EmfFontLayout::ExDv(axes));
        invalid.push(mutated32(&font, 364, (axes + 1) as u32));
        if axes > 0 {
            let mut wrong = font;
            put32(&mut wrong, 364, (axes - 1) as u32);
            invalid.push(wrong);
        }
    }
    let mut bad_signature = emf_font_variant_record("Arial", EmfFontLayout::ExDv(1));
    put32(&mut bad_signature, 360, 0x0800_7665);
    invalid.push(bad_signature);
    let mut bad_script = emf_font_variant_record("Arial", EmfFontLayout::ExDv(1));
    put16(&mut bad_script, 296, 1);
    invalid.push(bad_script);
    let mut too_many_axes = emf_font_variant_record("Arial", EmfFontLayout::ExDv(16));
    put32(&mut too_many_axes, 364, 17);
    invalid.push(too_many_axes);

    assert_emf_invalid(&invalid, 96, 48);
}

#[test]
fn emf_text_records_reject_invalid_fonts_layouts_and_lifecycles() {
    let font = emf_font_record("Arial");
    let mut invalid = Vec::new();
    extend32(
        &mut invalid,
        &font,
        &[
            (12usize, (-4097i32) as u32),
            (12, 4097),
            (12, i32::MIN as u32),
            (16, (-1i32) as u32),
            (16, 4097),
            (20, 3601),
            (20, (-3601i32) as u32),
            (24, 3601),
            (24, (-3601i32) as u32),
            (28, (-1i32) as u32),
            (28, 1001),
            (8, 0),
            (8, 8),
            (8, i32::MAX as u32),
        ],
    );
    extend8(
        &mut invalid,
        &font,
        &[
            (32usize, 2u8),
            (33, 2),
            (34, 2),
            (36, 10),
            (37, 4),
            (37, 0xc0),
            (38, 6),
        ],
    );
    let mut unterminated_face = font.clone();
    for index in 0..32 {
        put16(&mut unterminated_face, 40 + index * 2, 0x0041);
    }
    invalid.push(unterminated_face);
    invalid.push(mutated16(&font, 52, 0x0041));
    for unit in [1u16, 0x7f, 0x85, 0xd800, 0xdc00] {
        invalid.push(mutated16(&font, 40, unit));
    }
    for (offset, units) in [(104usize, 64usize), (232, 32), (296, 32)] {
        let mut unterminated = font.clone();
        for index in 0..units {
            put16(&mut unterminated, offset + index * 2, 0x0041);
        }
        invalid.push(unterminated);
        invalid.push(mutated16(&font, offset + (units - 1) * 2, 0x0058));
        invalid.push(mutated16(&font, offset, 0x0001));
    }
    invalid.push(mutated32(&font, 360, 0));
    invalid.push(mutated32(&font, 364, 1));
    let mut trailing = font.clone();
    trailing.extend_from_slice(&[0; 4]);
    let size = trailing.len() as u32;
    put32(&mut trailing, 4, size);
    invalid.push(trailing);
    let mut truncated = font.clone();
    truncated.truncate(truncated.len() - 4);
    let size = truncated.len() as u32;
    put32(&mut truncated, 4, size);
    invalid.push(truncated);
    assert_emf_invalid(&invalid, 96, 48);
    let duplicate = font.clone();
    assert_emf_rejected_at(&[font.clone(), duplicate], 96, 48);
    for stock in [0x8000_0009u32, 0x8000_0012] {
        assert_emf_rejected_at(&[emf_record(37, &[stock as i32])], 96, 48);
    }

    let text = emf_ext_text_out_record(10, 12, 0, None, "Ab9");
    let mut invalid_text = vec![
        emf_ext_text_out_record(10, 12, 0, None, ""),
        emf_ext_text_out_record(10, 12, 0, None, "A\u{1}C"),
        emf_ext_text_out_record(10, 12, 0, None, "A\u{7f}C"),
        emf_ext_text_out_record(10, 12, 0, None, "A\u{85}C"),
        emf_ext_text_out_record(10, 12, 0, None, &"A".repeat(4097)),
        emf_ext_text_out_record(10, 12, 2, None, "Ab3"),
        emf_record(83, &[0; 20]),
    ];
    for bounds in [
        [8, 8, 8, 40],
        [80, 8, 8, 40],
        [8, 40, 80, 8],
        [1_000_001, 8, 80, 40],
    ] {
        let mut record = text.clone();
        for (index, value) in bounds.into_iter().enumerate() {
            put32(&mut record, 8 + index * 4, value as u32);
        }
        invalid_text.push(record);
    }
    for mode in [0u32, 2] {
        invalid_text.push(mutated32(&text, 24, mode));
    }
    for bits in [0.0f32, -1.0, f32::NAN, f32::INFINITY, 64.1] {
        for offset in [28usize, 32] {
            invalid_text.push(mutated32(&text, offset, bits.to_bits()));
        }
    }
    extend32_i32(
        &mut invalid_text,
        &text,
        &[
            (36usize, 1_000_001i32),
            (36, -1_000_001),
            (40, 1_000_001),
            (40, -1_000_001),
            (44, 0),
            (44, 4097),
            (52, 1),
            (52, 8),
            (52, 0x10),
            (52, 0x80),
            (52, 0x1000),
            (52, 0x2001),
            (52, 0x4000),
            (52, 0xffff_ffffu32 as i32),
            (48, 72),
            (48, 80),
        ],
    );
    for rectangle in [
        [8, 8, 8, 40],
        [80, 8, 8, 40],
        [8, 40, 80, 8],
        [1_000_001, 8, 80, 40],
    ] {
        invalid_text.push(emf_ext_text_out_record(10, 12, 2, Some(rectangle), "Ab3"));
    }
    let dx_offset = text.len() - 12;
    for offset in [72usize, dx_offset + 4, dx_offset - 2] {
        invalid_text.push(mutated32(&text, 72, offset as u32));
    }
    for advance in [-4097i32, 4097, i32::MIN, i32::MAX] {
        invalid_text.push(mutated32(&text, dx_offset, advance as u32));
    }
    for unit in [0u16, 1, 0x7f, 0x85, 0xd800, 0xdc00] {
        invalid_text.push(mutated16(&text, 76, unit));
    }
    let mut truncated = text;
    truncated.truncate(truncated.len() - 4);
    let size = truncated.len() as u32;
    put32(&mut truncated, 4, size);
    invalid_text.push(truncated);
    assert_emf_invalid(&invalid_text, 96, 48);
}

#[test]
fn emf_text_records_enforce_aggregate_and_joint_work_limits() {
    let long = emf_ext_text_out_record(0, 0, 0, None, &"A".repeat(4096));
    assert_emf_work_at(std::slice::from_ref(&long), 64, 48, 16392);
    assert_emf_rejected_at(&[long.clone(), long], 64, 48);

    let medium = emf_ext_text_out_record(0, 0, 0, None, &"A".repeat(2048));
    assert_emf_work_at(
        &[medium.clone(), medium.clone(), medium.clone()],
        48,
        48,
        24600,
    );
    assert_emf_rejected_at(
        &[medium.clone(), medium.clone(), medium.clone(), medium],
        48,
        48,
    );

    let wide = emf_ext_text_out_record(0, 0, 0, None, &"A".repeat(1024));
    assert_emf_rejected_at(&[wide], 1024, 16);
}

#[test]
fn emf_ansi_text_records_admit_bounded_strings_and_work() {
    let single = emf_ext_text_out_ansi_record(10, 12, 0, None, b"A");
    assert_emf_work_at(std::slice::from_ref(&single), 96, 48, 12);
    for (options, rectangle) in [
        (0u32, None),
        (0, Some([0, 0, -1, -1])),
        (0, Some([80, 8, 8, 40])),
        (0, Some([1_000_001, 0, 2, 1])),
        (2, Some([8, 8, 80, 40])),
        (4, Some([-1_000_000, -1_000_000, 1_000_000, 1_000_000])),
        (6, Some([8, 8, 80, 40])),
    ] {
        let record = emf_ext_text_out_ansi_record(10, 12, options, rectangle, b"Ab9");
        assert_emf_work_at(&[record], 96, 48, 20);
    }

    let high_bytes = emf_ext_text_out_ansi_record(10, 12, 0, None, &[b'A', 0x80, 0xff]);
    assert_emf_work_at(&[high_bytes], 96, 48, 20);
    let mut padded = emf_ext_text_out_ansi_record(10, 12, 0, None, b"Ab9");
    padded[79] = 0xaa;
    assert_emf_ok_at(std::slice::from_ref(&padded), 96, 48);
    let mut extremes = padded;
    let dx_offset = extremes.len() - 12;
    put32(&mut extremes, dx_offset, (-4096i32) as u32);
    put32(&mut extremes, dx_offset + 8, 4096);
    assert_emf_ok_at(&[extremes], 96, 48);

    let long = emf_ext_text_out_ansi_record(0, 0, 0, None, &vec![b'A'; 4096]);
    assert_emf_work_at(std::slice::from_ref(&long), 64, 48, 16392);
    assert_emf_rejected_at(&[long.clone(), long], 64, 48);
    let wide = emf_ext_text_out_ansi_record(0, 0, 0, None, &vec![b'A'; 1024]);
    assert_emf_rejected_at(&[wide], 1024, 16);
}

#[test]
fn emf_ansi_text_records_reject_invalid_strings_and_layouts() {
    let text = emf_ext_text_out_ansi_record(10, 12, 0, None, b"Ab3");
    let mut invalid = vec![
        emf_ext_text_out_ansi_record(10, 12, 0, None, b""),
        emf_ext_text_out_ansi_record(10, 12, 0, None, b"A\0C"),
        emf_ext_text_out_ansi_record(10, 12, 0, None, b"A\x01C"),
        emf_ext_text_out_ansi_record(10, 12, 0, None, b"A\x7fC"),
        emf_ext_text_out_ansi_record(10, 12, 0, None, &vec![b'A'; 4097]),
        emf_ext_text_out_ansi_record(10, 12, 2, None, b"Ab3"),
        emf_ext_text_out_ansi_record(1_000_001, 12, 0, None, b"Ab3"),
    ];
    extend32(
        &mut invalid,
        &text,
        &[
            (24usize, 2u32),
            (44, 4),
            (48, 77),
            (52, 8),
            (72, 79),
            (72, 84),
        ],
    );
    for advance in [-4097i32, 4097, i32::MIN, i32::MAX] {
        invalid.push(mutated32(&text, 80, advance as u32));
    }
    let mut truncated = text;
    truncated.truncate(truncated.len() - 4);
    let size = truncated.len() as u32;
    put32(&mut truncated, 4, size);
    invalid.push(truncated);

    assert_emf_invalid(&invalid, 96, 48);
}

#[test]
fn emf_ext_text_pdy_records_admit_paired_advances_and_ignored_rectangles() {
    for (kind, text) in [(84u32, b"A\0B\0".as_slice()), (83u32, b"AB".as_slice())] {
        for options in [0x2000u32, 0x2002, 0x2004, 0x2006] {
            let rectangle = (options & 0x0006 != 0).then_some([8, 8, 80, 40]);
            let record = emf_ext_text_out_record_bytes(
                kind,
                10,
                12,
                text,
                options,
                rectangle,
                &[18, -22, -10, 24],
            );
            assert_eq!(record.len(), 96);
            assert_emf_work_at(&[record], 96, 48, 16);
        }

        for rectangle in [
            Some([0, 0, -1, -1]),
            Some([-1; 4]),
            Some([8, 8, 8, 40]),
            Some([80, 8, 8, 40]),
            Some([1_000_001, 0, 2, 1]),
        ] {
            let record = emf_ext_text_out_record_bytes(
                kind,
                10,
                12,
                text,
                0x2000,
                rectangle,
                &[18, -22, 0, 0],
            );
            assert_emf_ok_at(&[record], 96, 48);
        }

        let extremes = emf_ext_text_out_record_bytes(
            kind,
            10,
            12,
            text,
            0x2000,
            None,
            &[-4096, 4096, 4096, -4096],
        );
        assert_emf_ok_at(&[extremes], 96, 48);

        let single_text = if kind == 84 {
            b"A\0".as_slice()
        } else {
            b"A".as_slice()
        };
        let single =
            emf_ext_text_out_record_bytes(kind, 10, 12, single_text, 0x2000, None, &[4096, -4096]);
        assert_emf_work_at(&[single], 96, 48, 12);

        let base =
            emf_ext_text_out_record_bytes(kind, 10, 12, text, 0x2000, None, &[18, -22, 123, 456]);
        let mut invalid = Vec::new();
        for slot in 0..4 {
            for value in [-4097i32, 4097, i32::MIN, i32::MAX] {
                invalid.push(mutated32(&base, 80 + slot * 4, value as u32));
            }
        }
        for offset in [72u32, 76, 84, 92] {
            invalid.push(mutated32(&base, 72, offset));
        }
        for keep in [92usize, 88] {
            let mut record = base.clone();
            record.truncate(keep);
            put32(&mut record, 4, keep as u32);
            invalid.push(record);
        }
        invalid.push(mutated32(&base, 52, 0x2002));
        assert_emf_invalid(&invalid, 96, 48);
    }
}

#[test]
fn emf_poly_text_pdy_records_admit_mixed_buffers_and_reject_malformed_advances() {
    let read_i32 = |record: &[u8], offset: usize| {
        i32::from_le_bytes(record[offset..offset + 4].try_into().unwrap())
    };
    let ansi = emf_poly_text_out_record_with_advances(
        96,
        &[
            (
                10,
                12,
                0x2000,
                None,
                b"AB".to_vec(),
                vec![18, -22, 123, 456],
            ),
            (40, 28, 0, None, b"C".to_vec(), vec![14]),
        ],
    );
    assert_eq!(ansi.len(), 144);
    assert_eq!(read_i32(&ansi, 52), 120);
    assert_eq!(read_i32(&ansi, 76), 124);
    assert_eq!(read_i32(&ansi, 92), 122);
    assert_eq!(read_i32(&ansi, 116), 140);
    for (offset, value) in [
        (124usize, 18i32),
        (128, -22),
        (132, 123),
        (136, 456),
        (140, 14),
    ] {
        assert_eq!(read_i32(&ansi, offset), value);
    }
    let mut padded = ansi.clone();
    padded[123] = 0xaa;
    assert_emf_work_at(&[padded], 96, 48, 20);

    let unicode = emf_poly_text_out_record_with_advances(
        97,
        &[
            (
                10,
                12,
                0x2006,
                Some([8, 8, 80, 40]),
                b"A\0B\0".to_vec(),
                vec![18, -22, 123, 456],
            ),
            (40, 28, 0, None, b"C\0".to_vec(), vec![14]),
        ],
    );
    assert_eq!(unicode.len(), 148);
    assert_emf_work_at(&[unicode], 96, 48, 20);

    let max_text = "A".repeat(4096);
    let max_unicode = max_text
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    let maximum = emf_poly_text_out_record_with_advances(
        97,
        &[(0, 0, 0x2000, None, max_unicode, vec![0; 8192])],
    );
    assert_emf_work_at(std::slice::from_ref(&maximum), 64, 48, 16392);
    assert_emf_rejected_at(&[maximum.clone(), maximum], 64, 48);

    let base = emf_poly_text_out_record_with_advances(
        97,
        &[(
            10,
            12,
            0x2000,
            None,
            b"A\0B\0".to_vec(),
            vec![18, -22, 123, 456],
        )],
    );
    assert_eq!(base.len(), 100);
    let mut invalid = Vec::new();
    for slot in 0..4 {
        for value in [-4097i32, 4097, i32::MIN, i32::MAX] {
            invalid.push(mutated32(&base, 84 + slot * 4, value as u32));
        }
    }
    for offset in [80u32, 88, 92] {
        invalid.push(mutated32(&base, 76, offset));
    }
    let mut truncated = base.clone();
    truncated.truncate(96);
    put32(&mut truncated, 4, 96);
    invalid.push(truncated);
    let mut opaque_without_rectangle = base;
    put32(&mut opaque_without_rectangle, 56, 0x2002);
    invalid.push(opaque_without_rectangle);

    let mut short_unicode = emf_poly_text_out_record(&[(10, 12, 0, None, "AB")]);
    put32(&mut short_unicode, 56, 0x2000);
    invalid.push(short_unicode);
    let mut short_ansi = emf_poly_text_out_ansi_record(&[(10, 12, 0, None, b"AB")]);
    put32(&mut short_ansi, 56, 0x2000);
    invalid.push(short_ansi);

    assert_emf_invalid(&invalid, 96, 48);
}

#[test]
fn emf_small_text_records_admit_bounded_layouts_and_work() {
    let unicode = emf_small_text_out_record(0, "ABCD");
    assert_eq!(unicode.len(), 60);
    assert_emf_work_at(std::slice::from_ref(&unicode), 96, 48, 24);
    let no_rectangle = emf_small_text_out_record(0x0100, "ABCD");
    assert_eq!(no_rectangle.len(), 44);
    assert_emf_work_at(&[no_rectangle], 96, 48, 24);
    let small = emf_small_text_out_small_record(0x0200, b"ABCD");
    assert_eq!(small.len(), 56);
    assert_emf_work_at(&[small], 96, 48, 24);
    let small_no_rectangle = emf_small_text_out_small_record(0x0300, b"ABCD");
    assert_eq!(small_no_rectangle.len(), 40);
    assert_emf_work_at(&[small_no_rectangle], 96, 48, 24);

    for extra in [0u32, 2, 4, 6] {
        for option in [extra, extra | 0x0200] {
            let text = if option & 0x0200 != 0 {
                emf_small_text_out_small_record(option, b"Ab9")
            } else {
                emf_small_text_out_record(option, "Ab9")
            };
            assert_emf_work_at(&[text], 96, 48, 20);
        }
    }
    for option in [0x0100u32, 0x0300] {
        let text = if option & 0x0200 != 0 {
            emf_small_text_out_small_record(option, b"Ab9")
        } else {
            emf_small_text_out_record(option, "Ab9")
        };
        assert_emf_work_at(&[text], 96, 48, 20);
    }

    let emoji = emf_small_text_out_record(0, "A\u{1f600}");
    assert_eq!(emoji.len(), 60);
    assert_emf_work_at(&[emoji], 96, 48, 20);
    let high = emf_small_text_out_small_record(0x0200, &[b'A', 0xa0, 0xff]);
    assert_emf_work_at(&[high], 96, 48, 20);

    let mut padded = emf_small_text_out_record(0, "A");
    assert_eq!(padded.len(), 56);
    padded[54] = 0xaa;
    padded[55] = 0x55;
    assert_emf_ok_at(&[padded], 96, 48);

    let mut extremes = emf_small_text_out_record(0x0100, "A");
    put32(&mut extremes, 8, (-1_000_000i32) as u32);
    put32(&mut extremes, 12, 1_000_000);
    assert_emf_ok_at(&[extremes], 96, 48);
}

#[test]
fn emf_small_text_records_reject_invalid_options_bounds_strings_and_padding() {
    let base = emf_small_text_out_record(0, "AB");
    let mut invalid = vec![emf_record(108, &[0; 6])];
    extend32_i32(
        &mut invalid,
        &base,
        &[
            (8usize, 1_000_001i32),
            (12, -1_000_001),
            (16, 0),
            (16, 4097),
            (20, 1),
            (20, 8),
            (20, 0x10),
            (20, 0x80),
            (20, 0x2000),
            (20, 0x2200),
            (20, 0x400),
            (20, 0x0102),
            (20, 0x0104),
            (20, 0x0106),
            (20, u32::MAX as i32),
            (24, 0),
            (24, 2),
        ],
    );
    for bits in [0.0f32, -1.0, f32::NAN, f32::INFINITY, 64.1] {
        for offset in [28usize, 32] {
            invalid.push(mutated32(&base, offset, bits.to_bits()));
        }
    }
    for bounds in [
        [8, 8, 8, 40],
        [80, 8, 8, 40],
        [8, 40, 80, 8],
        [1_000_001, 8, 80, 40],
    ] {
        let mut record = base.clone();
        for (index, value) in bounds.into_iter().enumerate() {
            put32(&mut record, 36 + index * 4, value as u32);
        }
        invalid.push(record);
    }
    for unit in [0u16, 1, 0x7f, 0x85, 0x9f, 0xd800, 0xdc00] {
        invalid.push(mutated16(&base, 52, unit));
    }
    let ansi = emf_small_text_out_small_record(0x0200, b"AB");
    for byte in [0u8, 1, 0x1f, 0x7f, 0x80, 0x9f] {
        invalid.push(mutated8(&ansi, 52, byte));
    }
    let mut trailing = base.clone();
    trailing.extend_from_slice(&[0; 4]);
    let size = trailing.len() as u32;
    put32(&mut trailing, 4, size);
    invalid.push(trailing);
    let mut truncated = base.clone();
    truncated.truncate(truncated.len() - 4);
    let size = truncated.len() as u32;
    put32(&mut truncated, 4, size);
    invalid.push(truncated);
    let mut unexpected_rectangle = emf_small_text_out_record(0x0100, "AB");
    unexpected_rectangle.extend_from_slice(&[0; 8]);
    let size = unexpected_rectangle.len() as u32;
    put32(&mut unexpected_rectangle, 4, size);
    invalid.push(unexpected_rectangle);
    let missing_rectangle = emf_small_text_out_record(0x0100, "AB");
    let mut missing_rectangle = missing_rectangle;
    put32(&mut missing_rectangle, 20, 0);
    invalid.push(missing_rectangle);

    assert_emf_invalid(&invalid, 96, 48);
}

#[test]
fn emf_small_text_records_enforce_aggregate_and_joint_work_limits() {
    let long_text = "A".repeat(4096);
    let long = emf_small_text_out_record(0, long_text.as_str());
    assert_emf_work_at(std::slice::from_ref(&long), 64, 48, 16392);
    assert_emf_rejected_at(&[long.clone(), long], 64, 48);

    let wide_text = "A".repeat(1024);
    let wide = emf_small_text_out_record(0, wide_text.as_str());
    assert_emf_rejected_at(&[wide], 1024, 16);
}

#[test]
fn emf_poly_text_records_admit_bounded_batches_and_work() {
    let unicode = emf_poly_text_out_record(&[
        (10, 10, 0, None, "AB"),
        (12, 28, 2, Some([8, 24, 80, 44]), "CD"),
    ]);
    assert_eq!(unicode.len(), 144);
    assert_emf_work_at(std::slice::from_ref(&unicode), 96, 48, 24);

    let ansi = emf_poly_text_out_ansi_record(&[
        (10, 10, 0, None, b"AB"),
        (12, 28, 2, Some([8, 24, 80, 44]), b"CD"),
    ]);
    assert_eq!(ansi.len(), 140);
    assert_emf_work_at(&[ansi], 96, 48, 24);

    let odd_ansi =
        emf_poly_text_out_ansi_record(&[(10, 10, 0, None, b"A"), (12, 28, 0, None, b"BC")]);
    assert_eq!(odd_ansi.len(), 136);
    assert_emf_work_at(&[odd_ansi], 96, 48, 20);
    let high_ansi = emf_poly_text_out_ansi_record(&[
        (10, 10, 0, None, &[b'A', 0x80, 0xff]),
        (12, 28, 0, None, b"Hg"),
    ]);
    assert_emf_work_at(&[high_ansi], 96, 48, 28);
    let emoji = emf_poly_text_out_record(&[(10, 10, 0, None, "A\u{1f600}")]);
    assert_emf_work_at(&[emoji], 96, 48, 20);
    for (options, rectangle) in [
        (0u32, None),
        (0, Some([8, 8, 80, 40])),
        (0, Some([0, 0, -1, -1])),
        (0, Some([80, 8, 8, 40])),
        (0, Some([1_000_001, 0, 2, 1])),
        (2, Some([8, 8, 80, 40])),
        (4, Some([-1_000_000, -1_000_000, 1_000_000, 1_000_000])),
        (6, Some([8, 8, 80, 40])),
    ] {
        let record = emf_poly_text_out_record(&[(10, 12, options, rectangle, "Ab9")]);
        assert_emf_work_at(&[record], 96, 48, 20);
    }

    let mut extremes = emf_poly_text_out_record(&[(-1_000_000, 1_000_000, 0, None, "AB")]);
    let dx_offset = (80 + 4 + 3) & !3;
    put32(&mut extremes, dx_offset, (-4096i32) as u32);
    put32(&mut extremes, dx_offset + 4, 4096);
    assert_emf_ok_at(&[extremes], 96, 48);

    let mut padded = emf_poly_text_out_ansi_record(&[(10, 12, 0, None, b"A")]);
    padded[81] = 0xaa;
    padded[82] = 0x55;
    assert_emf_ok_at(&[padded], 96, 48);

    let many: Vec<EmfPolyTextOwnedEntry> = (0..64)
        .map(|index| (index, 0, 0u32, None, b"A".to_vec()))
        .collect();
    let many = emf_poly_text_out_record_bytes(96, &many);
    assert_eq!(many.len(), 2920);
    assert_emf_work_at(&[many], 96, 48, 264);
}

#[test]
fn emf_poly_text_records_reject_invalid_metadata_entries_and_layouts() {
    let base = emf_poly_text_out_record(&[(10, 12, 0, None, "AB"), (10, 28, 0, None, "CD")]);
    let mut invalid = vec![emf_record(96, &[0; 6])];
    extend32_i32(
        &mut invalid,
        &base,
        &[
            (8usize, -1_000_001i32),
            (8, 80),
            (12, 40),
            (8, 1_000_001),
            (24, 0),
            (24, 2),
            (36, 0),
            (36, 3),
            (36, 65),
            (36, u32::MAX as i32),
        ],
    );
    let mut single_table_string = base.clone();
    put32(&mut single_table_string, 36, 1);
    single_table_string[60..64].copy_from_slice(b"A\0B\0");
    put32(&mut single_table_string, 52, 60);
    invalid.push(single_table_string);
    for bounds in [
        [8, 8, 8, 40],
        [80, 8, 8, 40],
        [8, 40, 80, 8],
        [1_000_001, 8, 80, 40],
    ] {
        let mut record = base.clone();
        for (index, value) in bounds.into_iter().enumerate() {
            put32(&mut record, 8 + index * 4, value as u32);
        }
        invalid.push(record);
    }
    for bits in [0.0f32, -1.0, f32::NAN, f32::INFINITY, 64.1] {
        for offset in [28usize, 32] {
            invalid.push(mutated32(&base, offset, bits.to_bits()));
        }
    }
    extend32_i32(
        &mut invalid,
        &base,
        &[
            (40usize, 1_000_001i32),
            (44, -1_000_001),
            (44, 1_000_001),
            (48, 0),
            (48, 4097),
            (52, 121),
            (52, 124),
            (52, 100),
            (56, 8),
            (56, 0x10),
            (56, 0x2001),
            (56, 0x4000),
            (56, 2),
            (76, 132),
            (76, 124),
            (76, 127),
            (92, 127),
            (92, 128),
            (116, 140),
            (116, 132),
        ],
    );
    for rectangle in [
        [8, 8, 8, 40],
        [80, 8, 8, 40],
        [8, 40, 80, 8],
        [1_000_001, 8, 80, 40],
    ] {
        let mut record = base.clone();
        put32(&mut record, 56, 2);
        for (index, value) in rectangle.into_iter().enumerate() {
            put32(&mut record, 60 + index * 4, value as u32);
        }
        invalid.push(record);
    }
    extend32_i32(
        &mut invalid,
        &base,
        &[
            (128usize, -4097i32),
            (132, 4097),
            (136, i32::MIN),
            (140, i32::MAX),
        ],
    );
    for unit in [0u16, 1, 0x7f, 0x85, 0xd800, 0xdc00] {
        invalid.push(mutated16(&base, 120, unit));
    }
    let mut truncated = base.clone();
    truncated.truncate(truncated.len() - 4);
    let size = truncated.len() as u32;
    put32(&mut truncated, 4, size);
    invalid.push(truncated);

    let ansi = emf_poly_text_out_ansi_record(&[(10, 12, 0, None, b"AB"), (10, 28, 0, None, b"CD")]);
    for byte in [0u8, 1, 0x7f] {
        invalid.push(mutated8(&ansi, 120, byte));
    }

    let long_left = "A".repeat(4096);
    let over_total =
        emf_poly_text_out_record(&[(0, 0, 0, None, long_left.as_str()), (0, 0, 0, None, "B")]);
    invalid.push(over_total);
    let too_many: Vec<_> = (0..65)
        .map(|index| (index, 0, 0u32, None, b"A".to_vec()))
        .collect();
    invalid.push(emf_poly_text_out_record_bytes(96, &too_many));

    assert_emf_invalid(&invalid, 96, 48);
}

#[test]
fn emf_text_records_admit_disjoint_payloads_after_header_and_table() {
    let canonical = emf_ext_text_out_record(10, 12, 0, None, "ABCD");
    assert_eq!(canonical.len(), 100);
    let mut reordered = vec![0x5a; 120];
    reordered[..76].copy_from_slice(&canonical[..76]);
    reordered[84..100].copy_from_slice(&canonical[84..100]);
    reordered[104..112].copy_from_slice(&canonical[76..84]);
    let reordered_len = reordered.len() as u32;
    put32(&mut reordered, 4, reordered_len);
    put32(&mut reordered, 48, 104);
    put32(&mut reordered, 72, 84);
    assert_emf_work_at(std::slice::from_ref(&reordered), 96, 48, 24);

    let ansi_base = emf_ext_text_out_ansi_record(10, 12, 0, None, b"AB");
    assert_eq!(ansi_base.len(), 88);
    let mut ansi = vec![0x6b; 116];
    ansi[..76].copy_from_slice(&ansi_base[..76]);
    ansi[80..88].copy_from_slice(&ansi_base[80..88]);
    ansi[101..103].copy_from_slice(&ansi_base[76..78]);
    let ansi_len = ansi.len() as u32;
    put32(&mut ansi, 4, ansi_len);
    put32(&mut ansi, 48, 101);
    put32(&mut ansi, 72, 80);
    assert_emf_work_at(std::slice::from_ref(&ansi), 96, 48, 16);

    let pdy_base =
        emf_ext_text_out_record_bytes(84, 10, 12, b"A\0B\0", 0x2000, None, &[18, -22, 123, 456]);
    assert_eq!(pdy_base.len(), 96);
    let mut pdy = vec![0x77; 112];
    pdy[..76].copy_from_slice(&pdy_base[..76]);
    pdy[84..100].copy_from_slice(&pdy_base[80..96]);
    pdy[100..104].copy_from_slice(&pdy_base[76..80]);
    let pdy_len = pdy.len() as u32;
    put32(&mut pdy, 4, pdy_len);
    put32(&mut pdy, 48, 100);
    put32(&mut pdy, 72, 84);
    assert_emf_work_at(std::slice::from_ref(&pdy), 96, 48, 16);

    let poly_base = emf_poly_text_out_record(&[(10, 12, 0, None, "AB"), (46, 12, 0, None, "CD")]);
    assert_eq!(poly_base.len(), 144);
    let mut poly = vec![0x3c; 164];
    poly[..120].copy_from_slice(&poly_base[..120]);
    poly[124..132].copy_from_slice(&poly_base[136..144]);
    poly[136..140].copy_from_slice(&poly_base[120..124]);
    poly[140..144].copy_from_slice(&poly_base[124..128]);
    poly[148..156].copy_from_slice(&poly_base[128..136]);
    let poly_len = poly.len() as u32;
    put32(&mut poly, 4, poly_len);
    put32(&mut poly, 52, 136);
    put32(&mut poly, 76, 148);
    put32(&mut poly, 92, 140);
    put32(&mut poly, 116, 124);
    assert_emf_work_at(std::slice::from_ref(&poly), 96, 48, 24);

    let mut single_poly = poly_base.clone();
    put32(&mut single_poly, 36, 1);
    assert_emf_work_at(std::slice::from_ref(&single_poly), 96, 48, 16);

    let ansi_poly_base = emf_poly_text_out_ansi_record(&[(10, 12, 0, None, b"AB")]);
    assert_eq!(ansi_poly_base.len(), 92);
    let mut ansi_poly = vec![0x4d; 108];
    ansi_poly[..80].copy_from_slice(&ansi_poly_base[..80]);
    ansi_poly[84..92].copy_from_slice(&ansi_poly_base[84..92]);
    ansi_poly[97..99].copy_from_slice(&ansi_poly_base[80..82]);
    let ansi_poly_len = ansi_poly.len() as u32;
    put32(&mut ansi_poly, 4, ansi_poly_len);
    put32(&mut ansi_poly, 52, 97);
    put32(&mut ansi_poly, 76, 84);
    assert_emf_work_at(std::slice::from_ref(&ansi_poly), 96, 48, 16);

    let mut invalid = Vec::new();

    let mut below_header = canonical.clone();
    below_header[56..64].copy_from_slice(b"A\0B\0C\0D\0");
    put32(&mut below_header, 48, 56);
    invalid.push(below_header);

    let mut overlap_single = emf_ext_text_out_ansi_record(10, 12, 0, None, &[0xff, 0xff]);
    overlap_single[78] = 0xff;
    overlap_single[79] = 0xff;
    put32(&mut overlap_single, 72, 76);
    invalid.push(overlap_single);

    let mut below_table = ansi_poly_base;
    below_table[60..62].copy_from_slice(b"AB");
    put32(&mut below_table, 52, 60);
    invalid.push(below_table);

    let mut overlap_poly = emf_poly_text_out_record_with_advances(
        96,
        &[(10, 12, 0, None, vec![0xffu8, 0xff], vec![-1, 5])],
    );
    put32(&mut overlap_poly, 52, 84);
    invalid.push(overlap_poly);

    assert_emf_invalid(&invalid, 96, 48);
}

#[test]
fn emf_poly_text_records_enforce_aggregate_and_joint_work_limits() {
    let left = "A".repeat(2048);
    let right = "B".repeat(2048);
    let batch = emf_poly_text_out_record(&[
        (0, 0, 0, None, left.as_str()),
        (0, 0, 0, None, right.as_str()),
    ]);
    assert_emf_work_at(std::slice::from_ref(&batch), 64, 48, 16392);
    assert_emf_rejected_at(&[batch.clone(), batch], 64, 48);

    let wide_text = "A".repeat(1024);
    let wide = emf_poly_text_out_record(&[(0, 0, 0, None, wide_text.as_str())]);
    assert_emf_rejected_at(&[wide], 1024, 16);
}

#[cfg(windows)]
#[test]
fn real_emf_poly_text_records_render_in_private_memory() {
    for unicode in [true, false] {
        let record = if unicode {
            emf_poly_text_out_record(&[(10, 12, 0, None, "AB"), (46, 12, 0, None, "CD")])
        } else {
            emf_poly_text_out_ansi_record(&[(10, 12, 0, None, b"AB"), (46, 12, 0, None, b"CD")])
        };
        let pixels = decode_rgba(&emf_with_text_font(emf_font_record("Arial"), 2, 0, record));
        assert_eq!(pixels.dimensions(), (97, 49));
        let left = count_red_text_pixels_in(&pixels, 0..42, 0..49);
        let right = count_red_text_pixels_in(&pixels, 42..97, 0..49);
        assert!(left >= 5, "first poly-text entry did not render: {left}");
        assert!(right >= 5, "second poly-text entry did not render: {right}");
    }

    let opaque = emf_poly_text_out_ansi_record(&[
        (10, 12, 0, None, b"A"),
        (46, 12, 2, Some([40, 8, 80, 40]), b"Hg"),
    ]);
    let pixels = decode_rgba(&emf_with_text_font(
        emf_font_record("Arial"),
        1,
        0x0000_ff00,
        opaque,
    ));
    assert_opaque_text_box(&pixels, 40..80, 8..40);
}

#[cfg(windows)]
#[test]
fn real_emf_reordered_text_payloads_match_canonical_pixels_in_private_memory() {
    let font = emf_font_record("Arial");

    let canonical = emf_ext_text_out_record(10, 12, 0, None, "ABCD");
    let mut reordered = vec![0x5a; 120];
    reordered[..76].copy_from_slice(&canonical[..76]);
    reordered[84..100].copy_from_slice(&canonical[84..100]);
    reordered[104..112].copy_from_slice(&canonical[76..84]);
    let reordered_len = reordered.len() as u32;
    put32(&mut reordered, 4, reordered_len);
    put32(&mut reordered, 48, 104);
    put32(&mut reordered, 72, 84);
    assert_emf_ok_at(std::slice::from_ref(&reordered), 96, 48);
    let baseline = decode_rgba(&emf_with_text_font(font.clone(), 2, 0, canonical));
    assert_eq!(baseline.dimensions(), (97, 49));
    assert_text_rendered(&baseline, 8);
    let actual = decode_rgba(&emf_with_text_font(font.clone(), 2, 0, reordered));
    assert_eq!(actual, baseline);

    let canonical_poly =
        emf_poly_text_out_record(&[(10, 12, 0, None, "AB"), (46, 12, 0, None, "CD")]);
    let mut poly = vec![0x3c; 164];
    poly[..120].copy_from_slice(&canonical_poly[..120]);
    poly[124..132].copy_from_slice(&canonical_poly[136..144]);
    poly[136..140].copy_from_slice(&canonical_poly[120..124]);
    poly[140..144].copy_from_slice(&canonical_poly[124..128]);
    poly[148..156].copy_from_slice(&canonical_poly[128..136]);
    let poly_len = poly.len() as u32;
    put32(&mut poly, 4, poly_len);
    put32(&mut poly, 52, 136);
    put32(&mut poly, 76, 148);
    put32(&mut poly, 92, 140);
    put32(&mut poly, 116, 124);
    assert_emf_ok_at(std::slice::from_ref(&poly), 96, 48);
    let baseline_poly = decode_rgba(&emf_with_text_font(font.clone(), 2, 0, canonical_poly));
    assert_text_rendered(&baseline_poly, 8);
    let actual_poly = decode_rgba(&emf_with_text_font(font, 2, 0, poly));
    assert_eq!(actual_poly, baseline_poly);
}

#[cfg(windows)]
#[test]
fn real_emf_small_text_records_render_in_private_memory() {
    for (options, small) in [
        (0u32, false),
        (0x0100, false),
        (0x0200, true),
        (0x0300, true),
    ] {
        let record = if small {
            emf_small_text_out_small_record(options, b"ABCD")
        } else {
            emf_small_text_out_record(options, "ABCD")
        };
        let pixels = decode_rgba(&emf_with_text_font(emf_font_record("Arial"), 2, 0, record));
        assert_eq!(pixels.dimensions(), (97, 49));
        assert_text_rendered(&pixels, 8);
    }

    let opaque = emf_small_text_out_small_record(0x0202, b"Hg");
    let pixels = decode_rgba(&emf_with_text_font(
        emf_font_record("Arial"),
        1,
        0x0000_ff00,
        opaque,
    ));
    assert_opaque_text_box(&pixels, 8..80, 8..40);
}

#[cfg(windows)]
#[test]
fn real_emf_font_rotation_renders_cardinal_geometry_in_private_memory() {
    fn render(escapement: i32, orientation: i32) -> (Vec<u8>, u32, u32) {
        let mut font = emf_font_record("Arial");
        put32(&mut font, 20, escapement as u32);
        put32(&mut font, 24, orientation as u32);
        let pixels = decode_rgba(&emf_with_text_font(
            font,
            1,
            0,
            emf_small_text_out_record(0x0100, "A B"),
        ));
        let visible: Vec<_> = pixels
            .enumerate_pixels()
            .filter(|(_, _, pixel)| pixel.0[3] != 0)
            .collect();
        assert!(!visible.is_empty(), "rotated small text must render");
        let min_x = visible.iter().map(|(x, _, _)| *x).min().unwrap();
        let max_x = visible.iter().map(|(x, _, _)| *x).max().unwrap();
        let min_y = visible.iter().map(|(_, y, _)| *y).min().unwrap();
        let max_y = visible.iter().map(|(_, y, _)| *y).max().unwrap();
        drop(visible);
        (pixels.into_raw(), max_x - min_x + 1, max_y - min_y + 1)
    }

    let baseline = render(0, 0);
    let quarter = render(900, 900);
    let half = render(1800, 1800);
    let three_quarters = render(-900, -900);
    assert!(baseline.1 > baseline.2);
    assert!(three_quarters.2 > three_quarters.1);
    assert_ne!(baseline.0, quarter.0);
    assert_ne!(baseline.1, quarter.1);
    assert_ne!(quarter.0, half.0);
    assert_ne!(half.0, three_quarters.0);
    assert_ne!(baseline.0, three_quarters.0);

    assert_eq!(quarter.0, render(900, 0).0);
    assert_eq!(baseline.0, render(0, 900).0);
    assert_eq!(baseline.0, render(3600, 3600).0);
    assert_eq!(baseline.0, render(-3600, -3600).0);
    assert_eq!(three_quarters.0, render(2700, 2700).0);
}

#[cfg(windows)]
#[test]
fn real_emf_text_records_render_in_private_memory() {
    let font = emf_font_record("Arial");
    let plain = emf_with_text_font(
        font.clone(),
        2,
        0,
        emf_ext_text_out_record(10, 12, 0, None, "ABCD"),
    );
    let pixels = decode_rgba(&plain);
    assert_eq!(pixels.dimensions(), (97, 49));
    assert_text_rendered(&pixels, 8);

    let opaque = emf_with_text_font(
        font,
        1,
        0x0000_ff00,
        emf_ext_text_out_record(10, 12, 2, Some([8, 8, 80, 40]), "Hg"),
    );
    let pixels = decode_rgba(&opaque);
    assert_opaque_text_box(&pixels, 8..80, 8..40);
}

#[cfg(windows)]
#[test]
fn real_emf_font_variants_match_extended_baseline_in_private_memory() {
    let baseline = decode_rgba(&emf_with_text_font(
        emf_font_record("Arial"),
        1,
        0,
        emf_ext_text_out_record(10, 12, 0, None, "ABCD"),
    ));
    assert_eq!(baseline.dimensions(), (97, 49));
    assert_text_rendered(&baseline, 8);

    for layout in [
        EmfFontLayout::Short,
        EmfFontLayout::Panose,
        EmfFontLayout::ExDv(0),
        EmfFontLayout::ExDv(1),
        EmfFontLayout::ExDv(16),
    ] {
        let pixels = decode_rgba(&emf_with_text_font(
            emf_font_variant_record("Arial", layout),
            1,
            0,
            emf_ext_text_out_record(10, 12, 0, None, "ABCD"),
        ));
        assert_eq!(pixels.dimensions(), baseline.dimensions());
        assert_text_rendered(&pixels, 8);
        assert_eq!(
            pixels, baseline,
            "EMF font layout {layout:?} changed private-memory pixels"
        );
    }
}

#[cfg(windows)]
#[test]
fn real_emf_ansi_text_records_render_in_private_memory() {
    let encoded = emf_with_text_font(
        emf_font_record("Arial"),
        2,
        0,
        emf_ext_text_out_ansi_record(10, 12, 0, None, b"ABCD"),
    );
    let pixels = decode_rgba(&encoded);
    assert_eq!(pixels.dimensions(), (97, 49));
    assert_text_rendered(&pixels, 8);
}

#[cfg(windows)]
#[test]
fn real_emf_ext_text_pdy_matches_explicit_positions_in_private_memory() {
    let font = emf_font_record("Arial");
    let compare = |pdy: Vec<u8>, baseline: Vec<Vec<u8>>| {
        let decode_scene = |records: &[Vec<u8>]| {
            decode_rgba(&emf_with_text_font_records(
                font.clone(),
                1,
                0,
                records,
                97,
                73,
            ))
        };
        let actual = decode_scene(&[pdy]);
        let expected = decode_scene(&baseline);
        assert_text_rendered(&actual, 16);
        assert_eq!(actual, expected);
    };

    compare(
        emf_ext_text_out_record_bytes(84, 10, 10, b"A\0A\0", 0x2000, None, &[18, -22, 100, 200]),
        vec![
            emf_ext_text_out_record_bytes(84, 10, 10, b"A\0", 0, None, &[0]),
            emf_ext_text_out_record_bytes(84, 28, 32, b"A\0", 0, None, &[0]),
        ],
    );
    compare(
        emf_ext_text_out_record_bytes(84, 10, 40, b"A\0A\0", 0x2000, None, &[18, 22, 0, 0]),
        vec![
            emf_ext_text_out_record_bytes(84, 10, 40, b"A\0", 0, None, &[0]),
            emf_ext_text_out_record_bytes(84, 28, 18, b"A\0", 0, None, &[0]),
        ],
    );
    compare(
        emf_ext_text_out_record_bytes(83, 10, 10, b"AA", 0x2000, None, &[18, -22, 100, 200]),
        vec![
            emf_ext_text_out_record_bytes(83, 10, 10, b"A", 0, None, &[0]),
            emf_ext_text_out_record_bytes(83, 28, 32, b"A", 0, None, &[0]),
        ],
    );
    compare(
        emf_ext_text_out_record_bytes(
            84,
            10,
            10,
            b"A\0A\0",
            0x2004,
            Some([8, 8, 40, 40]),
            &[18, -22, 100, 200],
        ),
        vec![
            emf_ext_text_out_record_bytes(84, 10, 10, b"A\0", 4, Some([8, 8, 40, 40]), &[0]),
            emf_ext_text_out_record_bytes(84, 28, 32, b"A\0", 4, Some([8, 8, 40, 40]), &[0]),
        ],
    );
}

#[cfg(windows)]
#[test]
fn real_emf_poly_text_pdy_matches_explicit_positions_in_private_memory() {
    let font = emf_font_record("Arial");
    let decode_scene = |records: &[Vec<u8>]| {
        decode_rgba(&emf_with_text_font_records(
            font.clone(),
            1,
            0,
            records,
            97,
            73,
        ))
    };
    for (kind, pdys, normal) in [
        (97u32, b"A\0A\0".to_vec(), b"B\0".to_vec()),
        (96u32, b"AA".to_vec(), b"B".to_vec()),
    ] {
        let poly = emf_poly_text_out_record_with_advances(
            kind,
            &[
                (10, 10, 0x2000, None, pdys, vec![18, -22, 100, 200]),
                (58, 10, 0, None, normal, vec![14]),
            ],
        );
        let single: &[u8] = if kind == 97 { b"A\0" } else { b"A" };
        let normal_single: &[u8] = if kind == 97 { b"B\0" } else { b"B" };
        let ext_kind = if kind == 97 { 84 } else { 83 };
        let actual = decode_scene(&[poly]);
        let expected = decode_scene(&[
            emf_ext_text_out_record_bytes(ext_kind, 10, 10, single, 0, None, &[0]),
            emf_ext_text_out_record_bytes(ext_kind, 28, 32, single, 0, None, &[0]),
            emf_ext_text_out_record_bytes(ext_kind, 58, 10, normal_single, 0, None, &[0]),
        ]);
        assert_text_rendered(&actual, 24);
        assert_eq!(actual, expected, "poly kind {kind}");
    }
}

#[test]
fn emf_alpha_blend_admits_binary_alpha_windows_layout_and_work() {
    for image_size in [0u32, 24] {
        let record = emf_alpha_blend_record(&alpha_blend_dib(3, 2, image_size));
        let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
        assert_eq!(admitted.kind, Kind::Emf);
        assert_eq!(admitted.primitive_work, 6);
    }

    let dib = alpha_blend_dib(3, 2, 0);
    let mut metadata = dib.clone();
    put32(&mut metadata, 24, i32::MIN as u32);
    put32(&mut metadata, 28, i32::MAX as u32);
    assert_emf_ok(&[emf_alpha_blend_record(&metadata)]);

    let extreme = emf_alpha_blend_record_at(&dib, -1_000_000, 999_999);
    assert_emf_ok(&[extreme]);
    for background in [0u32, 0x00ff_ffff] {
        let mut record = emf_alpha_blend_record(&dib);
        put32(&mut record, 76, background);
        assert_emf_ok(&[record]);
    }

    let mut opaque = emf_alpha_blend_record(&dib);
    opaque[164] = 1;
    opaque[165] = 2;
    opaque[166] = 3;
    opaque[167] = 255;
    assert_emf_ok(&[opaque]);
    let mut transparent = emf_alpha_blend_record(&dib);
    transparent[160..164].fill(0);
    assert_emf_ok(&[transparent]);
}

#[test]
fn emf_alpha_blend_admits_scaled_cropped_top_down_and_opaque_sources() {
    for bitfields in [false, true] {
        for top_down in [false, true] {
            let dib = alpha_blend_dib_options(4, 3, 0, top_down, bitfields, false);
            for (destination, source) in [
                ((4, 3), (4, 3)),
                ((2, 2), (2, 2)),
                ((4, 4), (2, 2)),
                ((3, 2), (4, 3)),
                ((7, 5), (4, 3)),
                ((3, 7), (4, 3)),
                ((1, 1), (3, 2)),
                ((4096, 1), (1, 1)),
            ] {
                let record = emf_alpha_blend_record_config(&dib, 8, 10, destination, 1, source);
                assert_emf_work(std::slice::from_ref(&record), 12);
            }
        }
    }

    let sized = alpha_blend_dib_options(3, 2, 24, true, false, false);
    let record = emf_alpha_blend_record_config(&sized, 8, 10, (6, 4), 1, (3, 2));
    assert_emf_ok(&[record]);

    let arbitrary = alpha_blend_dib_options(3, 2, 0, true, false, true);
    let opaque = emf_alpha_blend_record_config(&arbitrary, 8, 10, (6, 4), 0, (2, 2));
    assert_emf_work(&[opaque], 6);
    let translucent = emf_alpha_blend_record_config(&arbitrary, 8, 10, (3, 2), 1, (3, 2));
    assert_emf_rejected(&[translucent]);
    let cropped_translucent = emf_alpha_blend_record_config(&arbitrary, 8, 10, (1, 1), 1, (1, 1));
    assert_emf_rejected(&[cropped_translucent]);
}

#[test]
fn emf_alpha_blend_rejects_blend_layouts_dib_pixels_and_paths() {
    let dib = alpha_blend_dib(3, 2, 0);
    let base = emf_alpha_blend_record(&dib);
    assert_emf_ok(std::slice::from_ref(&base));
    let mut invalid = Vec::new();

    extend32(
        &mut invalid,
        &base,
        &[
            (8usize, 7u32),
            (12, 9),
            (16, 11),
            (20, 12),
            (8, 1_000_001),
            (24, 1_000_001),
            (28, (-1_000_001i32) as u32),
            (32, 0),
            (32, 2),
            (32, 4),
            (36, 0),
            (36, 1),
            (36, 3),
            (44, 1),
            (44, (-1i32) as u32),
            (48, 1),
            (48, (-1i32) as u32),
            (52, 0),
            (56, 0x3f80_0000),
            (60, 0x3f80_0000),
            (64, 0),
            (68, 0x3f80_0000),
            (72, 0x3f80_0000),
            (76, 0x0100_0000),
            (80, 1),
            (84, 104),
            (88, 40),
            (88, 56),
            (92, 156),
            (96, 20),
            (96, 28),
            (100, 0),
            (100, (-1i32) as u32),
            (100, 4),
            (104, 0),
            (104, (-1i32) as u32),
            (104, 3),
        ],
    );
    extend8(
        &mut invalid,
        &base,
        &[(40usize, 1u8), (41, 1), (42, 0), (42, 128), (42, 254)],
    );
    invalid.push(mutated8(&base, 43, 2));
    for (offset, value) in [
        (0usize, 44u32),
        (4, 0),
        (4, (-1i32) as u32),
        (8, 0),
        (8, i32::MIN as u32),
        (12, 2),
        (14, 24),
        (16, 0),
        (16, 1),
        (20, 20),
        (32, 1),
        (36, 1),
        (40, 0),
        (44, 0),
        (48, 0),
    ] {
        invalid.push(mutated32(&base, 108 + offset, value));
    }
    for (offset, value) in [(12usize, 2u16), (14, 16)] {
        invalid.push(mutated16(&base, 108 + offset, value));
    }

    invalid.push(mutated8(&base, 167, 128));
    invalid.push(mutated8(&base, 164, 1));

    let mut trailing = base.clone();
    trailing.extend_from_slice(&[0; 4]);
    let size = trailing.len() as u32;
    put32(&mut trailing, 4, size);
    invalid.push(trailing);
    let mut truncated = base.clone();
    truncated.truncate(truncated.len() - 4);
    let size = truncated.len() as u32;
    put32(&mut truncated, 4, size);
    invalid.push(truncated);
    invalid.push(mutated32(&base, 0, 116));

    assert_emf_invalid(&invalid, 97, 49);
    assert_emf_rejected(&[path_record(59), base.clone(), path_record(60)]);
}

#[test]
fn emf_alpha_blend_rejects_invalid_source_crops_scales_and_header_pairs() {
    let dib = alpha_blend_dib_options(4, 3, 0, false, true, false);
    for source in [(0, 2), (-1, 2), (5, 2), (2, 0), (2, -1), (2, 4)] {
        let record = emf_alpha_blend_record_config(&dib, 8, 10, (4, 3), 1, source);
        assert_emf_rejected(&[record]);
    }
    for destination in [(0, 2), (-2, 2), (2, 0), (2, -2), (4097, 1), (1, 4097)] {
        let record = emf_alpha_blend_record_config(&dib, 8, 10, destination, 1, (2, 2));
        assert_emf_rejected(&[record]);
    }
    let overflow = emf_alpha_blend_record_config(&dib, 1_000_000, 0, (2, 1), 1, (2, 1));
    assert_emf_rejected(&[overflow]);

    let rgb = alpha_blend_dib_options(3, 2, 0, true, false, false);
    let rgb_record = emf_alpha_blend_record_config(&rgb, 8, 10, (3, 2), 1, (3, 2));
    assert_emf_ok(std::slice::from_ref(&rgb_record));

    let mut rgb_with_bitfields_compression = rgb_record.clone();
    put32(&mut rgb_with_bitfields_compression, 108 + 16, 3);
    let mut bitfields_with_rgb_compression =
        emf_alpha_blend_record_config(&dib, 8, 10, (4, 3), 1, (4, 3));
    put32(&mut bitfields_with_rgb_compression, 108 + 16, 0);
    for record in [
        rgb_with_bitfields_compression,
        bitfields_with_rgb_compression,
    ] {
        assert_emf_rejected(&[record]);
    }
}

#[test]
fn emf_alpha_blend_counts_pixels_against_aggregate_and_joint_limits() {
    let maximum = emf_alpha_blend_record(&alpha_blend_dib(256, 128, 0));
    assert_emf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
    let over = emf_alpha_blend_record(&alpha_blend_dib(257, 128, 0));
    assert_emf_rejected_at(&[over], 1, 1);
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = emf_alpha_blend_record(&alpha_blend_dib(width, height, 0));
        assert_emf_rejected_at(&[oversized], 1, 1);
    }

    let repeated = emf_alpha_blend_record(&alpha_blend_dib(200, 100, 0));
    assert_emf_work_at(std::slice::from_ref(&repeated), 1, 1, 20000);
    assert_emf_rejected_at(&[repeated.clone(), repeated], 1, 1);

    let balanced = emf_alpha_blend_record(&alpha_blend_dib(256, 8, 0));
    assert_emf_work_at(std::slice::from_ref(&balanced), 128, 256, 2048);
    assert_emf_rejected_at(&[balanced], 129, 256);
}

#[cfg(windows)]
#[test]
fn real_emf_alpha_blend_renders_binary_alpha_pixels() {
    let expected = [
        (8, 10, [255, 0, 0, 255]),
        (9, 10, [0, 255, 0, 255]),
        (10, 10, [0, 0, 255, 255]),
        (8, 11, [255, 255, 0, 255]),
        (9, 11, [0, 0, 0, 0]),
        (10, 11, [255, 0, 255, 255]),
        (7, 10, [0, 0, 0, 0]),
        (11, 10, [0, 0, 0, 0]),
        (8, 9, [0, 0, 0, 0]),
        (8, 12, [0, 0, 0, 0]),
    ];
    for image_size in [0u32, 24] {
        let record = emf_alpha_blend_record(&alpha_blend_dib(3, 2, image_size));
        let pixels = decode_emf_rgba(&[record], 97, 49);
        assert_eq!(pixels.dimensions(), (98, 50));
        for (x, y, color) in expected {
            assert_eq!(
                pixels.get_pixel(x, y).0,
                color,
                "image_size={image_size} at ({x}, {y})"
            );
        }
    }

    let record = emf_alpha_blend_record(&alpha_blend_dib(3, 2, 0));
    let clipped = emf(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    let pixels = decode_rgba(&clipped);
    assert_eq!(pixels.get_pixel(8, 10).0, [255, 0, 0, 255]);
    assert_transparent_pixels(&pixels, &[(9, 10), (10, 10), (8, 11), (10, 11)]);
}

#[cfg(windows)]
#[test]
fn real_emf_alpha_blend_renders_scaled_cropped_and_top_down_sources() {
    let expected = [
        (8, 10, [255, 0, 0, 255]),
        (9, 10, [0, 255, 0, 255]),
        (10, 10, [0, 0, 255, 255]),
        (11, 10, [255, 0, 0, 255]),
        (8, 11, [255, 255, 0, 255]),
        (9, 11, [0, 0, 0, 0]),
        (10, 11, [255, 0, 255, 255]),
        (11, 11, [255, 255, 0, 255]),
        (8, 12, [255, 0, 0, 255]),
        (9, 12, [0, 255, 0, 255]),
        (10, 12, [0, 0, 255, 255]),
        (12, 10, [0, 0, 0, 0]),
        (8, 13, [0, 0, 0, 0]),
    ];
    let mut reference: Option<image::RgbaImage> = None;
    for top_down in [false, true] {
        for bitfields in [false, true] {
            let dib = alpha_blend_dib_options(4, 3, 0, top_down, bitfields, false);
            let record = emf_alpha_blend_record_config(&dib, 8, 10, (4, 3), 1, (4, 3));
            let pixels = decode_emf_rgba(&[record], 97, 49);
            assert_eq!(pixels.dimensions(), (98, 50));
            for (x, y, color) in expected {
                assert_eq!(
                    pixels.get_pixel(x, y).0,
                    color,
                    "top_down={top_down} bitfields={bitfields} at ({x}, {y})"
                );
            }
            if let Some(reference) = &reference {
                assert_eq!(&pixels, reference);
            } else {
                reference = Some(pixels);
            }
        }
    }

    let dib = alpha_blend_dib_options(4, 3, 0, false, true, false);
    let cropped = emf_alpha_blend_record_config(&dib, 8, 10, (2, 2), 1, (2, 2));
    let pixels = decode_emf_rgba(&[cropped], 97, 49);
    for (x, y, color) in [
        (8, 10, [255, 0, 0, 255]),
        (9, 10, [0, 255, 0, 255]),
        (8, 11, [255, 255, 0, 255]),
        (9, 11, [0, 0, 0, 0]),
        (10, 10, [0, 0, 0, 0]),
        (8, 12, [0, 0, 0, 0]),
    ] {
        assert_eq!(pixels.get_pixel(x, y).0, color, "cropped at ({x}, {y})");
    }

    let scaled = emf_alpha_blend_record_config(&dib, 8, 10, (4, 4), 1, (2, 2));
    let pixels = decode_emf_rgba(&[scaled], 97, 49);
    for (x, y, color) in [
        (8, 10, [255, 0, 0, 255]),
        (9, 10, [255, 0, 0, 255]),
        (10, 10, [0, 255, 0, 255]),
        (11, 10, [0, 255, 0, 255]),
        (8, 11, [255, 0, 0, 255]),
        (10, 11, [0, 255, 0, 255]),
        (8, 12, [255, 255, 0, 255]),
        (9, 12, [255, 255, 0, 255]),
        (10, 12, [0, 0, 0, 0]),
        (11, 12, [0, 0, 0, 0]),
        (8, 13, [255, 255, 0, 255]),
        (10, 13, [0, 0, 0, 0]),
    ] {
        assert_eq!(pixels.get_pixel(x, y).0, color, "scaled at ({x}, {y})");
    }

    let arbitrary = alpha_blend_dib_options(3, 2, 0, true, false, true);
    let opaque = emf_alpha_blend_record_config(&arbitrary, 8, 10, (3, 2), 0, (3, 2));
    let pixels = decode_emf_rgba(&[opaque], 97, 49);
    for (x, y, color) in [
        (8, 10, [255, 0, 0, 255]),
        (9, 10, [0, 255, 0, 255]),
        (10, 10, [0, 0, 255, 255]),
        (8, 11, [255, 255, 0, 255]),
        (9, 11, [0, 0, 0, 255]),
        (10, 11, [255, 0, 255, 255]),
    ] {
        assert_eq!(pixels.get_pixel(x, y).0, color, "opaque at ({x}, {y})");
    }
}

#[test]
fn emf_plgblt_is_refused_even_for_canonical_identity_pair() {
    // Windows GDI and GDI+ private-memory playback both leave this canonical
    // identity record unchanged, so admission would silently lose the image.
    let source = wmf_dib_24(4, 4, 0);
    let mask = mono_mask_4x4(0x0f, 0);
    let record = emf_plgblt_record(&source, &mask);
    assert_emf_rejected(&[record]);
}

#[test]
fn emf_pixel_format_admits_known_descriptors_and_rejects_invalid_layouts() {
    let base = emf_pixel_format_record();
    assert_emf_work(std::slice::from_ref(&base), 1);
    for flags in [0u32, 0x25, 0xe000_9fff] {
        let mut record = base.clone();
        put32(&mut record, 12, flags);
        assert_emf_ok(&[record]);
    }
    let mut wide_accum = base.clone();
    wide_accum[26] = 64;
    wide_accum[27..=30].fill(16);
    assert_emf_ok(&[wide_accum]);

    let mut invalid = Vec::new();
    extend16(
        &mut invalid,
        &base,
        &[(8usize, 0u16), (8, 41), (10, 0), (10, 2)],
    );
    for flags in [0x0000_2000, 0x0000_4000, 0x0001_0000] {
        invalid.push(mutated32(&base, 12, flags));
    }
    extend8(
        &mut invalid,
        &base,
        &[
            (16usize, 2u8),
            (17, 33),
            (18, 25),
            (19, 25),
            (26, 65),
            (27, 17),
            (31, 33),
            (32, 33),
            (34, 1),
            (35, 1),
        ],
    );
    extend32(
        &mut invalid,
        &base,
        &[36usize, 40, 44].map(|offset| (offset, 1)),
    );
    let mut truncated = base.clone();
    truncated.truncate(44);
    put32(&mut truncated, 4, 44);
    invalid.push(truncated);
    let mut trailing = base.clone();
    trailing.extend_from_slice(&[0; 4]);
    put32(&mut trailing, 4, 52);
    invalid.push(trailing);

    assert_emf_invalid(&invalid, 97, 49);
    assert_emf_rejected(&[path_record(59), base.clone(), path_record(60)]);
}

#[cfg(windows)]
#[test]
fn real_emf_pixel_format_is_pixel_neutral() {
    let draw = [
        emf_record(39, &[1, 0, 0x000000ff, 0]),
        emf_record(37, &[1]),
        emf_record(43, &[8, 10, 40, 30]),
    ];
    let baseline = decode_emf_rgba(&draw, 97, 49);
    let mut with_format = vec![emf_pixel_format_record()];
    with_format.extend_from_slice(&draw);
    let formatted = decode_emf_rgba(&with_format, 97, 49);
    assert_eq!(formatted, baseline);
    assert_eq!(formatted.get_pixel(9, 11).0, [255, 0, 0, 255]);
}

#[test]
fn wmf_dib_stretch_blt_admits_mirrored_and_full_top_down_src_copy() {
    for image_size in [0u32, 48] {
        let dib = wmf_dib_24(4, 4, image_size);
        let record = wmf_dib_stretch_blt_record(&dib);
        let admitted = inspect(&wmf(std::slice::from_ref(&record), 96, 48)).unwrap();
        assert_eq!(
            admitted.kind,
            Kind::Wmf {
                bounds: [0, 0, 96, 48],
                inch: 96
            }
        );
        assert_eq!(admitted.primitive_work, 16);
        let framed = recorded_frame_wmf(std::slice::from_ref(&record), [0, 0, 96, 48]);
        let admitted = inspect(&framed).unwrap();
        assert_eq!(
            admitted.kind,
            Kind::WmfRecordFrame {
                bounds: [0, 0, 96, 48]
            }
        );
        assert_eq!(admitted.primitive_work, 16);

        let mut crop = record.clone();
        for (offset, value) in [(10usize, 2i16), (12, 2), (14, 1), (16, 1), (18, 2), (20, 2)] {
            put16(&mut crop, offset, value as u16);
        }
        assert_wmf_work(std::slice::from_ref(&crop), 16);

        let top_down = wmf_dib_stretch_blt_record(&wmf_dib_24(4, -4, image_size));
        assert_wmf_work(std::slice::from_ref(&top_down), 16);
        for (width, height) in [(4i16, 4i16), (-4, 4), (4, -4), (-4, -4)] {
            let mut mirrored = top_down.clone();
            put16(&mut mirrored, 18, height as u16);
            put16(&mut mirrored, 20, width as u16);
            assert_wmf_work(&[mirrored], 16);
        }
        for (width, height) in [(2i16, 2i16), (2, -2), (-2, 2), (-2, -2)] {
            let mut mirrored_crop = crop.clone();
            put16(&mut mirrored_crop, 18, height as u16);
            put16(&mut mirrored_crop, 20, width as u16);
            assert_wmf_work(&[mirrored_crop], 16);
        }
    }

    for coordinate in [i16::MIN, i16::MAX] {
        let mut record = wmf_dib_stretch_blt_record(&wmf_dib_24(4, 4, 0));
        put16(&mut record, 22, coordinate as u16);
        put16(&mut record, 24, coordinate as u16);
        assert_wmf_ok(&[record]);
    }
}

#[test]
fn wmf_dib_stretch_blt_rejects_scaling_orientation_operations_and_bad_dibs() {
    let dib = wmf_dib_24(4, 4, 0);
    let base = wmf_dib_stretch_blt_record(&dib);
    assert_wmf_ok(std::slice::from_ref(&base));
    let mut invalid = Vec::new();

    invalid.push(mutated32(&base, 6, 0x0066_0046));
    for kind in [0x0840u16, 0x0940, 0x0a41, 0x0c41, 0x0f43] {
        invalid.push(mutated16(&base, 4, kind));
    }
    extend16_i32(
        &mut invalid,
        &base,
        &[
            (10usize, 0i16),
            (10, -1),
            (12, 0),
            (12, -1),
            (14, -1),
            (16, -1),
            (18, 0),
            (18, -3),
            (18, 3),
            (18, -5),
            (18, 5),
            (20, 0),
            (20, -3),
            (20, 3),
            (20, -5),
            (20, 5),
            (14, 1),
            (16, 1),
        ],
    );
    let mut cropped_top_down = wmf_dib_stretch_blt_record(&wmf_dib_24(4, -4, 0));
    for (offset, value) in [(10usize, 2i16), (12, 2), (14, 1), (16, 1), (18, 2), (20, 2)] {
        put16(&mut cropped_top_down, offset, value as u16);
    }
    invalid.push(cropped_top_down);

    let dib_at = 26;
    for (offset, value) in [
        (0usize, 44u32),
        (4, 0),
        (4, (-1i32) as u32),
        (8, 0),
        (16, 1),
        (20, 20),
        (32, 1),
        (36, 1),
    ] {
        invalid.push(mutated32(&base, dib_at + offset, value));
    }
    for (offset, value) in [(12usize, 2u16), (14, 32)] {
        invalid.push(mutated16(&base, dib_at + offset, value));
    }
    let mut truncated = base.clone();
    truncated.truncate(truncated.len() - 2);
    let words = (truncated.len() / 2) as u32;
    put32(&mut truncated, 0, words);
    invalid.push(truncated);
    let mut trailing = base.clone();
    trailing.extend_from_slice(&[0, 0]);
    let words = (trailing.len() / 2) as u32;
    put32(&mut trailing, 0, words);
    invalid.push(trailing);

    assert_wmf_invalid(&invalid, 96, 48);

    let draw = wmf_dib_stretch_blt_record(&dib);
    let unframed = wmf(std::slice::from_ref(&draw), 96, 48)[22..].to_vec();
    assert!(inspect(&unframed).is_err());
    let moved = recorded_frame_wmf(
        &[draw.clone(), wmf_record(0x020b, &[1, 1]), draw],
        [0, 0, 96, 48],
    );
    assert!(inspect(&moved).is_err());
}

#[test]
fn wmf_dib_stretch_blt_counts_pixels_against_aggregate_and_joint_limits() {
    let maximum = wmf_dib_stretch_blt_record(&wmf_dib_24(256, 128, 0));
    assert_wmf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
    let over = wmf_dib_stretch_blt_record(&wmf_dib_24(257, 128, 0));
    assert_wmf_rejected_at(&[over], 1, 1);
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = wmf_dib_stretch_blt_record(&wmf_dib_24(width, height, 0));
        assert_wmf_rejected_at(&[oversized], 1, 1);
    }

    let repeated = wmf_dib_stretch_blt_record(&wmf_dib_24(200, 100, 0));
    assert_wmf_rejected_at(&[repeated.clone(), repeated], 1, 1);

    let balanced = wmf_dib_stretch_blt_record(&wmf_dib_24(256, 8, 0));
    assert_wmf_work_at(std::slice::from_ref(&balanced), 128, 256, 2048);
    assert_wmf_rejected_at(&[balanced], 129, 256);
}

#[cfg(windows)]
#[test]
fn real_wmf_dib_stretch_blt_renders_1_to_1_pixels_and_crops() {
    let dib = dib_crop_pattern(false, 0);
    let record = wmf_dib_stretch_blt_record(&dib);
    let pixels = decode_wmf_rgba(std::slice::from_ref(&record), 96, 48);
    assert_eq!(pixels.dimensions(), (96, 48));
    for y in 0..4u32 {
        for x in 0..4u32 {
            assert_eq!(
                pixels.get_pixel(8 + x, 10 + y).0,
                dib_crop_color(x as usize, y as usize)
            );
        }
    }
    assert_transparent_pixels(&pixels, &[(7, 10), (12, 10), (8, 9), (8, 14)]);

    let mut crop = record.clone();
    for (offset, value) in [(10usize, 2i16), (12, 2), (14, 1), (16, 1), (18, 2), (20, 2)] {
        put16(&mut crop, offset, value as u16);
    }
    let pixels = decode_wmf_rgba(&[crop], 96, 48);
    for y in 0..2usize {
        for x in 0..2usize {
            assert_eq!(
                pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                dib_crop_color(x + 1, y + 1)
            );
        }
    }
    assert_transparent_pixels(&pixels, &[(7, 10), (10, 10), (8, 9), (8, 12)]);

    let mut mirrored = record.clone();
    for (offset, value) in [(18usize, -4i16), (20, -4), (22, 10), (24, 10)] {
        put16(&mut mirrored, offset, value as u16);
    }
    let pixels = decode_wmf_rgba(&[mirrored], 96, 48);
    for y in 0..4usize {
        for x in 0..4usize {
            assert_eq!(
                pixels.get_pixel(10 - x as u32, 10 - y as u32).0,
                dib_crop_color(x, y)
            );
        }
    }

    let mut clipped = record.clone();
    for (offset, value) in [(18usize, -4i16), (20, -4), (22, 2), (24, 2)] {
        put16(&mut clipped, offset, value as u16);
    }
    let pixels = decode_wmf_rgba(&[clipped], 96, 48);
    for y in 0..3usize {
        for x in 0..3usize {
            assert_eq!(
                pixels.get_pixel(2 - x as u32, 2 - y as u32).0,
                dib_crop_color(x, y)
            );
        }
    }
    assert_eq!(pixels.get_pixel(3, 0).0, [0, 0, 0, 0]);
    assert_eq!(pixels.get_pixel(0, 3).0, [0, 0, 0, 0]);

    let top_down = dib_crop_pattern(true, 0);
    let positive = wmf_dib_stretch_blt_record(&top_down);
    let pixels = decode_wmf_rgba(&[positive], 96, 48);
    for y in 0..4u32 {
        for x in 0..4u32 {
            assert_eq!(
                pixels.get_pixel(8 + x, 10 + y).0,
                dib_crop_color(x as usize, y as usize)
            );
        }
    }
    let mut mirrored = wmf_dib_stretch_blt_record(&top_down);
    for (offset, value) in [(18usize, -4i16), (20, -4), (22, 10), (24, 10)] {
        put16(&mut mirrored, offset, value as u16);
    }
    let pixels = decode_wmf_rgba(&[mirrored], 96, 48);
    for y in 0..4usize {
        for x in 0..4usize {
            assert_eq!(
                pixels.get_pixel(10 - x as u32, 10 - y as u32).0,
                dib_crop_color(x, y)
            );
        }
    }
}

#[test]
fn emf_transparent_blt_admits_identity_24_bit_src_copy_and_work() {
    for top_down in [false, true] {
        for image_size in [0u32, 24] {
            let record =
                emf_transparent_blt_record(&transparent_blt_dib(3, 2, top_down, image_size));
            let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
            assert_eq!(admitted.kind, Kind::Emf);
            assert_eq!(admitted.primitive_work, 6);
        }
    }

    let dib = wmf_dib_24(3, 2, 0);
    let extreme = emf_transparent_blt_record_at(&dib, -1_000_000, 999_998, 0, 0x00ff_ffff);
    assert_emf_ok(&[extreme]);
    for (transparent, background) in [(0u32, 0x00ff_ffff), (0x00ff_ffff, 0)] {
        let record = emf_transparent_blt_record_at(&dib, 8, 10, transparent, background);
        assert_emf_ok(&[record]);
    }
}

#[test]
fn emf_transparent_blt_admits_indexed_and_direct_color_depths() {
    for bits_per_pixel in [4u16, 8, 24, 32] {
        for top_down in [false, true] {
            for full_palette in [false, true] {
                if full_palette && !matches!(bits_per_pixel, 4 | 8) {
                    continue;
                }
                for zero_image_size in [false, true] {
                    for reserved in [0u8, 0x40, 0x80] {
                        if bits_per_pixel != 32 && reserved != 0 {
                            continue;
                        }
                        let image_size = if zero_image_size {
                            0
                        } else {
                            transparent_blt_test_image_size(bits_per_pixel)
                        };
                        let dib = transparent_blt_test_dib(
                            bits_per_pixel,
                            top_down,
                            image_size,
                            full_palette,
                            reserved,
                        );
                        let record = emf_transparent_blt_record(&dib);
                        let admitted = inspect(&emf(&[record], 97, 49)).unwrap();
                        assert_eq!(admitted.kind, Kind::Emf);
                        assert_eq!(admitted.primitive_work, 6);
                    }
                }
            }
        }
    }
}

#[test]
fn emf_transparent_blt_admits_bounded_top_left_source_extents() {
    for bits_per_pixel in [4u16, 8, 24, 32] {
        let full_palette = matches!(bits_per_pixel, 4 | 8);
        let image_size = transparent_blt_test_image_size(bits_per_pixel);
        for top_down in [false, true] {
            let dib =
                transparent_blt_test_dib(bits_per_pixel, top_down, image_size, full_palette, 0);
            for source_width in 1..=3 {
                for source_height in 1..=2 {
                    let record = emf_transparent_blt_region_record_at(
                        &dib,
                        8,
                        10,
                        source_width,
                        source_height,
                        source_width,
                        source_height,
                        0x00c8_281e,
                        0x00ff_ffff,
                    );
                    let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                    assert_eq!(admitted.primitive_work, 6);
                }
            }
        }
    }

    let dib = wmf_dib_24(3, 2, 0);
    let extreme =
        emf_transparent_blt_region_record_at(&dib, -1_000_000, 999_999, 1, 1, 1, 1, 0, 0x00ff_ffff);
    assert_emf_ok(&[extreme]);
}

#[test]
fn emf_transparent_blt_admits_scaled_and_cropped_sources() {
    for top_down in [false, true] {
        let dib = transparent_blt_test_dib(24, top_down, 24, false, 0);
        for ((destination_width, destination_height), (source_width, source_height)) in [
            ((6, 4), (3, 2)),
            ((7, 5), (3, 2)),
            ((3, 7), (2, 2)),
            ((2, 1), (3, 2)),
            ((1, 1), (3, 2)),
            ((4096, 1), (1, 1)),
        ] {
            let record = emf_transparent_blt_region_record_at(
                &dib,
                8,
                10,
                destination_width,
                destination_height,
                source_width,
                source_height,
                0x00c8_281e,
                0x00ff_ffff,
            );
            let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
            assert_eq!(admitted.primitive_work, 6);
        }
    }
}

#[test]
fn emf_transparent_blt_admits_tall_sources_and_crops() {
    let cases: [(usize, usize, usize, usize); 4] =
        [(3, 3, 2, 3), (4, 8, 3, 5), (7, 31, 4, 27), (16, 16, 5, 7)];
    for bits_per_pixel in [4u16, 8, 24, 32] {
        for top_down in [false, true] {
            let reserved = if bits_per_pixel == 32 && top_down {
                0x80
            } else {
                0
            };
            for full_palette in [false, true] {
                if full_palette && !matches!(bits_per_pixel, 4 | 8) {
                    continue;
                }
                for zero_image_size in [false, true] {
                    for &(width, height, crop_width, crop_height) in &cases {
                        let image_size = if zero_image_size {
                            0
                        } else {
                            transparent_blt_tall_image_size(bits_per_pixel, width, height)
                        };
                        let dib = transparent_blt_tall_dib(
                            bits_per_pixel,
                            width,
                            height,
                            top_down,
                            image_size,
                            full_palette,
                            reserved,
                        );
                        for (source_width, source_height) in
                            [(width, height), (crop_width, crop_height)]
                        {
                            let record = emf_transparent_blt_region_record_at(
                                &dib,
                                8,
                                10,
                                source_width as i32,
                                source_height as i32,
                                source_width as i32,
                                source_height as i32,
                                TRANSPARENT_BLT_TALL_COLOR,
                                0x00ff_ffff,
                            );
                            let admitted =
                                inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                            assert_eq!(admitted.kind, Kind::Emf);
                            assert_eq!(admitted.primitive_work, width * height);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn emf_transparent_blt_rejects_nonidentity_layouts_sources_and_paths() {
    let dib = transparent_blt_dib(3, 2, false, 0);
    let base = emf_transparent_blt_record(&dib);
    assert_emf_ok(std::slice::from_ref(&base));
    let mut invalid = Vec::new();

    extend32(
        &mut invalid,
        &base,
        &[
            (8usize, 7u32),
            (12, 9),
            (16, 11),
            (20, 12),
            (8, 1_000_001),
            (12, (-1_000_001i32) as u32),
            (24, 1_000_001),
            (28, (-1_000_001i32) as u32),
            (24, 9),
            (28, 11),
            (32, 0),
            (32, (-1i32) as u32),
            (36, 0),
            (36, (-1i32) as u32),
            (40, 0x0100_0000),
            (44, 1),
            (44, (-1i32) as u32),
            (48, 1),
            (48, (-1i32) as u32),
            (52, 0),
            (56, 0x3f80_0000),
            (60, 0x3f80_0000),
            (64, 0),
            (68, 0x3f80_0000),
            (72, 0x3f80_0000),
            (76, 0x0100_0000),
            (80, 1),
            (84, 104),
            (88, 44),
            (92, 144),
            (96, 20),
            (96, 28),
            (100, 0),
            (100, (-1i32) as u32),
            (100, 4),
            (104, 0),
            (104, (-1i32) as u32),
            (104, 3),
        ],
    );
    for (offset, value) in [
        (0usize, 44u32),
        (4, 0),
        (4, (-1i32) as u32),
        (8, 0),
        (8, (-1i32) as u32),
        (12, 2),
        (14, 1),
        (14, 16),
        (16, 1),
        (20, 20),
        (20, 32),
        (32, 1),
        (36, 1),
    ] {
        invalid.push(mutated32(&base, 108 + offset, value));
    }
    let mut trailing = base.clone();
    trailing.extend_from_slice(&[0; 4]);
    let size = trailing.len() as u32;
    put32(&mut trailing, 4, size);
    invalid.push(trailing);
    let mut truncated = base.clone();
    truncated.truncate(truncated.len() - 4);
    let size = truncated.len() as u32;
    put32(&mut truncated, 4, size);
    invalid.push(truncated);

    assert_emf_invalid(&invalid, 97, 49);
    assert_emf_rejected(&[path_record(59), base.clone(), path_record(60)]);
}

#[test]
fn emf_transparent_blt_rejects_oversized_destinations() {
    let dib = transparent_blt_test_dib(24, false, 24, false, 0);
    for (width, height) in [(4097, 1), (1, 4097), (4096, 4096)] {
        let record = emf_transparent_blt_region_record_at(
            &dib,
            8,
            10,
            width,
            height,
            1,
            1,
            0x00c8_281e,
            0x00ff_ffff,
        );
        assert_emf_rejected(&[record]);
    }
}

#[test]
fn emf_transparent_blt_rejects_noncanonical_palettes_and_depths() {
    for bits_per_pixel in [4u16, 8] {
        let dib = transparent_blt_test_dib(
            bits_per_pixel,
            false,
            transparent_blt_test_image_size(bits_per_pixel),
            true,
            0,
        );
        let base = emf_transparent_blt_record(&dib);
        assert_emf_ok(std::slice::from_ref(&base));
        for value in [1u32, if bits_per_pixel == 4 { 15 } else { 255 }] {
            let mut record = base.clone();
            put32(&mut record, 108 + 32, value);
            assert_emf_rejected(&[record]);
        }
        let mut record = base.clone();
        put32(&mut record, 148, 0x0100_0000);
        assert_emf_rejected(&[record]);
        let mut record = base.clone();
        put32(&mut record, 88, 40);
        assert_emf_rejected(&[record]);
        let mut record = base;
        put32(&mut record, 92, 148);
        assert_emf_rejected(&[record]);
    }

    for bits_per_pixel in [24u16, 32] {
        let dib = transparent_blt_test_dib(
            bits_per_pixel,
            false,
            transparent_blt_test_image_size(bits_per_pixel),
            false,
            0,
        );
        let mut record = emf_transparent_blt_record(&dib);
        assert_emf_ok(std::slice::from_ref(&record));
        put32(&mut record, 108 + 32, 1);
        assert_emf_rejected(&[record]);
    }
}

#[test]
fn emf_transparent_blt_counts_pixels_against_aggregate_and_joint_limits() {
    let maximum = emf_transparent_blt_record(&wmf_dib_24(4096, 2, 0));
    assert_emf_work_at(std::slice::from_ref(&maximum), 1, 1, 8192);
    let cropped = emf_transparent_blt_region_record_at(
        &wmf_dib_24(4096, 2, 0),
        8,
        10,
        1,
        1,
        1,
        1,
        0,
        0x00ff_ffff,
    );
    assert_emf_work_at(&[cropped], 1, 1, 8192);
    let scaled = emf_transparent_blt_region_record_at(
        &wmf_dib_24(4096, 2, 0),
        8,
        10,
        4096,
        1,
        1,
        1,
        0,
        0x00ff_ffff,
    );
    assert_emf_work_at(&[scaled], 1, 1, 8192);
    let repeated = vec![maximum; 5];
    assert_emf_work_at(&repeated[..4], 1, 1, 32768);
    assert_emf_rejected_at(&repeated, 1, 1);
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = emf_transparent_blt_record(&wmf_dib_24(width, height, 0));
        assert_emf_rejected_at(&[oversized], 1, 1);
    }

    let balanced = emf_transparent_blt_record(&wmf_dib_24(1024, 2, 0));
    assert_emf_work_at(std::slice::from_ref(&balanced), 128, 256, 2048);
    assert_emf_rejected_at(&[balanced], 129, 256);
}

#[cfg(windows)]
#[test]
fn real_emf_transparent_blt_renders_indexed_and_direct_color_pixels() {
    let expected = [
        (8, 10, [255, 0, 0, 255]),
        (9, 10, [255, 255, 0, 255]),
        (10, 10, [0, 255, 0, 255]),
        (8, 11, [0, 0, 255, 255]),
        (9, 11, [255, 255, 255, 255]),
        (10, 11, [255, 255, 0, 255]),
        (7, 10, [0, 0, 0, 0]),
        (11, 10, [0, 0, 0, 0]),
        (8, 9, [0, 0, 0, 0]),
        (8, 12, [0, 0, 0, 0]),
    ];
    for bits_per_pixel in [4u16, 8, 24, 32] {
        for top_down in [false, true] {
            for full_palette in [false, true] {
                if full_palette && !matches!(bits_per_pixel, 4 | 8) {
                    continue;
                }
                for zero_image_size in [false, true] {
                    for reserved in [0u8, 0x40, 0x80] {
                        if bits_per_pixel != 32 && reserved != 0 {
                            continue;
                        }
                        let image_size = if zero_image_size {
                            0
                        } else {
                            transparent_blt_test_image_size(bits_per_pixel)
                        };
                        let dib = transparent_blt_test_dib(
                            bits_per_pixel,
                            top_down,
                            image_size,
                            full_palette,
                            reserved,
                        );
                        let record = emf_transparent_blt_record(&dib);
                        let records = [
                            emf_record(39, &[1, 0, 0x0000_ffff, 0]),
                            emf_record(37, &[1]),
                            emf_record(37, &[0x8000_0008u32 as i32]),
                            emf_record(43, &[8, 10, 11, 12]),
                            emf_record(37, &[0x8000_0000u32 as i32]),
                            emf_record(40, &[1]),
                            record,
                        ];
                        let pixels = decode_emf_rgba(&records, 97, 49);
                        assert_eq!(pixels.dimensions(), (98, 50));
                        for (x, y, color) in expected {
                            assert_eq!(
                                pixels.get_pixel(x, y).0,
                                color,
                                "bits={bits_per_pixel} top_down={top_down} full_palette={full_palette} image_size={image_size} reserved={reserved} at ({x}, {y})"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn real_emf_transparent_blt_crops_top_left_extent_over_destination() {
    for bits_per_pixel in [4u16, 8, 24, 32] {
        let full_palette = matches!(bits_per_pixel, 4 | 8);
        let image_size = transparent_blt_test_image_size(bits_per_pixel);
        for top_down in [false, true] {
            let dib =
                transparent_blt_test_dib(bits_per_pixel, top_down, image_size, full_palette, 0);
            for (width, height) in [(1, 1), (2, 1), (3, 1), (1, 2), (2, 2), (3, 2)] {
                let record = emf_transparent_blt_region_record_at(
                    &dib,
                    8,
                    10,
                    width,
                    height,
                    width,
                    height,
                    0x00c8_281e,
                    0x00ff_ffff,
                );
                let records = [
                    emf_record(39, &[1, 0, 0x0000_ffff, 0]),
                    emf_record(37, &[1]),
                    emf_record(37, &[0x8000_0008u32 as i32]),
                    emf_record(43, &[8, 10, 11, 12]),
                    emf_record(37, &[0x8000_0000u32 as i32]),
                    emf_record(40, &[1]),
                    record,
                ];
                let pixels = decode_emf_rgba(&records, 97, 49);
                assert_eq!(pixels.dimensions(), (98, 50));
                for y in 10..12 {
                    for x in 8..11 {
                        let local_x = x - 8;
                        let local_y = y - 10;
                        let expected = if local_x < width && local_y < height {
                            if (local_x, local_y) == (1, 0) || (local_x, local_y) == (2, 1) {
                                [255, 255, 0, 255]
                            } else {
                                let index = (local_y * 3 + local_x) as usize;
                                let [red, green, blue] = transparent_blt_test_rgb(index);
                                [red, green, blue, 255]
                            }
                        } else {
                            [255, 255, 0, 255]
                        };
                        assert_eq!(
                            pixels.get_pixel(x as u32, y as u32).0,
                            expected,
                            "bits={bits_per_pixel} top_down={top_down} crop={width}x{height} at ({x}, {y})"
                        );
                    }
                }
                assert_transparent_pixels(&pixels, &[(7, 10), (11, 10), (8, 9), (8, 12)]);
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn real_emf_transparent_blt_scales_independently() {
    for top_down in [false, true] {
        let dib = transparent_blt_test_dib(24, top_down, 24, false, 0);
        for (destination, source) in [
            ((6usize, 4usize), (3usize, 2usize)),
            ((7, 5), (3, 2)),
            ((3, 7), (2, 2)),
            ((1, 1), (3, 2)),
        ] {
            let ((destination_width, destination_height), (source_width, source_height)) =
                (destination, source);
            let record = emf_transparent_blt_region_record_at(
                &dib,
                8,
                10,
                destination_width as i32,
                destination_height as i32,
                source_width as i32,
                source_height as i32,
                0x00c8_281e,
                0x00ff_ffff,
            );
            let pixels = emf_transparent_blt_tall_pixels(
                record,
                destination_width,
                destination_height,
                true,
            );
            assert_eq!(pixels.dimensions(), (98, 50));
            for local_y in 0..destination_height {
                for local_x in 0..destination_width {
                    let source_x = ((2 * local_x + 1) * source_width) / (2 * destination_width);
                    let source_y = ((2 * local_y + 1) * source_height) / (2 * destination_height);
                    let color_key =
                        (source_x, source_y) == (1, 0) || (source_x, source_y) == (2, 1);
                    let index = if color_key {
                        1
                    } else {
                        source_y * 3 + source_x
                    };
                    let [red, green, blue] = transparent_blt_test_rgb(index);
                    let expected = if index == 1 {
                        [255, 255, 0, 255]
                    } else {
                        [red, green, blue, 255]
                    };
                    assert_eq!(
                        pixels.get_pixel((8 + local_x) as u32, (10 + local_y) as u32).0,
                        expected,
                        "top_down={top_down} destination={destination_width}x{destination_height} source={source_width}x{source_height} at ({local_x}, {local_y})"
                    );
                }
            }
            assert_transparent_pixels(
                &pixels,
                &[
                    (7, 10),
                    (8 + destination_width as u32, 10),
                    (8, 9),
                    (8, 10 + destination_height as u32),
                ],
            );
        }
    }
}

#[cfg(windows)]
#[test]
fn real_emf_transparent_blt_renders_tall_sources_and_crops() {
    let cases: [(usize, usize, usize, usize); 6] = [
        (3, 3, 3, 3),
        (3, 3, 2, 3),
        (4, 8, 4, 8),
        (4, 8, 3, 5),
        (16, 16, 16, 16),
        (16, 16, 5, 7),
    ];
    for bits_per_pixel in [4u16, 8, 24, 32] {
        let full_palette = matches!(bits_per_pixel, 4 | 8);
        let reserved = if bits_per_pixel == 32 { 0x80 } else { 0 };
        for top_down in [false, true] {
            for case in cases {
                let (dib_width, dib_height, destination_width, destination_height) = case;
                let image_size = if top_down {
                    0
                } else {
                    transparent_blt_tall_image_size(bits_per_pixel, dib_width, dib_height)
                };
                let dib = transparent_blt_tall_dib(
                    bits_per_pixel,
                    dib_width,
                    dib_height,
                    top_down,
                    image_size,
                    full_palette,
                    reserved,
                );
                let record = emf_transparent_blt_region_record_at(
                    &dib,
                    8,
                    10,
                    destination_width as i32,
                    destination_height as i32,
                    destination_width as i32,
                    destination_height as i32,
                    TRANSPARENT_BLT_TALL_COLOR,
                    0x00ff_ffff,
                );
                let pixels = emf_transparent_blt_tall_pixels(
                    record,
                    destination_width,
                    destination_height,
                    true,
                );
                assert_emf_transparent_blt_tall_pixels(
                    &pixels,
                    bits_per_pixel,
                    top_down,
                    case,
                    [255, 255, 0, 255],
                );
            }

            let case = (4, 8, 3, 5);
            let (dib_width, dib_height, destination_width, destination_height) = case;
            let dib = transparent_blt_tall_dib(
                bits_per_pixel,
                dib_width,
                dib_height,
                top_down,
                if top_down {
                    0
                } else {
                    transparent_blt_tall_image_size(bits_per_pixel, dib_width, dib_height)
                },
                full_palette,
                reserved,
            );
            let record = emf_transparent_blt_region_record_at(
                &dib,
                8,
                10,
                destination_width as i32,
                destination_height as i32,
                destination_width as i32,
                destination_height as i32,
                TRANSPARENT_BLT_TALL_COLOR,
                0x00ff_ffff,
            );
            let pixels = emf_transparent_blt_tall_pixels(
                record,
                destination_width,
                destination_height,
                false,
            );
            assert_emf_transparent_blt_tall_pixels(
                &pixels,
                bits_per_pixel,
                top_down,
                case,
                [0, 0, 0, 0],
            );
        }
    }
}

#[test]
fn emf_palette_records_track_selection_save_restore_and_delete() {
    let palette = emf_palette_create(1, 2, 0xa5);
    let records = [
        palette,
        emf_palette_select(1),
        emf_palette_entries(1, 0, 2, 0x5a),
        emf_palette_realize(),
        emf_record(33, &[]),
        emf_palette_select(0x8000_000f),
        emf_record(34, &[-1]),
        emf_palette_select(0x8000_000f),
        emf_palette_resize(1, 3),
        emf_record(37, &[1]),
        emf_palette_realize(),
        emf_record(37, &[0x8000_000fu32 as i32]),
        emf_record(40, &[1]),
    ];
    assert_emf_work_at(&records, 96, 48, 12);
    assert_emf_work_at(&[emf_palette_realize()], 1, 1, 1);
    assert_emf_ok_at(&[emf_palette_select(0x8000_000f)], 1, 1);
}

#[test]
fn emf_palette_records_reject_invalid_layouts_objects_and_paths() {
    let palette = emf_palette_create(1, 2, 0);
    let brush = emf_record(39, &[1, 0, 0x0000_00ff, 0]);
    assert_emf_ok_at(std::slice::from_ref(&palette), 96, 48);
    let mut invalid = Vec::new();

    for record in [
        emf_record(48, &[]),
        emf_record(48, &[0]),
        emf_record(48, &[2]),
        emf_record(48, &[0x8000_000eu32 as i32]),
        emf_record(48, &[0x8000_000fu32 as i32, 0]),
        emf_palette_create_bytes(0, 0x0300, 1, &[0; 4]),
        emf_palette_create_bytes(1, 0x02ff, 1, &[0; 4]),
        emf_palette_create_bytes(1, 0x0300, 0, &[]),
        emf_palette_create_bytes(1, 0x0300, 1, &[]),
        emf_palette_create_bytes(1, 0x0300, 1, &[0; 5]),
        emf_palette_create(1, 1025, 0),
        emf_palette_entries_bytes(1, 0, 0, &[]),
        emf_palette_entries_bytes(1, 0, 1, &[]),
        emf_palette_entries_bytes(1, 0, 1, &[0; 5]),
        emf_record(51, &[1]),
        emf_record(51, &[1, 0]),
        emf_record(51, &[1, 2]),
        emf_record(52, &[0]),
    ] {
        invalid.push(vec![record]);
    }

    invalid.push(vec![palette.clone(), palette.clone()]);
    invalid.push(vec![brush.clone(), emf_palette_select(1)]);
    invalid.push(vec![brush.clone(), emf_palette_entries(1, 0, 1, 0)]);
    invalid.push(vec![brush, emf_palette_resize(1, 2)]);
    invalid.push(vec![emf_palette_entries(1, 0, 1, 0)]);
    invalid.push(vec![emf_palette_resize(1, 2)]);
    invalid.push(vec![palette.clone(), emf_palette_entries(1, 1, 2, 0)]);
    invalid.push(vec![
        palette.clone(),
        emf_palette_entries(1, u32::MAX, 1, 0),
    ]);
    invalid.push(vec![palette.clone(), emf_palette_entries(1, 0, 1025, 0)]);
    invalid.push(vec![palette.clone(), emf_palette_resize(1, 0)]);
    invalid.push(vec![palette.clone(), emf_palette_resize(1, 1025)]);
    invalid.push(vec![
        palette.clone(),
        emf_palette_select(1),
        emf_palette_resize(1, 3),
    ]);
    invalid.push(vec![
        palette.clone(),
        emf_palette_select(1),
        emf_record(33, &[]),
        emf_palette_select(0x8000_000f),
        emf_palette_resize(1, 3),
    ]);
    invalid.push(vec![
        palette.clone(),
        emf_palette_select(1),
        emf_record(40, &[1]),
    ]);
    invalid.push(vec![
        palette.clone(),
        emf_palette_select(1),
        emf_record(33, &[]),
        emf_palette_select(0x8000_000f),
        emf_record(40, &[1]),
    ]);
    invalid.push(vec![
        palette.clone(),
        emf_palette_select(1),
        emf_record(33, &[]),
        emf_palette_select(0x8000_000f),
        emf_record(34, &[-1]),
        emf_record(40, &[1]),
    ]);

    for record in [
        emf_palette_select(0x8000_000f),
        palette.clone(),
        emf_palette_realize(),
    ] {
        invalid.push(vec![path_record(59), record, path_record(60)]);
    }
    for record in [emf_palette_entries(1, 0, 1, 0), emf_palette_resize(1, 2)] {
        invalid.push(vec![
            palette.clone(),
            path_record(59),
            record,
            path_record(60),
        ]);
    }

    assert_emf_sequences_invalid(&invalid, 96, 48);
}

#[test]
fn emf_palette_records_are_isolated_from_monochrome_pattern_brushes() {
    let palette = emf_palette_create(2, 2, 0);
    let mono = emf_pattern_brush_record(93, 1, 2, &mono_pattern_dib(0), 36);
    let color = emf_pattern_brush_record(94, 1, 0, &dib_crop_pattern(false, 0), 36);

    for mut records in [
        vec![palette.clone()],
        vec![emf_palette_select(0x8000_000f)],
        vec![emf_record(37, &[0x8000_000fu32 as i32])],
        vec![palette.clone(), emf_palette_entries(2, 0, 1, 0)],
        vec![palette.clone(), emf_palette_resize(2, 3)],
        vec![emf_palette_realize()],
    ] {
        records.push(mono.clone());
        assert_emf_rejected_at(&records, 96, 48);
    }
    for record in [
        emf_palette_select(0x8000_000f),
        emf_palette_create(2, 1, 0),
        emf_palette_realize(),
        emf_record(37, &[0x8000_000fu32 as i32]),
    ] {
        assert_emf_rejected_at(&[mono.clone(), record], 96, 48);
    }
    assert_emf_rejected_at(
        &[
            palette.clone(),
            emf_palette_select(2),
            emf_palette_select(0x8000_000f),
            emf_record(40, &[2]),
            mono,
        ],
        96,
        48,
    );
    assert_emf_ok_at(
        &[palette.clone(), emf_palette_select(2), color.clone()],
        96,
        48,
    );
    assert_emf_ok_at(&[color, palette], 96, 48);
}

#[test]
fn emf_palette_records_charge_entries_and_enforce_work_limits() {
    let full = emf_palette_create(1, 1024, 0);
    let set_full = emf_palette_entries(1, 0, 1024, 0);
    assert_emf_work_at(std::slice::from_ref(&full), 1, 1, 1024);
    assert_emf_work_at(
        &[
            full.clone(),
            emf_palette_select(1),
            set_full.clone(),
            emf_palette_realize(),
        ],
        1,
        1,
        3072,
    );
    assert_emf_work_at(
        &[emf_palette_create(1, 1, 0), emf_palette_resize(1, 1024)],
        1,
        1,
        1025,
    );

    let mut exact = vec![full.clone()];
    for _ in 0..31 {
        exact.push(set_full.clone());
    }
    assert_emf_work_at(&exact, 1, 1, 32768);
    let mut over = exact;
    over.push(set_full);
    assert_emf_rejected_at(&over, 1, 1);

    assert_emf_work_at(&[emf_palette_realize()], 1, 1, 1);
    assert_emf_ok_at(std::slice::from_ref(&full), 256, 256);
    assert_emf_rejected_at(&[full], 257, 256);
}

#[cfg(windows)]
#[test]
fn real_emf_palette_records_leave_private_memory_pixels_unchanged() {
    let baseline = decode_rgba(&red_emf(96, 48));
    for generic_selection in [false, true] {
        let select_palette = if generic_selection {
            emf_record(37, &[2])
        } else {
            emf_palette_select(2)
        };
        let select_default = if generic_selection {
            emf_record(37, &[0x8000_000fu32 as i32])
        } else {
            emf_palette_select(0x8000_000f)
        };
        let records = vec![
            emf_palette_create(2, 2, 0),
            select_palette.clone(),
            emf_palette_entries(2, 0, 2, 0),
            emf_palette_realize(),
            emf_record(39, &[1, 0, 0x0000_00ff, 0]),
            emf_record(37, &[1]),
            emf_record(37, &[0x8000_0008u32 as i32]),
            emf_record(43, &[8, 8, 88, 40]),
            emf_record(37, &[0x8000_0000u32 as i32]),
            emf_record(40, &[1]),
            select_default.clone(),
            emf_palette_resize(2, 3),
            select_palette,
            emf_palette_realize(),
            select_default,
            emf_record(40, &[2]),
        ];
        let pixels = decode_emf_rgba(&records, 96, 48);
        assert_eq!(pixels.dimensions(), baseline.dimensions());
        assert_eq!(
            pixels.as_raw(),
            baseline.as_raw(),
            "generic_selection={generic_selection}"
        );
    }
}

#[test]
fn wmf_palette_records_track_selection_save_restore_resize_and_delete() {
    let records = [
        wmf_palette_create(2, 0xa5),
        wmf_palette_select(0),
        wmf_palette_entries(0, 2, 0x5a),
        wmf_palette_realize(),
        wmf_record(0x001e, &[]),
        wmf_record(0x012d, &[0x800f]),
        wmf_record(0x0127, &[0xffff]),
        wmf_palette_resize(3),
        wmf_palette_entries(1, 2, 0xa5),
        wmf_record(0x012d, &[0x800f]),
        wmf_palette_realize(),
        wmf_record(0x01f0, &[0]),
        wmf_palette_create(1, 0),
        wmf_palette_select(0),
        wmf_palette_realize(),
    ];
    assert_wmf_work(&records, 14);
    assert_eq!(
        inspect(&recorded_frame_wmf(&records, [0, 0, 96, 48]))
            .unwrap()
            .primitive_work,
        14
    );
    assert_wmf_work_at(&[wmf_palette_realize()], 1, 1, 1);
}

#[test]
fn wmf_animate_palette_requires_selected_extent_exact_layout_and_work() {
    let records = [
        wmf_palette_create(3, 0),
        wmf_palette_select(0),
        wmf_palette_animate(0, 3, 0x5a),
        wmf_palette_animate(1, 2, 0xa5),
        wmf_palette_realize(),
    ];
    assert_wmf_work(&records, 11);
    assert_eq!(
        inspect(&recorded_frame_wmf(&records, [0, 0, 96, 48]))
            .unwrap()
            .primitive_work,
        11
    );

    let palette = wmf_palette_create(2, 0);
    let invalid = [
        vec![wmf_record(0x0436, &[])],
        vec![palette.clone(), wmf_palette_animate(0, 2, 0)],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_palette_animate_bytes(0, 0, &[]),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_palette_animate(0, 1, 0),
            wmf_palette_animate_bytes(0, 1, &[0; 2]),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_palette_animate_bytes(0, 1, &[0; 8]),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_palette_animate(1, 2, 0),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_palette_animate(u16::MAX, 1, 0),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_palette_resize(1),
            wmf_palette_animate(1, 1, 0),
        ],
        vec![
            palette,
            wmf_record(0x012d, &[0x800f]),
            wmf_palette_animate(0, 1, 0),
        ],
    ];
    assert_wmf_sequences_invalid(&invalid, 96, 48);
}

#[test]
fn wmf_palette_records_reject_invalid_layouts_objects_and_selection() {
    let palette = wmf_palette_create(2, 0);
    let brush = wmf_record(0x02fc, &[0, 0xff, 0, 0]);
    assert_wmf_ok(std::slice::from_ref(&palette));

    for record in [
        wmf_record(0x00f7, &[]),
        wmf_palette_create_bytes(0x02ff, 1, &[0; 4]),
        wmf_palette_create_bytes(0x0300, 0, &[]),
        wmf_palette_create_bytes(0x0300, 1, &[]),
        wmf_palette_create_bytes(0x0300, 1, &[0; 8]),
        wmf_palette_create(1025, 0),
        wmf_record(0x0234, &[]),
        wmf_record(0x0234, &[0, 0]),
        wmf_palette_select(8),
        wmf_record(0x0037, &[]),
        wmf_palette_entries_bytes(0, 0, &[]),
        wmf_palette_entries_bytes(0, 1, &[]),
        wmf_palette_entries_bytes(0, 1, &[0; 8]),
        wmf_palette_entries_bytes(0, 1025, &[]),
        wmf_palette_entries(0, 1, 0),
        wmf_record(0x0035, &[0]),
        wmf_record(0x0139, &[]),
        wmf_record(0x0139, &[0, 0]),
        wmf_palette_resize(2),
    ] {
        assert_wmf_rejected(&[record]);
    }

    let invalid = vec![
        vec![brush.clone(), wmf_palette_select(0)],
        vec![palette.clone(), wmf_record(0x012d, &[0])],
        vec![palette.clone(), wmf_palette_entries(0, 1, 0)],
        vec![palette.clone(), wmf_palette_resize(2)],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_palette_entries(1, 2, 0),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_palette_entries(u16::MAX, 1, 0),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_palette_resize(0),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_palette_resize(1025),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_record(0x01f0, &[0]),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_record(0x001e, &[]),
            wmf_record(0x012d, &[0x800f]),
            wmf_record(0x01f0, &[0]),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_record(0x012d, &[0x800f]),
            wmf_palette_entries(0, 1, 0),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_record(0x012d, &[0x800f]),
            wmf_palette_resize(2),
        ],
        vec![
            palette.clone(),
            wmf_palette_select(0),
            wmf_record(0x012d, &[0x800f]),
            wmf_record(0x01f0, &[0]),
            wmf_palette_select(0),
        ],
    ];
    assert_wmf_sequences_invalid(&invalid, 96, 48);

    let exhausted = vec![wmf_palette_create(1, 0); 9];
    assert_wmf_rejected(&exhausted);

    assert_wmf_ok(&[
        palette,
        wmf_palette_select(0),
        wmf_record(0x001e, &[]),
        wmf_palette_resize(3),
        wmf_record(0x0127, &[0xffff]),
        wmf_palette_entries(0, 3, 0),
    ]);
}

#[test]
fn wmf_palette_records_charge_entries_and_enforce_work_limits() {
    let full = wmf_palette_create(1024, 0);
    let set_full = wmf_palette_entries(0, 1024, 0);
    assert_wmf_work_at(std::slice::from_ref(&full), 1, 1, 1024);
    assert_wmf_work_at(
        &[
            full.clone(),
            wmf_palette_select(0),
            set_full.clone(),
            wmf_palette_realize(),
        ],
        1,
        1,
        3072,
    );
    assert_wmf_work_at(
        &[
            wmf_palette_create(1, 0),
            wmf_palette_select(0),
            wmf_palette_resize(1024),
        ],
        1,
        1,
        1025,
    );

    let mut exact = vec![full.clone(), wmf_palette_select(0)];
    for _ in 0..31 {
        exact.push(set_full.clone());
    }
    assert_wmf_work_at(&exact, 1, 1, 32768);
    let mut over = exact;
    over.push(set_full);
    assert_wmf_rejected_at(&over, 1, 1);

    assert_wmf_ok_at(std::slice::from_ref(&full), 256, 256);
    assert_wmf_rejected_at(&[full], 257, 256);
}

#[cfg(windows)]
#[test]
fn real_wmf_palette_records_leave_private_memory_pixels_unchanged() {
    let baseline = decode_rgba(&red_wmf());
    let records = vec![
        wmf_record(0x0103, &[8]),
        wmf_record(0x020c, &[48, 96]),
        wmf_record(0x020e, &[48, 96]),
        wmf_palette_create(2, 0),
        wmf_palette_select(0),
        wmf_palette_entries(0, 2, 0),
        wmf_palette_animate(0, 2, 0),
        wmf_palette_realize(),
        wmf_palette_resize(3),
        wmf_palette_entries(1, 2, 0),
        wmf_palette_animate(1, 2, 0),
        wmf_palette_realize(),
        wmf_record(0x02fc, &[0, 0xff, 0, 0]),
        wmf_record(0x012d, &[1]),
        wmf_record(0x012d, &[0x8008]),
        wmf_record(0x041b, &[40, 88, 8, 8]),
    ];
    let pixels = decode_wmf_rgba(&records, 96, 48);
    assert_eq!(pixels.dimensions(), baseline.dimensions());
    assert_eq!(pixels.as_raw(), baseline.as_raw());
}

#[test]
fn wmf_set_dib_to_dev_admits_full_bottom_up_24_bit_copy() {
    for image_size in [0, 24] {
        let dib = wmf_dib_24(3, 2, image_size);
        let record = wmf_set_dib_to_dev(&dib, 8, 10);
        assert_wmf_work(std::slice::from_ref(&record), 6);
        let ordinary = recorded_frame_wmf(std::slice::from_ref(&record), [0, 0, 96, 48]);
        assert_eq!(inspect(&ordinary).unwrap().primitive_work, 6);

        let mut extremes = record;
        put16(&mut extremes, 20, i16::MIN as u16);
        put16(&mut extremes, 22, i16::MAX as u16);
        assert_wmf_ok(&[extremes]);
    }
}

#[test]
fn wmf_set_dib_to_dev_admits_full_direct_color_and_top_down_copies() {
    for bits_per_pixel in [16u16, 32] {
        let stride = (2 * usize::from(bits_per_pixel)).div_ceil(32) * 4;
        let pixel_bytes = stride * 2;
        for height in [2i32, -2] {
            for image_size in [0, pixel_bytes as u32] {
                let dib = wmf_dib_direct(2, height, bits_per_pixel, image_size);
                let record = wmf_set_dib_to_dev_bytes(&dib, [0, 2, 0, 0, 0, 2, 2, 10, 8]);
                assert_wmf_work(std::slice::from_ref(&record), 4);
                let ordinary = recorded_frame_wmf(std::slice::from_ref(&record), [0, 0, 96, 48]);
                assert_eq!(inspect(&ordinary).unwrap().primitive_work, 4);

                let mut extremes = record;
                put16(&mut extremes, 20, i16::MIN as u16);
                put16(&mut extremes, 22, i16::MAX as u16);
                assert_wmf_ok(&[extremes]);
            }
        }
    }
}

#[test]
fn wmf_set_dib_to_dev_admits_bounded_scan_bands_and_horizontal_crops() {
    let mut dibs = vec![wmf_dib_24(4, 4, 0), wmf_dib_24(4, -4, 48)];
    for bits_per_pixel in [16u16, 32] {
        let stride = (4 * usize::from(bits_per_pixel)).div_ceil(32) * 4;
        for height in [4, -4] {
            dibs.push(wmf_dib_direct(
                4,
                height,
                bits_per_pixel,
                (stride * 4) as u32,
            ));
        }
    }
    for bits_per_pixel in [1u16, 4, 8] {
        for top_down in [false, true] {
            dibs.push(indexed_pattern_fixture(bits_per_pixel, 4, top_down, 0, false).1);
        }
    }

    for dib in dibs {
        let record = wmf_set_dib_to_dev_bytes(&dib, [0, 2, 0, 0, 1, 2, 2, 10, 8]);
        assert_wmf_work(std::slice::from_ref(&record), 16);
        assert_eq!(
            inspect(&recorded_frame_wmf(
                std::slice::from_ref(&record),
                [0, 0, 96, 48],
            ))
            .unwrap()
            .primitive_work,
            16
        );
    }

    let dib = wmf_dib_24(4, 4, 0);
    for header in [
        [0, 1, 0, 0, 0, 1, 4, 10, 8],
        [0, 2, 0, 0, 1, 2, 2, 10, 8],
        [0, 3, 0, 0, 1, 3, 3, 10, 8],
        [0, 4, 0, 0, 3, 4, 1, 10, 8],
    ] {
        let record = wmf_set_dib_to_dev_bytes(&dib, header);
        assert_wmf_work(std::slice::from_ref(&record), 16);
    }

    let mut extremes = wmf_set_dib_to_dev_bytes(&dib, [0, 2, 0, 0, 1, 2, 2, 10, 8]);
    put16(&mut extremes, 20, i16::MIN as u16);
    put16(&mut extremes, 22, i16::MAX as u16);
    assert_wmf_ok(&[extremes]);
}

#[test]
fn wmf_set_dib_to_dev_rejects_invalid_direct_color_layouts() {
    let mut invalid = Vec::new();
    for bits_per_pixel in [16u16, 32] {
        let dib = wmf_dib_direct(3, 2, bits_per_pixel, 0);
        let header = [0, 2, 0, 0, 0, 2, 3, 10, 8];
        let base = wmf_set_dib_to_dev_bytes(&dib, header);
        let dib_at = 24;

        for (offset, value) in [
            (0usize, 41u32),
            (4, 0),
            (4, (-1i32) as u32),
            (8, 0),
            (16, 1),
            (20, 1),
            (32, 1),
            (36, 1),
        ] {
            invalid.push(mutated32(&base, dib_at + offset, value));
        }
        invalid.push(mutated16(&base, dib_at + 12, 2));

        invalid.push(wmf_set_dib_to_dev_bytes(&dib[..dib.len() - 2], header));
        invalid.push(wmf_set_dib_to_dev_bytes(
            &[dib.as_slice(), &[0, 0]].concat(),
            header,
        ));

        if bits_per_pixel == 16 {
            let unpadded = wmf_dib_direct(3, 2, bits_per_pixel, 0);
            let stride = (3 * usize::from(bits_per_pixel)).div_ceil(32) * 4;
            let row_bytes = 3 * usize::from(bits_per_pixel) / 8;
            let mut packed = unpadded[..40].to_vec();
            for row in 0..2 {
                let start = 40 + row * stride;
                packed.extend_from_slice(&unpadded[start..start + row_bytes]);
            }
            invalid.push(wmf_set_dib_to_dev_bytes(&packed, header));
        }

        invalid.push(wmf_dib_record(false, &dib));
        invalid.push(wmf_dib_record(true, &dib));
        invalid.push(wmf_dib_stretch_blt_record(&dib));
    }

    for bits_per_pixel in [0u16, 2, 12, 64] {
        let mut dib = wmf_dib_24(3, 2, 0);
        put16(&mut dib, 14, bits_per_pixel);
        invalid.push(wmf_set_dib_to_dev_bytes(&dib, [0, 2, 0, 0, 0, 2, 3, 10, 8]));
    }

    assert_wmf_invalid(&invalid, 96, 48);
}

#[test]
fn wmf_set_dib_to_dev_rejects_noncanonical_layouts_and_dib_variants() {
    let dib = wmf_dib_24(3, 2, 0);
    let base = wmf_set_dib_to_dev(&dib, 8, 10);
    let mut invalid = Vec::new();

    extend16(
        &mut invalid,
        &base,
        &[
            (4usize, 0x0c33u16),
            (6, 1),
            (6, 2),
            (8, 0),
            (8, 1),
            (8, 3),
            (10, 1),
            (12, 1),
            (12, (-1i16) as u16),
            (14, 1),
            (14, (-1i16) as u16),
            (16, 0),
            (16, 1),
            (16, 3),
            (18, 0),
            (18, 4),
        ],
    );
    for (scan_count, start_scan, y_dib, x_dib, height, width) in [
        (2u16, 1u16, 0i16, 0i16, 2u16, 3u16),
        (2, 0, 1, 0, 2, 3),
        (2, 0, -1, 0, 2, 3),
        (2, 0, 0, -1, 2, 3),
        (2, 0, 0, 3, 2, 3),
        (2, 0, 0, 2, 2, 2),
        (2, 0, 0, i16::MAX, 2, 1),
        (3, 0, 0, 0, 3, 3),
        (1, 0, 0, 0, 2, 3),
        (2, 0, 0, 0, 1, 3),
        (0, 0, 0, 0, 0, 3),
        (2, 0, 0, 0, 2, 0),
    ] {
        let mut record = base.clone();
        for (offset, value) in [
            (8usize, scan_count),
            (10, start_scan),
            (12, y_dib as u16),
            (14, x_dib as u16),
            (16, height),
            (18, width),
        ] {
            put16(&mut record, offset, value);
        }
        invalid.push(record);
    }

    let dib_at = 24;
    for (offset, value) in [
        (0usize, 41u32),
        (4, 0),
        (4, (-1i32) as u32),
        (8, 0),
        (16, 1),
        (20, 25),
        (32, 1),
        (36, 1),
    ] {
        invalid.push(mutated32(&base, dib_at + offset, value));
    }
    for (offset, value) in [(12usize, 2u16), (14, 12)] {
        invalid.push(mutated16(&base, dib_at + offset, value));
    }

    invalid.push(wmf_set_dib_to_dev_bytes(
        &dib[..dib.len() - 2],
        [0, 2, 0, 0, 0, 2, 3, 10, 8],
    ));
    invalid.push(wmf_set_dib_to_dev_bytes(
        &[dib.as_slice(), &[0, 0]].concat(),
        [0, 2, 0, 0, 0, 2, 3, 10, 8],
    ));
    let mut packed = dib[..40].to_vec();
    for row in 0..2 {
        let start = 40 + row * 12;
        packed.extend_from_slice(&dib[start..start + 9]);
    }
    invalid.push(wmf_set_dib_to_dev_bytes(
        &packed,
        [0, 2, 0, 0, 0, 2, 3, 10, 8],
    ));

    let mut truncated = base.clone();
    truncated.truncate(truncated.len() - 2);
    let words = (truncated.len() / 2) as u32;
    put32(&mut truncated, 0, words);
    invalid.push(truncated);

    let mut trailing = base.clone();
    trailing.extend_from_slice(&[0, 0]);
    let words = (trailing.len() / 2) as u32;
    put32(&mut trailing, 0, words);
    invalid.push(trailing);

    let words = (base.len() / 2 + 1) as u32;
    let mut oversized_record = base;
    put32(&mut oversized_record, 0, words);
    invalid.push(oversized_record);
    invalid.push(wmf_byte_record(0x0d33, &[0; 16]));

    assert_wmf_invalid(&invalid, 96, 48);

    let unframed = wmf(&[wmf_set_dib_to_dev(&dib, 8, 10)], 96, 48)[22..].to_vec();
    assert!(inspect(&unframed).is_err());
}

#[test]
fn wmf_set_dib_to_dev_counts_pixels_against_aggregate_and_joint_limits() {
    let maximum = wmf_set_dib_to_dev(&wmf_dib_24(256, 128, 0), 0, 0);
    assert_wmf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
    assert_wmf_rejected_at(&[maximum.clone(), maximum], 1, 1);

    let oversized = wmf_set_dib_to_dev(&wmf_dib_24(257, 128, 0), 0, 0);
    assert_wmf_rejected_at(&[oversized], 1, 1);

    let cropped = wmf_set_dib_to_dev_bytes(&wmf_dib_24(256, 128, 0), [0, 1, 0, 0, 255, 1, 1, 0, 0]);
    assert_wmf_work_at(std::slice::from_ref(&cropped), 1, 1, 32768);
    assert_wmf_rejected_at(&[cropped.clone(), cropped], 1, 1);

    let balanced = wmf_set_dib_to_dev(&wmf_dib_24(256, 8, 0), 0, 0);
    assert_wmf_ok_at(std::slice::from_ref(&balanced), 256, 128);
    assert_wmf_rejected_at(&[balanced], 257, 128);

    for bits_per_pixel in [16u16, 32] {
        let maximum = wmf_set_dib_to_dev(&wmf_dib_direct(256, 128, bits_per_pixel, 0), 0, 0);
        assert_wmf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
        assert_wmf_rejected_at(&[maximum.clone(), maximum], 1, 1);
        let cropped = wmf_set_dib_to_dev_bytes(
            &wmf_dib_direct(256, 128, bits_per_pixel, 0),
            [0, 1, 0, 0, 255, 1, 1, 0, 0],
        );
        assert_wmf_work_at(std::slice::from_ref(&cropped), 1, 1, 32768);
        assert_wmf_rejected_at(&[cropped.clone(), cropped], 1, 1);
        let oversized = wmf_set_dib_to_dev(&wmf_dib_direct(257, 128, bits_per_pixel, 0), 0, 0);
        assert_wmf_rejected_at(&[oversized], 1, 1);
    }
}

#[cfg(windows)]
#[test]
fn real_wmf_set_dib_to_dev_renders_exact_opaque_pixels() {
    let expected = [
        (8, 10, [255, 0, 0, 255]),
        (9, 10, [0, 255, 0, 255]),
        (10, 10, [0, 0, 255, 255]),
        (8, 11, [255, 255, 0, 255]),
        (9, 11, [255, 0, 255, 255]),
        (10, 11, [0, 255, 255, 255]),
        (7, 10, [0, 0, 0, 0]),
        (11, 10, [0, 0, 0, 0]),
        (8, 9, [0, 0, 0, 0]),
        (8, 12, [0, 0, 0, 0]),
    ];
    for image_size in [0, 24] {
        let dib = wmf_dib_test_pattern(false, image_size);
        let record = wmf_set_dib_to_dev(&dib, 8, 10);
        let pixels = decode_wmf_rgba(std::slice::from_ref(&record), 96, 48);
        assert_eq!(pixels.dimensions(), (96, 48));
        for (x, y, color) in expected {
            assert_eq!(
                pixels.get_pixel(x, y).0,
                color,
                "image_size={image_size} at ({x}, {y})"
            );
        }
        let ordinary = recorded_frame_wmf(&[record], [0, 0, 96, 48]);
        assert_eq!(decode_rgba(&ordinary), pixels);
    }
}

#[cfg(windows)]
#[test]
fn real_wmf_set_dib_to_dev_renders_direct_color_and_top_down_pixels() {
    let expected = [
        (8, 10, [255, 0, 0, 255]),
        (9, 10, [0, 255, 0, 255]),
        (8, 11, [0, 0, 255, 255]),
        (9, 11, [255, 255, 255, 255]),
        (7, 10, [0, 0, 0, 0]),
        (10, 10, [0, 0, 0, 0]),
        (8, 9, [0, 0, 0, 0]),
        (8, 12, [0, 0, 0, 0]),
    ];
    for bits_per_pixel in [16u16, 32] {
        let stride = (2 * usize::from(bits_per_pixel)).div_ceil(32) * 4;
        for top_down in [false, true] {
            for image_size in [0, (stride * 2) as u32] {
                let dib = wmf_dib_direct_pattern(bits_per_pixel, top_down, image_size);
                let record = wmf_set_dib_to_dev_bytes(&dib, [0, 2, 0, 0, 0, 2, 2, 10, 8]);
                let pixels = decode_wmf_rgba(std::slice::from_ref(&record), 96, 48);
                assert_eq!(pixels.dimensions(), (96, 48));
                for (x, y, color) in expected {
                    assert_eq!(
                        pixels.get_pixel(x, y).0,
                        color,
                        "bits={bits_per_pixel} top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
                let ordinary = recorded_frame_wmf(&[record], [0, 0, 96, 48]);
                assert_eq!(decode_rgba(&ordinary), pixels);
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn real_wmf_set_dib_to_dev_renders_bounded_bands_and_horizontal_crops() {
    for top_down in [false, true] {
        let dib = dib_crop_pattern(top_down, 0);
        for height in 1..=4u16 {
            for (x_dib, width) in [(0u16, 4u16), (1, 2), (3, 1)] {
                let record =
                    wmf_set_dib_to_dev_bytes(&dib, [0, height, 0, 0, x_dib, height, width, 10, 8]);
                let pixels = decode_wmf_rgba(std::slice::from_ref(&record), 96, 48);
                let source_y = if top_down { 0 } else { 4 - usize::from(height) };
                for y in 0..usize::from(height) {
                    for x in 0..usize::from(width) {
                        assert_eq!(
                            pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                            dib_crop_color(usize::from(x_dib) + x, source_y + y),
                            "top_down={top_down} height={height} x_dib={x_dib} width={width} at ({x}, {y})"
                        );
                    }
                }
                assert_transparent_pixels_in(
                    &pixels,
                    &[
                        (7, 10),
                        (8 + u32::from(width), 10),
                        (8, 9),
                        (8, 10 + u32::from(height)),
                    ],
                    &format!("top_down={top_down} height={height} x_dib={x_dib} width={width}"),
                );
                if height == 2 && x_dib == 1 {
                    let ordinary = recorded_frame_wmf(&[record], [0, 0, 96, 48]);
                    assert_eq!(decode_rgba(&ordinary), pixels);
                }
            }
        }
    }

    for bits_per_pixel in [1u16, 4, 8] {
        for top_down in [false, true] {
            let (palette, dib) = indexed_pattern_fixture(bits_per_pixel, 4, top_down, 0, false);
            let record = wmf_set_dib_to_dev_bytes(&dib, [0, 2, 0, 0, 1, 2, 2, 10, 8]);
            let pixels = decode_wmf_rgba(std::slice::from_ref(&record), 96, 48);
            let source_y = if top_down { 0 } else { 2 };
            assert_wmf_indexed_dib_pixels(
                &pixels,
                &palette,
                bits_per_pixel,
                1,
                source_y,
                2,
                2,
                8,
                10,
            );
            assert_transparent_pixels_in(
                &pixels,
                &[(7, 10), (10, 10), (8, 9), (8, 12)],
                &format!("bits={bits_per_pixel} top_down={top_down}"),
            );
        }
    }

    for bits_per_pixel in [16u16, 32] {
        for top_down in [false, true] {
            let dib = wmf_dib_direct_crop_pattern(bits_per_pixel, top_down, 0);
            let record = wmf_set_dib_to_dev_bytes(&dib, [0, 2, 0, 0, 1, 2, 2, 10, 8]);
            let pixels = decode_wmf_rgba(std::slice::from_ref(&record), 96, 48);
            let source_y = if top_down { 0 } else { 2 };
            for y in 0..2usize {
                for x in 0..2usize {
                    let color = dib_crop_color(1 + x, source_y + y);
                    let expected = if bits_per_pixel == 16 {
                        direct_color_16(color)
                    } else {
                        color
                    };
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                        expected,
                        "bits={bits_per_pixel} top_down={top_down} at ({x}, {y})"
                    );
                }
            }
            assert_transparent_pixels_in(
                &pixels,
                &[(7, 10), (10, 10), (8, 9), (8, 12)],
                &format!("bits={bits_per_pixel} top_down={top_down}"),
            );
        }
    }
}

#[test]
fn wmf_neutral_escapes_admit_exact_layouts_without_work() {
    let drawing = vec![
        wmf_record(0x02fc, &[0, 0xff, 0, 0]),
        wmf_record(0x012d, &[0]),
        wmf_record(0x012d, &[0x8008]),
        wmf_record(0x041b, &[40, 88, 8, 8]),
        wmf_record(0x012d, &[0x8000]),
        wmf_record(0x01f0, &[0]),
    ];
    let escapes = wmf_neutral_escape_records();

    let baseline = inspect(&wmf(&drawing, 96, 48)).unwrap().primitive_work;
    let mut with_escapes = escapes.clone();
    with_escapes.extend(drawing.iter().cloned());
    with_escapes.push(wmf_escape_record(15, b"trailing!\0"));
    assert_wmf_work(&with_escapes, baseline);

    let frame_baseline = inspect(&recorded_frame_wmf(&drawing, [0, 0, 96, 48]))
        .unwrap()
        .primitive_work;
    let mut frame_records = escapes;
    frame_records.extend(drawing.iter().cloned());
    frame_records.push(wmf_escape_record(15, b"trailing!\0"));
    assert_eq!(
        inspect(&recorded_frame_wmf(&frame_records, [0, 0, 96, 48]))
            .unwrap()
            .primitive_work,
        frame_baseline
    );

    let max_comment = wmf_escape_record(15, &vec![0; 65_534]);
    assert_wmf_work(&[max_comment], 1);
}

#[test]
fn wmf_neutral_escapes_reject_unknown_functions_and_bad_layouts() {
    let mut invalid = vec![
        wmf_record(0x0626, &[]),
        wmf_record(0x0626, &[15]),
        wmf_escape_declared(15, 3, &[1, 0, 0, 0]),
        wmf_escape_declared(15, 4, &[0, 0]),
        wmf_escape_declared(15, 2, &[0, 0, 0, 0]),
        wmf_escape_declared(15, u16::MAX, &vec![0; 65_536]),
        wmf_escape_record(14, &[0, 0]),
        wmf_escape_declared(17, 2, &[]),
        wmf_escape_declared(17, 2, &[0, 0, 0, 0]),
        wmf_escape_record(25, &[8, 0, 8, 0, 16, 0, 16, 0, 1, 0, 0xff, 0xff]),
    ];
    for function in [0, 1, 2, 10, 11, 12, 13, 19, 20, 37, 40, 0x1000, 0xffff] {
        invalid.push(wmf_escape_record(function, &[0, 0]));
    }
    for function in [8, 17, 21, 22, 23, 32, 33, 38, 39] {
        invalid.push(wmf_escape_record(function, &[]));
        invalid.push(wmf_escape_record(function, &[0, 0, 0, 0]));
    }
    let mut truncated = wmf_escape_record(15, b"hi");
    truncated.truncate(truncated.len() - 2);
    invalid.push(truncated);
    assert_wmf_invalid(&invalid, 96, 48);
}

#[cfg(windows)]
#[test]
fn real_wmf_neutral_escapes_leave_private_memory_pixels_unchanged() {
    let baseline = decode_rgba(&red_wmf());
    let mut records = vec![
        wmf_record(0x0103, &[8]),
        wmf_record(0x020c, &[48, 96]),
        wmf_record(0x020e, &[48, 96]),
    ];
    records.extend(wmf_neutral_escape_records());
    records.extend([
        wmf_record(0x02fc, &[0, 0xff, 0, 0]),
        wmf_record(0x012d, &[0]),
        wmf_record(0x012d, &[0x8008]),
        wmf_record(0x041b, &[40, 88, 8, 8]),
        wmf_record(0x012d, &[0x8000]),
        wmf_record(0x01f0, &[0]),
        wmf_escape_record(15, b"trailing comment!\0"),
    ]);
    let pixels = decode_wmf_rgba(&records, 96, 48);
    assert_eq!(pixels.dimensions(), baseline.dimensions());
    assert_eq!(pixels.as_raw(), baseline.as_raw());

    let line = |escapes: &[Vec<u8>]| {
        let mut records = vec![
            wmf_record(0x0103, &[8]),
            wmf_record(0x020c, &[48, 96]),
            wmf_record(0x020e, &[48, 96]),
        ];
        records.extend_from_slice(escapes);
        records.extend([
            wmf_record(0x02fa, &[0, 12, 0, 0x00ff, 0]),
            wmf_record(0x012d, &[0]),
            wmf_record(0x0214, &[24, 24]),
            wmf_record(0x0213, &[24, 60]),
            wmf_record(0x0213, &[60, 60]),
            wmf_record(0x0213, &[60, 12]),
        ]);
        decode_wmf_rgba(&records, 96, 48)
    };
    let plain = line(&[]);
    let with_state = line(&[
        wmf_escape_record(21, &[2, 0]),
        wmf_escape_record(22, &[2, 0]),
        wmf_escape_record(23, &[10, 0]),
        wmf_escape_record(15, b"line comment!\0"),
    ]);
    assert_eq!(with_state.dimensions(), plain.dimensions());
    assert_eq!(with_state.as_raw(), plain.as_raw());
}

#[test]
fn wmf_indexed_dib_transfers_admit_4_and_8_bit_palettes_with_full_work() {
    for bits_per_pixel in [4u16, 8] {
        for top_down in [false, true] {
            for image_size in [0u32, 16] {
                for full_palette in [false, true] {
                    let (_, dib) = indexed_pattern_fixture(
                        bits_per_pixel,
                        4,
                        top_down,
                        image_size,
                        full_palette,
                    );
                    let mut records = vec![wmf_dib_record(false, &dib), wmf_dib_record(true, &dib)];
                    let mut mirrored = wmf_dib_record(true, &dib);
                    put16(&mut mirrored, 20, (-4i16) as u16);
                    put16(&mut mirrored, 22, (-4i16) as u16);
                    records.push(mirrored);
                    records.push(wmf_dib_stretch_blt_record(&dib));
                    records.push(wmf_set_dib_to_dev(&dib, 8, 10));
                    for record in records {
                        assert_wmf_work(std::slice::from_ref(&record), 16);
                        assert_eq!(
                            inspect(&recorded_frame_wmf(
                                std::slice::from_ref(&record),
                                [0, 0, 96, 48],
                            ))
                            .unwrap()
                            .primitive_work,
                            16
                        );
                    }
                }
            }
        }
    }

    for top_down in [false, true] {
        for image_size in [0u32, 32] {
            for full_palette in [false, true] {
                let (_, mono) = indexed_pattern_fixture(1, 8, top_down, image_size, full_palette);
                let record = wmf_set_dib_to_dev(&mono, 8, 10);
                assert_wmf_work(std::slice::from_ref(&record), 64);
            }
        }
    }

    let palette = indexed_pattern_palette(4);
    let maximum = indexed_pattern_dib(256, 128, 4, &palette, 0, 0);
    let record = wmf_dib_record(false, &maximum);
    assert_wmf_work_at(std::slice::from_ref(&record), 1, 1, 32_768);
    assert_wmf_rejected_at(&[record.clone(), record], 1, 1);
}

#[test]
fn wmf_indexed_dib_transfers_reject_unsupported_depths_and_palette_layouts() {
    let (_, dib) = indexed_pattern_fixture(4, 4, false, 0, false);
    let base = wmf_dib_record(false, &dib);
    let dib_at = 22;
    let mut invalid = Vec::new();

    for bits in [0u16, 1, 2, 3, 16, 32] {
        invalid.push(mutated16(&base, dib_at + 14, bits));
    }
    for (offset, value) in [
        (0usize, 41u32),
        (4, 0),
        (8, 0),
        (16, 1),
        (20, 17),
        (32, 1),
        (36, 1),
    ] {
        invalid.push(mutated32(&base, dib_at + offset, value));
    }
    invalid.push(mutated16(&base, dib_at + 12, 2));
    invalid.push(mutated32(&base, dib_at + 40, 0x0100_0000));

    invalid.push(wmf_dib_record(false, &dib[..dib.len() - 2]));
    invalid.push(wmf_dib_record(false, &[dib.as_slice(), &[0, 0]].concat()));
    let mut missing_palette = dib[..40].to_vec();
    missing_palette.extend_from_slice(&dib[44..]);
    invalid.push(wmf_dib_record(false, &missing_palette));

    let (_, mono) = indexed_pattern_fixture(1, 8, false, 0, false);
    invalid.push(wmf_dib_record(false, &mono));
    invalid.push(wmf_dib_record(true, &mono));
    invalid.push(wmf_dib_stretch_blt_record(&mono));

    let set_base = wmf_set_dib_to_dev(&dib, 8, 10);
    for bits in [0u16, 2, 12] {
        invalid.push(mutated16(&set_base, 24 + 14, bits));
    }

    assert_wmf_invalid(&invalid, 96, 48);
}

#[cfg(windows)]
#[test]
fn real_wmf_indexed_dib_transfers_render_exact_palette_pixels() {
    for bits_per_pixel in [4u16, 8] {
        for top_down in [false, true] {
            let (palette, dib) = indexed_pattern_fixture(bits_per_pixel, 4, top_down, 0, false);
            for stretch in [false, true] {
                let record = wmf_dib_record(stretch, &dib);
                let pixels = decode_wmf_rgba(std::slice::from_ref(&record), 96, 48);
                assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 0, 0, 4, 4, 8, 10);
                assert_transparent_pixels(&pixels, &[(7, 10), (12, 10), (8, 9), (8, 14)]);
            }
            let mut mirrored = wmf_dib_record(true, &dib);
            for (offset, value) in [(20usize, -4i16), (22, -4), (24, 10), (26, 10)] {
                put16(&mut mirrored, offset, value as u16);
            }
            let pixels = decode_wmf_rgba(&[mirrored], 96, 48);
            for y in 0..4usize {
                for x in 0..4usize {
                    let index = usize::from(indexed_pattern_index(bits_per_pixel, x, y));
                    let color = palette[index];
                    assert_eq!(
                        pixels.get_pixel(10 - x as u32, 10 - y as u32).0,
                        [(color >> 16) as u8, (color >> 8) as u8, color as u8, 255],
                        "bits={bits_per_pixel} top_down={top_down} mirror at ({x}, {y})"
                    );
                }
            }
            let record = wmf_dib_stretch_blt_record(&dib);
            let pixels = decode_wmf_rgba(std::slice::from_ref(&record), 96, 48);
            assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 0, 0, 4, 4, 8, 10);
            let record = wmf_set_dib_to_dev(&dib, 8, 10);
            let pixels = decode_wmf_rgba(std::slice::from_ref(&record), 96, 48);
            assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 0, 0, 4, 4, 8, 10);
        }

        let (palette, dib) = indexed_pattern_fixture(bits_per_pixel, 4, false, 0, true);
        let pixels = decode_wmf_rgba(std::slice::from_ref(&wmf_dib_record(false, &dib)), 96, 48);
        assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 0, 0, 4, 4, 8, 10);

        let records = [
            wmf_palette_create(2, 0xff),
            wmf_palette_select(0),
            wmf_palette_realize(),
            wmf_dib_record(false, &dib),
        ];
        let pixels = decode_wmf_rgba(&records, 96, 48);
        assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 0, 0, 4, 4, 8, 10);

        let (palette, dib) = indexed_pattern_fixture(bits_per_pixel, 4, false, 0, false);
        for stretch in [false, true] {
            let record = wmf_dib_crop_record(stretch, &dib, [1, 1, 2, 2], [8, 10, 2, 2]);
            let pixels = decode_wmf_rgba(std::slice::from_ref(&record), 96, 48);
            assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 1, 1, 2, 2, 8, 10);
        }
        for top_down in [false, true] {
            let (palette, dib) = indexed_pattern_fixture(bits_per_pixel, 4, top_down, 0, false);
            let record = wmf_dib_crop_record(true, &dib, [1, 1, 2, 2], [10, 10, -2, -2]);
            let pixels = decode_wmf_rgba(&[record], 96, 48);
            for y in 0..2usize {
                for x in 0..2usize {
                    let index = usize::from(indexed_pattern_index(bits_per_pixel, x + 1, y + 1));
                    let color = palette[index];
                    assert_eq!(
                        pixels.get_pixel(10 - x as u32, 10 - y as u32).0,
                        [(color >> 16) as u8, (color >> 8) as u8, color as u8, 255],
                        "bits={bits_per_pixel} top_down={top_down} crop mirror at ({x}, {y})"
                    );
                }
            }
        }
        let mut crop = wmf_dib_stretch_blt_record(&dib);
        for (offset, value) in [(10usize, 2i16), (12, 2), (14, 1), (16, 1), (18, 2), (20, 2)] {
            put16(&mut crop, offset, value as u16);
        }
        let pixels = decode_wmf_rgba(std::slice::from_ref(&crop), 96, 48);
        assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 1, 1, 2, 2, 8, 10);
    }

    for top_down in [false, true] {
        let (palette, mono) = indexed_pattern_fixture(1, 8, top_down, 0, false);
        let record = wmf_set_dib_to_dev(&mono, 8, 10);
        let pixels = decode_wmf_rgba(std::slice::from_ref(&record), 96, 48);
        assert_wmf_indexed_dib_pixels(&pixels, &palette, 1, 0, 0, 8, 8, 8, 10);
        assert_transparent_pixels(&pixels, &[(7, 10), (16, 10), (8, 9), (8, 18)]);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_and_wmf_nested_restore_dc_restore_saved_brushes() {
    let emf_pixels = decode_emf_rgba(
        &[
            emf_record(39, &[1, 0, 0xff, 0]),
            emf_record(37, &[1]),
            emf_record(37, &[0x80000008u32 as i32]),
            emf_record(33, &[]),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(33, &[]),
            emf_record(39, &[2, 0, 0xff00, 0]),
            emf_record(37, &[2]),
            emf_record(34, &[-2]),
            emf_record(43, &[0, 0, 96, 48]),
        ],
        97,
        49,
    );
    assert_eq!(emf_pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);

    let wmf_pixels = decode_wmf_rgba(
        &[
            wmf_record(0x012d, &[0x8008]),
            wmf_record(0x02fc, &[0, 0xff, 0, 0]),
            wmf_record(0x012d, &[0]),
            wmf_record(0x001e, &[]),
            wmf_record(0x02fc, &[0, 0xff00, 0, 0]),
            wmf_record(0x012d, &[1]),
            wmf_record(0x001e, &[]),
            wmf_record(0x02fc, &[0, 0, 0xff, 0]),
            wmf_record(0x012d, &[2]),
            wmf_record(0x001e, &[]),
            wmf_record(0x02fc, &[0, 0xffff, 0, 0]),
            wmf_record(0x012d, &[3]),
            wmf_record(0x0127, &[0xfffe]),
            wmf_record(0x041b, &[48, 96, 0, 0]),
            wmf_record(0x0127, &[0xffff]),
        ],
        96,
        48,
    );
    assert_eq!(wmf_pixels.get_pixel(48, 24).0, [0, 255, 0, 255]);
}

#[test]
fn emf_neutral_escapes_admit_exact_layouts_without_work() {
    let drawing = vec![
        emf_record(39, &[1, 0, 0x0000_00ff, 0]),
        emf_record(37, &[1]),
        emf_record(43, &[8, 8, 40, 40]),
        emf_record(37, &[0x8000_0000u32 as i32]),
        emf_record(40, &[1]),
    ];
    let escapes = emf_neutral_escape_records();
    let baseline = inspect(&emf(&drawing, 96, 48)).unwrap();
    assert_eq!(baseline.kind, Kind::Emf);
    for record in &escapes {
        assert_emf_ok_at(std::slice::from_ref(record), 96, 48);
    }

    let mut with_escapes = escapes.clone();
    with_escapes.extend_from_slice(&drawing);
    with_escapes.push(emf_escape_record(105, 15, b"trailing"));
    with_escapes.push(emf_named_escape_record(
        33,
        &emf_driver_name("WINSPOOL"),
        &[9],
    ));
    let admitted = inspect(&emf(&with_escapes, 96, 48)).unwrap();
    assert_eq!(admitted.kind, Kind::Emf);
    assert_eq!(admitted.primitive_work, baseline.primitive_work);

    let mut interleaved = Vec::new();
    for (index, record) in escapes.iter().enumerate() {
        if index == 0 {
            interleaved.extend_from_slice(&drawing[..2]);
        } else if index == escapes.len() / 2 {
            interleaved.extend_from_slice(&drawing[2..4]);
        }
        interleaved.push(record.clone());
    }
    interleaved.push(drawing[4].clone());
    assert_emf_work_at(&interleaved, 96, 48, baseline.primitive_work);

    let mut padded_escape = emf_escape_record(105, 15, &[0x42]);
    let padding = padded_escape.len() - 3;
    padded_escape[padding..].fill(0x7f);
    assert_emf_ok_at(std::slice::from_ref(&padded_escape), 96, 48);

    let short_driver = emf_driver_name("W");
    let mut padded_named = emf_named_escape_record(15, &short_driver, &[0x42]);
    let padding_start = 20 + short_driver.len() + 1;
    assert_eq!(padded_named.len(), (padding_start + 3) & !3);
    padded_named[padding_start..].fill(0x5a);
    assert_emf_ok_at(std::slice::from_ref(&padded_named), 96, 48);

    let unicode_driver = emf_named_escape_record(15, &emf_driver_name("Wïnspool — драйвер"), &[1]);
    assert_emf_ok_at(&[unicode_driver], 96, 48);

    let max_comment = emf_escape_record(106, 15, &vec![0x5a; 65_535]);
    assert_emf_work_at(&[max_comment], 96, 48, 1);
    let max_named =
        emf_named_escape_record(15, &emf_driver_name(&"D".repeat(255)), &vec![0x5a; 65_535]);
    assert_emf_ok_at(&[max_named], 96, 48);

    let bracket = [
        emf_escape_record(105, 15, b"inside"),
        emf_escape_record(106, 15, b"inside"),
        emf_named_escape_record(15, &emf_driver_name("WINSPOOL"), &[1, 2]),
    ];
    for record in bracket {
        assert_emf_ok_at(std::slice::from_ref(&record), 96, 48);
        assert_emf_rejected_at(&[path_record(59), record, path_record(60)], 96, 48);
    }
    assert_emf_ok_at(&[path_record(59), path_record(60)], 96, 48);
}

#[test]
fn emf_neutral_escapes_reject_unknown_functions_and_bad_layouts() {
    let driver = emf_driver_name("WINSPOOL");
    let mut invalid = vec![
        emf_record(105, &[]),
        emf_record(106, &[15]),
        emf_record(105, &[15, 0, 0]),
        emf_record(110, &[]),
        emf_record(110, &[15, 4, 0]),
        emf_record(110, &[15, 4, 0, 0]),
        emf_record(110, &[15, 4, 0, 0, 0]),
    ];
    for function in [
        0u32,
        1,
        2,
        10,
        11,
        12,
        13,
        16,
        19,
        20,
        25,
        37,
        40,
        51,
        4095,
        9999,
        u32::MAX,
    ] {
        for kind in [105u32, 106] {
            invalid.push(emf_escape_record(kind, function, &[0, 0]));
        }
        invalid.push(emf_named_escape_record(function, &driver, &[0, 0]));
    }
    for kind in [105u32, 106] {
        invalid.push(emf_escape_declared(kind, 15, 0, b"hello"));
        invalid.push(emf_escape_declared(kind, 15, 9, b"hello"));
        invalid.push(emf_escape_declared(kind, 15, 65_536, &[]));
        invalid.push(emf_escape_record(kind, 15, &vec![0; 65_536]));
        let mut truncated = emf_escape_record(kind, 15, b"hello");
        truncated.truncate(truncated.len() - 4);
        invalid.push(truncated);
    }
    for driver_bytes in [
        vec![0, 0],
        vec![0x41, 0, 0],
        vec![0x41, 0, 0x42, 0],
        vec![0x41, 0, 0x42, 0, 0],
        vec![0x57, 0, 0, 0, 0, 0],
        emf_driver_name("\u{1}WIN"),
        vec![0x00, 0xd8, 0, 0],
    ] {
        invalid.push(emf_named_escape_record(15, &driver_bytes, &[]));
    }
    invalid.push(emf_named_escape_declared(15, &driver, 22, &[1, 2, 3, 4], 4));
    invalid.push(emf_named_escape_declared(
        15,
        &driver,
        driver.len() as u32,
        &[1, 2, 3, 4],
        10,
    ));
    invalid.push(emf_named_escape_declared(15, &driver, 65_536, &[], 0));
    invalid.push(emf_named_escape_declared(15, &[0x41, 0, 0, 0], 2, &[], 0));
    invalid.push(emf_named_escape_record(15, &driver, &vec![0; 65_536]));
    assert_emf_invalid(&invalid, 96, 48);
}

#[test]
fn emf_color_correct_palette_requires_existing_palette_ranges_and_work() {
    let palette = emf_palette_create(2, 4, 0xa5);
    assert_emf_work_at(std::slice::from_ref(&palette), 96, 48, 4);
    for (first, count, reserved, expected) in [
        (0u32, 0u32, 0u32, 4usize),
        (1, 2, 0x1234_5678, 6),
        (4, 0, 0, 4),
        (0, 4, u32::MAX, 8),
    ] {
        let records = [
            palette.clone(),
            emf_color_correct_palette(2, first, count, reserved),
        ];
        let admitted = inspect(&emf(&records, 96, 48)).unwrap();
        assert_eq!(admitted.kind, Kind::Emf);
        assert_eq!(admitted.primitive_work, expected);
    }
    assert_emf_work_at(
        &[
            palette.clone(),
            emf_palette_select(2),
            emf_color_correct_palette(2, 0, 4, 0),
        ],
        96,
        48,
        8,
    );

    let mut invalid = Vec::new();
    for record in [
        emf_record(111, &[]),
        emf_record(111, &[1, 0, 0]),
        emf_record(111, &[1, 0, 0, 0, 0]),
    ] {
        invalid.push(vec![palette.clone(), record]);
    }
    for index in [0u32, 1, 3, 0x8000_0002, u32::MAX] {
        invalid.push(vec![
            palette.clone(),
            emf_color_correct_palette(index, 0, 0, 0),
        ]);
    }
    invalid.push(vec![
        emf_record(39, &[1, 0, 0x0000_00ff, 0]),
        emf_color_correct_palette(1, 0, 0, 0),
    ]);
    for (first, count) in [
        (3, 2),
        (4, 1),
        (5, 0),
        (0, 5),
        (0, 1025),
        (u32::MAX, 1),
        (1, u32::MAX),
    ] {
        invalid.push(vec![
            palette.clone(),
            emf_color_correct_palette(2, first, count, 0),
        ]);
    }
    invalid.push(vec![
        palette.clone(),
        emf_record(40, &[2]),
        emf_color_correct_palette(2, 0, 0, 0),
    ]);
    invalid.push(vec![
        palette.clone(),
        path_record(59),
        emf_color_correct_palette(2, 0, 1, 0),
        path_record(60),
    ]);

    let mono = emf_pattern_brush_record(93, 1, 2, &mono_pattern_dib(0), 36);
    let color = emf_pattern_brush_record(94, 1, 0, &dib_crop_pattern(false, 0), 36);
    invalid.push(vec![
        palette.clone(),
        emf_color_correct_palette(2, 0, 1, 0),
        mono.clone(),
    ]);
    invalid.push(vec![
        palette.clone(),
        emf_palette_select(2),
        emf_color_correct_palette(2, 0, 1, 0),
        mono.clone(),
    ]);
    invalid.push(vec![
        palette.clone(),
        emf_color_correct_palette(2, 0, 1, 0),
        emf_record(40, &[2]),
        mono,
    ]);
    assert_emf_sequences_invalid(&invalid, 96, 48);
    assert_emf_ok_at(
        &[
            palette.clone(),
            emf_color_correct_palette(2, 0, 1, 0),
            color.clone(),
        ],
        96,
        48,
    );
    assert_emf_ok_at(&[color, palette], 96, 48);

    let full = emf_palette_create(2, 1024, 0);
    let correct_full = emf_color_correct_palette(2, 0, 1024, 0);
    let mut records = vec![full.clone()];
    for _ in 0..31 {
        records.push(correct_full.clone());
    }
    assert_emf_work_at(&records, 1, 1, 32_768);
    records.push(correct_full);
    assert_emf_rejected_at(&records, 1, 1);
}

#[cfg(windows)]
#[test]
fn real_emf_neutral_escapes_leave_private_memory_pixels_unchanged() {
    let baseline = decode_rgba(&red_emf(97, 49));
    let mut records = vec![
        emf_record(39, &[1, 0, 0x0000_00ff, 0]),
        emf_record(37, &[1]),
    ];
    records.extend(emf_neutral_escape_records());
    records.extend([
        emf_record(37, &[0x8000_0008u32 as i32]),
        emf_record(43, &[8, 8, 89, 41]),
        emf_escape_record(105, 15, b"between draw records"),
        emf_named_escape_record(21, &emf_driver_name("PSCRIPT5.DLL"), &[0, 1, 2]),
        emf_record(37, &[0x8000_0000u32 as i32]),
        emf_record(40, &[1]),
        emf_escape_record(105, 15, b"trailing"),
        emf_named_escape_record(33, &emf_driver_name("WINSPOOL"), &[0; 17]),
    ]);
    let pixels = decode_emf_rgba(&records, 97, 49);
    assert_eq!(pixels.dimensions(), baseline.dimensions());
    assert_eq!(pixels.as_raw(), baseline.as_raw());
}

#[cfg(windows)]
#[test]
fn real_emf_color_correct_palette_leaves_private_memory_pixels_unchanged() {
    let baseline = decode_rgba(&red_emf(96, 48));
    for generic_selection in [false, true] {
        let select_palette = if generic_selection {
            emf_record(37, &[2])
        } else {
            emf_palette_select(2)
        };
        let select_default = if generic_selection {
            emf_record(37, &[0x8000_000fu32 as i32])
        } else {
            emf_palette_select(0x8000_000f)
        };
        let records = vec![
            emf_palette_create(2, 2, 0),
            select_palette.clone(),
            emf_color_correct_palette(2, 0, 2, 0),
            emf_palette_entries(2, 0, 2, 0),
            emf_color_correct_palette(2, 1, 1, 0x1234_5678),
            emf_color_correct_palette(2, 2, 0, 0),
            emf_palette_realize(),
            emf_record(39, &[1, 0, 0x0000_00ff, 0]),
            emf_record(37, &[1]),
            emf_record(37, &[0x8000_0008u32 as i32]),
            emf_record(43, &[8, 8, 88, 40]),
            emf_record(37, &[0x8000_0000u32 as i32]),
            emf_record(40, &[1]),
            select_default.clone(),
            emf_palette_resize(2, 3),
            select_palette,
            emf_color_correct_palette(2, 0, 3, 0),
            emf_palette_realize(),
            select_default,
            emf_record(40, &[2]),
        ];
        let pixels = decode_emf_rgba(&records, 96, 48);
        assert_eq!(pixels.dimensions(), baseline.dimensions());
        assert_eq!(
            pixels.as_raw(),
            baseline.as_raw(),
            "generic_selection={generic_selection}"
        );
    }
}
