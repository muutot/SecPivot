use super::admission::{inspect, Kind};

fn put16(bytes: &mut [u8], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn put32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn emf_record(kind: u32, values: &[i32]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&kind.to_le_bytes());
    bytes.extend_from_slice(&(8 + values.len() as u32 * 4).to_le_bytes());
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

fn emf(records: &[Vec<u8>], width: u32, height: u32) -> Vec<u8> {
    let mut bytes = vec![0; 88];
    put32(&mut bytes, 0, 1);
    put32(&mut bytes, 4, 88);
    put32(&mut bytes, 16, width);
    put32(&mut bytes, 20, height);
    put32(&mut bytes, 32, width * 2540 / 96);
    put32(&mut bytes, 36, height * 2540 / 96);
    put32(&mut bytes, 40, 0x464d_4520);
    put32(&mut bytes, 44, 0x10000);
    put32(&mut bytes, 52, records.len() as u32 + 2);
    put16(&mut bytes, 56, 8);
    for (offset, value) in [(72, 960), (76, 960), (80, 254), (84, 254)] {
        put32(&mut bytes, offset, value);
    }
    for record in records {
        bytes.extend_from_slice(record);
    }
    bytes.extend_from_slice(&emf_record(14, &[0, 0, 20]));
    let length = bytes.len() as u32;
    put32(&mut bytes, 48, length);
    bytes
}

fn red_emf(width: u32, height: u32) -> Vec<u8> {
    emf(
        &[
            emf_record(39, &[1, 0, 0x000000ff, 0]),
            emf_record(37, &[1]),
            emf_record(37, &[0x80000008u32 as i32]),
            emf_record(43, &[8, 8, width as i32 - 8, height as i32 - 8]),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(40, &[1]),
        ],
        width,
        height,
    )
}

fn wmf_record(kind: u16, words: &[u16]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(3 + words.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&kind.to_le_bytes());
    for value in words {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

fn checksum(bytes: &mut [u8]) {
    let mut value = 0;
    for offset in (0..20).step_by(2) {
        value ^= u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
    }
    put16(bytes, 20, value);
}

fn wmf(records: &[Vec<u8>], width: u16, height: u16) -> Vec<u8> {
    let mut bytes = vec![0; 40];
    put32(&mut bytes, 0, 0x9ac6_cdd7);
    put16(&mut bytes, 10, width);
    put16(&mut bytes, 12, height);
    put16(&mut bytes, 14, 96);
    checksum(&mut bytes);
    put16(&mut bytes, 22, 1);
    put16(&mut bytes, 24, 9);
    put16(&mut bytes, 26, 0x300);
    put16(&mut bytes, 32, 8);
    let max = records
        .iter()
        .map(|r| r.len() / 2)
        .max()
        .unwrap_or(3)
        .max(3) as u32;
    put32(&mut bytes, 34, max);
    for record in records {
        bytes.extend_from_slice(record);
    }
    bytes.extend_from_slice(&wmf_record(0, &[]));
    let words = (bytes.len() as u32 - 22) / 2;
    put32(&mut bytes, 28, words);
    bytes
}

fn red_wmf() -> Vec<u8> {
    wmf(
        &[
            wmf_record(0x0103, &[8]),
            wmf_record(0x020c, &[48, 96]),
            wmf_record(0x020e, &[48, 96]),
            wmf_record(0x02fc, &[0, 0xff, 0, 0]),
            wmf_record(0x012d, &[0]),
            wmf_record(0x012d, &[0x8008]),
            wmf_record(0x041b, &[40, 88, 8, 8]),
            wmf_record(0x012d, &[0x8000]),
            wmf_record(0x01f0, &[0]),
        ],
        96,
        48,
    )
}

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
    assert!(inspect(&emf(&[], 4096, 4096)).is_err());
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
        assert!(inspect(&wmf(&[wmf_record(kind, &[])], 96, 48)).is_err());
    }
}

#[test]
fn vector_record_allowlist_rejects_comments_escape_dib_text_profiles_and_invalid_transforms() {
    for kind in [70, 76, 81, 82, 83, 84, 98, 105, 106, 112, 122] {
        assert!(inspect(&emf(&[emf_record(kind, &[0, 0, 0, 0])], 96, 48)).is_err());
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
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    for record in [
        wmf_record(0x020e, &[4097, 1]),
        wmf_record(0x020c, &[0, 1]),
        wmf_record(0x02fa, &[0, 1, 1, 0, 0]),
        wmf_record(0x02fc, &[3, 0, 0, 0]),
    ] {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
}

#[test]
fn object_lifetimes_and_dc_restoration_require_existing_unselected_bounded_owners() {
    let create = emf_record(39, &[1, 0, 0xff, 0]);
    for records in [
        vec![emf_record(37, &[1])],
        vec![create.clone(), create.clone()],
        vec![emf_record(39, &[0, 0, 0, 0])],
        vec![emf_record(37, &[0x8000000du32 as i32])],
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
        assert!(inspect(&emf(&records, 96, 48)).is_err());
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
    assert!(inspect(&emf(&balanced, 96, 48)).is_ok());
    assert!(inspect(&wmf(&[wmf_record(0x012d, &[0])], 96, 48)).is_err());
    assert!(inspect(&wmf(&[wmf_record(0x0127, &[0xffff])], 96, 48)).is_err());
}

#[test]
fn aggregate_records_points_and_declared_poly_sizes_have_exact_admission_boundaries() {
    let mut values = vec![0, 0, 96, 48, 32768];
    values.resize(5 + 32768 * 2, 0);
    assert!(inspect(&emf(&[emf_record(4, &values)], 1, 1)).is_ok());
    assert!(inspect(&emf(&[emf_record(4, &values)], 96, 48)).is_err());
    values[4] = 32769;
    values.extend_from_slice(&[0, 0]);
    assert!(inspect(&emf(&[emf_record(4, &values)], 96, 48)).is_err());
    assert!(inspect(&emf(&[emf_record(4, &[0, 0, 96, 48, 2, 0, 0])], 96, 48)).is_err());
    assert!(inspect(&emf(
        &[emf_record(3, &[0, 0, 96, 48, 2, 0, 0, 1, 1])],
        96,
        48
    ))
    .is_err());
    let records = vec![emf_record(18, &[1]); 4094];
    assert!(inspect(&emf(&records, 96, 48)).is_ok());
    let records = vec![emf_record(18, &[1]); 4095];
    assert!(inspect(&emf(&records, 96, 48)).is_err());
    assert!(inspect(&vec![0; 8 * 1024 * 1024 + 1]).is_err());
}

#[cfg(windows)]
#[test]
fn real_memory_gdi_vectors_normalize_red_pixels_and_retain_import_preview_export_geometry() {
    // Inclusive EMF bounds retain the observed GDI+ canvas; WMF has its own geometry.
    for (source, expected) in [(red_emf(96, 48), (97, 49)), (red_wmf(), (96, 48))] {
        let decoded = super::decode(&source).unwrap().to_rgba8();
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

fn curve_record(kind: u32, points: &[[i32; 2]]) -> Vec<u8> {
    let mut record = emf_record(kind, &[0, 0, 96, 48, points.len() as i32]);
    for point in points {
        for value in point {
            if kind >= 85 {
                record.extend_from_slice(&(*value as i16).to_le_bytes());
            } else {
                record.extend_from_slice(&value.to_le_bytes());
            }
        }
    }
    let size = record.len() as u32;
    put32(&mut record, 4, size);
    record
}

fn red_curve_emf(kind: u32) -> Vec<u8> {
    let points = [[8, 40], [24, 4], [72, 4], [88, 40]];
    let mut records = vec![emf_record(38, &[1, 0, 3, 0, 0xff]), emf_record(37, &[1])];
    let to = matches!(kind, 5 | 88);
    if to {
        records.push(emf_record(27, &points[0]));
    }
    records.push(curve_record(kind, if to { &points[1..] } else { &points }));
    records.push(emf_record(37, &[0x80000007u32 as i32]));
    records.push(emf_record(40, &[1]));
    emf(&records, 96, 48)
}

fn red_round_rect_emf() -> Vec<u8> {
    emf(
        &[
            emf_record(39, &[1, 0, 0xff, 0]),
            emf_record(37, &[1]),
            emf_record(37, &[0x80000008u32 as i32]),
            emf_record(44, &[8, 8, 88, 40, 16, 16]),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(40, &[1]),
        ],
        96,
        48,
    )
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
        assert!(inspect(&emf(&[truncated], 96, 48)).is_err());
        let mut trailing = record.clone();
        trailing.extend_from_slice(&[0; 4]);
        let size = trailing.len() as u32;
        put32(&mut trailing, 4, size);
        assert!(inspect(&emf(&[trailing], 96, 48)).is_err());
        let wrong_kind = match kind {
            2 => 85,
            5 => 88,
            85 => 2,
            88 => 5,
            _ => unreachable!(),
        };
        let mut wrong_width = record;
        put32(&mut wrong_width, 0, wrong_kind);
        assert!(inspect(&emf(&[wrong_width], 96, 48)).is_err());
    }
    assert!(inspect(&emf(
        &[curve_record(2, &[[0, 0], [1_000_001, 0], [0, 0], [0, 0]])],
        96,
        48
    ))
    .is_err());
}

#[test]
fn curved_primitives_obey_weighted_aggregate_and_joint_canvas_limits() {
    let points = vec![[0, 0]; 1023];
    for kind in [5, 88] {
        let record = curve_record(kind, &points);
        assert_eq!(
            inspect(&emf(&[record], 1, 1)).unwrap().primitive_work,
            1023 * 32
        );
        assert!(inspect(&emf(&[curve_record(kind, &vec![[0, 0]; 1026])], 1, 1)).is_err());
        assert!(inspect(&emf(&[curve_record(kind, &[[0, 0]; 3])], 1024, 512)).is_ok());
        assert!(inspect(&emf(&[curve_record(kind, &[[0, 0]; 3])], 1024, 1024)).is_err());
    }
    assert_eq!(inspect(&red_round_rect_emf()).unwrap().primitive_work, 32);
    assert!(inspect(&emf(
        &[emf_record(44, &[0, 0, 1024, 2048, 16, 16])],
        1024,
        2048
    ))
    .is_ok());
    assert!(inspect(&emf(
        &[emf_record(44, &[0, 0, 1024, 2049, 16, 16])],
        1024,
        2049
    ))
    .is_err());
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
        assert!(inspect(&emf(
            &[emf_record(44, &[8, 8, 88, 40, corners[0], corners[1]])],
            96,
            48
        ))
        .is_err());
    }
    assert!(inspect(&emf(&[emf_record(44, &[8, 8, 88, 40])], 96, 48)).is_err());
    assert!(inspect(&emf(&[emf_record(44, &[8, 8, 88, 40, 16, 16, 0])], 96, 48)).is_err());
    for kind in [6, 45, 46, 47, 70, 89] {
        assert!(inspect(&emf(&[emf_record(kind, &[0, 0, 96, 48, 16, 16])], 96, 48)).is_err());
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

fn recorded_frame_wmf(records: &[Vec<u8>], bounds: [i16; 4]) -> Vec<u8> {
    let mut framed = vec![
        wmf_record(0x0103, &[8]),
        wmf_record(0x020b, &[bounds[1] as u16, bounds[0] as u16]),
        wmf_record(
            0x020c,
            &[
                bounds[3].wrapping_sub(bounds[1]) as u16,
                bounds[2].wrapping_sub(bounds[0]) as u16,
            ],
        ),
    ];
    framed.extend_from_slice(records);
    wmf(&framed, 96, 48)[22..].to_vec()
}

fn red_record_frame_wmf(bounds: [i16; 4]) -> Vec<u8> {
    recorded_frame_wmf(
        &[
            wmf_record(0x02fc, &[0, 0xff, 0, 0]),
            wmf_record(0x012d, &[0]),
            wmf_record(0x012d, &[0x8008]),
            wmf_record(
                0x041b,
                &[
                    bounds[3].wrapping_sub(8) as u16,
                    bounds[2].wrapping_sub(8) as u16,
                    bounds[1].wrapping_add(8) as u16,
                    bounds[0].wrapping_add(8) as u16,
                ],
            ),
            wmf_record(0x012d, &[0x8000]),
            wmf_record(0x01f0, &[0]),
        ],
        bounds,
    )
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
    assert!(inspect(&wmf(&[], 96, 48)[22..]).is_err());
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
        assert!(inspect(&recorded_frame_wmf(&[], bounds)).is_err());
    }
    assert!(inspect(&recorded_frame_wmf(&[], [0, 0, 4096, 1024])).is_ok());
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
        let decoded = super::decode(&source).unwrap().to_rgba8();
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
        assert_eq!(super::decode(&explicit).unwrap().to_rgba8(), decoded);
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

fn red_round_rect_recorded_wmf(bounds: [i16; 4]) -> Vec<u8> {
    recorded_frame_wmf(
        &[
            wmf_record(0x02fc, &[0, 0xff, 0, 0]),
            wmf_record(0x012d, &[0]),
            wmf_record(0x012d, &[0x8008]),
            wmf_record(
                0x061c,
                &[
                    24,
                    16,
                    bounds[3].wrapping_sub(8) as u16,
                    bounds[2].wrapping_sub(8) as u16,
                    bounds[1].wrapping_add(8) as u16,
                    bounds[0].wrapping_add(8) as u16,
                ],
            ),
            wmf_record(0x012d, &[0x8000]),
            wmf_record(0x01f0, &[0]),
        ],
        bounds,
    )
}

fn explicit_placeable_recorded_wmf(source: &[u8], bounds: [i16; 4]) -> Vec<u8> {
    let mut header = vec![0; 22];
    put32(&mut header, 0, 0x9ac6_cdd7);
    for (index, value) in bounds.iter().enumerate() {
        put16(&mut header, 6 + index * 2, *value as u16);
    }
    put16(&mut header, 14, 96);
    checksum(&mut header);
    header.extend_from_slice(source);
    header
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
    for kind in [0x0817, 0x081a, 0x0830, 0x0626] {
        assert!(inspect(&recorded_frame_wmf(
            &[wmf_record(kind, &[0; 8])],
            [0, 0, 96, 48]
        ))
        .is_err());
    }
}

#[cfg(windows)]
#[test]
fn wmf_round_rect_memory_pixels_and_png_paths_match_explicit_placeable_controls() {
    for bounds in [[0, 0, 96, 48], [-32, -16, 64, 32]] {
        let ordinary = red_round_rect_recorded_wmf(bounds);
        let explicit = explicit_placeable_recorded_wmf(&ordinary, bounds);
        let decoded = super::decode(&ordinary).unwrap().to_rgba8();
        assert_eq!(decoded.dimensions(), (96, 48));
        assert_eq!(decoded.get_pixel(48, 24).0, [255, 0, 0, 255]);
        assert_eq!(decoded.get_pixel(8, 8).0[3], 0);
        assert_eq!(super::decode(&explicit).unwrap().to_rgba8(), decoded);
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
