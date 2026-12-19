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

fn emf_comment_record(data: &[u8]) -> Vec<u8> {
    let padded = (12 + data.len() + 3) & !3;
    let mut bytes = Vec::with_capacity(padded);
    bytes.extend_from_slice(&70u32.to_le_bytes());
    bytes.extend_from_slice(&(padded as u32).to_le_bytes());
    bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
    bytes.extend_from_slice(data);
    bytes.resize(padded, 0);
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
fn vector_record_allowlist_rejects_semantic_comments_escape_dib_text_profiles_and_invalid_transforms(
) {
    for kind in [76, 81, 82, 83, 84, 105, 106, 112, 122] {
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
fn emr_comment_admits_bounded_private_data_and_refuses_predefined_identifiers() {
    let baseline = inspect(&emf(&[], 96, 48)).unwrap();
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
    assert!(inspect(&emf(&[nonzero_padding], 96, 48)).is_ok());

    for identifier in [0u32, 0x2b46_4d45, 0x4349_4447] {
        let mut data = identifier.to_le_bytes().to_vec();
        data.extend_from_slice(b"private-looking suffix");
        assert!(inspect(&emf(&[emf_comment_record(&data)], 96, 48)).is_err());
    }

    let maximum = emf_comment_record(&vec![0x5a; 65_535]);
    assert!(inspect(&emf(&[maximum], 96, 48)).is_ok());
    assert!(inspect(&emf(&[emf_comment_record(&vec![0x5a; 65_536])], 96, 48)).is_err());

    let mut mismatched = emf_comment_record(b"12345678");
    put32(&mut mismatched, 8, 4);
    assert!(inspect(&emf(&[mismatched], 96, 48)).is_err());
    assert!(inspect(&emf(&[emf_record(70, &[])], 96, 48)).is_err());

    let comment = emf_comment_record(b"inside path bracket");
    assert!(inspect(&emf(
        &[emf_record(59, &[]), comment, emf_record(60, &[]),],
        96,
        48
    ))
    .is_err());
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
fn emf_restore_dc_tracks_bounded_negative_stack_depths_and_discards_ownership() {
    let save = emf_record(33, &[]);
    let restore_one = emf_record(34, &[-1]);
    let restore_two = emf_record(34, &[-2]);
    assert!(inspect(&emf(
        &[save.clone(), save.clone(), restore_two.clone()],
        96,
        48
    ))
    .is_ok());
    assert!(inspect(&emf(
        &[
            save.clone(),
            save.clone(),
            save.clone(),
            restore_two.clone(),
            restore_one.clone(),
        ],
        96,
        48
    ))
    .is_ok());
    assert!(inspect(&emf(
        &[path_record(59), save.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(
        &[path_record(59), restore_one.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());

    let mut max_depth = vec![save.clone(); 64];
    max_depth.push(emf_record(34, &[-64]));
    assert!(inspect(&emf(&max_depth, 1, 1)).is_ok());
    let mut too_deep = vec![save.clone(); 63];
    too_deep.push(emf_record(34, &[-64]));
    assert!(inspect(&emf(&too_deep, 1, 1)).is_err());
    assert!(inspect(&emf(
        &[save.clone(), save.clone(), emf_record(34, &[-3])],
        96,
        48
    ))
    .is_err());
    for value in [0, 1, 2, i32::MAX, i32::MIN] {
        assert!(inspect(&emf(&[save.clone(), emf_record(34, &[value])], 96, 48)).is_err());
    }
    assert!(inspect(&emf(
        &[
            save.clone(),
            save.clone(),
            save.clone(),
            restore_two.clone()
        ],
        96,
        48
    ))
    .is_err());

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
    assert!(inspect(&emf(&ownership, 96, 48)).is_ok());
}

#[test]
fn wmf_restore_dc_tracks_bounded_negative_stack_depths_and_discards_ownership() {
    let save = wmf_record(0x001e, &[]);
    let restore_one = wmf_record(0x0127, &[0xffff]);
    let restore_two = wmf_record(0x0127, &[0xfffe]);
    assert!(inspect(&wmf(
        &[save.clone(), save.clone(), restore_two.clone()],
        96,
        48
    ))
    .is_ok());
    assert!(inspect(&wmf(
        &[
            save.clone(),
            save.clone(),
            save.clone(),
            restore_two.clone(),
            restore_one.clone(),
        ],
        96,
        48
    ))
    .is_ok());

    let mut max_depth = vec![save.clone(); 64];
    max_depth.push(wmf_record(0x0127, &[(-64i16) as u16]));
    assert!(inspect(&wmf(&max_depth, 1, 1)).is_ok());
    let mut too_deep = vec![save.clone(); 63];
    too_deep.push(wmf_record(0x0127, &[(-64i16) as u16]));
    assert!(inspect(&wmf(&too_deep, 1, 1)).is_err());
    assert!(inspect(&wmf(
        &[save.clone(), save.clone(), wmf_record(0x0127, &[0xfffd])],
        96,
        48
    ))
    .is_err());
    for value in [0i16, 1, 2, i16::MAX, i16::MIN] {
        assert!(inspect(&wmf(
            &[save.clone(), wmf_record(0x0127, &[value as u16])],
            96,
            48
        ))
        .is_err());
    }
    assert!(inspect(&wmf(
        &[
            save.clone(),
            save.clone(),
            save.clone(),
            restore_two.clone()
        ],
        96,
        48
    ))
    .is_err());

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
    assert!(inspect(&wmf(&ownership, 96, 48)).is_ok());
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

fn red_path_fill_emf() -> Vec<u8> {
    emf(
        &[
            emf_record(39, &[1, 0, 0x000000ff, 0]),
            emf_record(37, &[1]),
            emf_record(59, &[]),
            emf_record(42, &[16, 16, 80, 32]),
            emf_record(60, &[]),
            emf_record(62, &[16, 16, 80, 32]),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(40, &[1]),
        ],
        97,
        49,
    )
}

fn red_clipped_emf() -> Vec<u8> {
    emf(
        &[
            emf_record(39, &[1, 0, 0x000000ff, 0]),
            emf_record(37, &[1]),
            emf_record(59, &[]),
            emf_record(42, &[4, 0, 56, 48]),
            emf_record(60, &[]),
            emf_record(67, &[5]),
            emf_record(42, &[0, 0, 96, 48]),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(40, &[1]),
        ],
        97,
        49,
    )
}

fn path_record(kind: u32) -> Vec<u8> {
    emf_record(kind, &[])
}

fn path_rectangle_emf(trailer: Vec<Vec<u8>>) -> Vec<u8> {
    let mut records = vec![
        path_record(59),
        emf_record(42, &[8, 8, 88, 40]),
        path_record(60),
    ];
    records.extend(trailer);
    emf(&records, 96, 48)
}

fn path_polyline_emf(count: usize, fill: bool) -> Vec<u8> {
    let points = vec![[0, 0]; count];
    let mut records = vec![path_record(59), curve_record(4, &points), path_record(60)];
    if fill {
        records.push(emf_record(62, &[0, 0, 96, 48]));
    }
    emf(&records, 1, 1)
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
    assert!(inspect(&emf(
        &[
            path_record(59),
            emf_record(27, &[8, 8]),
            emf_record(54, &[80, 32]),
            path_record(61),
            path_record(60),
            emf_record(62, &[8, 8, 80, 32]),
        ],
        96,
        48
    ))
    .is_ok());
    assert!(inspect(&emf(
        &[
            emf_record(33, &[]),
            path_record(59),
            emf_record(42, &[8, 8, 88, 40]),
            path_record(60),
            emf_record(62, &[8, 8, 88, 40]),
            emf_record(34, &[-1]),
        ],
        96,
        48
    ))
    .is_ok());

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
        assert!(inspect(&emf(&records, 96, 48)).is_err());
    }

    for kind in 59..=68 {
        assert!(inspect(&emf(&[emf_record(kind, &[0])], 96, 48)).is_err());
    }
    for kind in [62, 63, 64] {
        assert!(inspect(&emf(
            &[
                path_record(59),
                emf_record(42, &[8, 8, 88, 40]),
                path_record(60),
                emf_record(kind, &[1_000_001, 0, 96, 48]),
            ],
            96,
            48
        ))
        .is_err());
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
    assert!(inspect(&emf(
        &[
            path_record(59),
            emf_record(42, &[8, 8, 88, 40]),
            path_record(60),
            emf_record(37, &[0x80000007u32 as i32]),
            path_record(66),
        ],
        96,
        48
    ))
    .is_err());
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
    assert_eq!(inspect(&emf(&twice, 1, 1)).unwrap().primitive_work, 16384);
    twice.push(path_record(66));
    assert!(inspect(&emf(&twice, 1, 1)).is_err());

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
    let filled = super::decode(&red_path_fill_emf()).unwrap().to_rgba8();
    assert_eq!(filled.dimensions(), (98, 50));
    assert_eq!(filled.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(filled.get_pixel(4, 4).0[3], 0);

    let clipped = super::decode(&red_clipped_emf()).unwrap().to_rgba8();
    assert_eq!(clipped.dimensions(), (98, 50));
    assert_eq!(clipped.get_pixel(24, 24).0, [255, 0, 0, 255]);
    assert_eq!(clipped.get_pixel(80, 24).0[3], 0);
}

fn arc_record(kind: u32, box_values: [i32; 4], start: [i32; 2], end: [i32; 2]) -> Vec<u8> {
    emf_record(
        kind,
        &[
            box_values[0],
            box_values[1],
            box_values[2],
            box_values[3],
            start[0],
            start[1],
            end[0],
            end[1],
        ],
    )
}

fn red_elliptical_arc_emf(kind: u32) -> Vec<u8> {
    let mut records = vec![
        emf_record(38, &[2, 0, 3, 0, 0x000000ff]),
        emf_record(39, &[1, 0, 0x000000ff, 0]),
        emf_record(37, &[2]),
        emf_record(37, &[1]),
        emf_record(57, &[1]),
    ];
    if matches!(kind, 55) {
        records.push(emf_record(27, &[48, 8]));
    }
    let end = if matches!(kind, 45 | 55) {
        [48, 40]
    } else {
        [48, 8]
    };
    records.push(arc_record(kind, [8, 8, 88, 40], [48, 8], end));
    records.push(emf_record(37, &[0x80000008u32 as i32]));
    records.push(emf_record(37, &[0x80000000u32 as i32]));
    records.push(emf_record(40, &[2]));
    records.push(emf_record(40, &[1]));
    emf(&records, 97, 49)
}

fn red_polyline_to_emf(kind: u32) -> Vec<u8> {
    emf(
        &[
            emf_record(39, &[1, 0, 0x000000ff, 0]),
            emf_record(37, &[1]),
            path_record(59),
            emf_record(27, &[16, 16]),
            curve_record(kind, &[[80, 16], [80, 32], [16, 32]]),
            path_record(60),
            emf_record(62, &[16, 16, 80, 32]),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(40, &[1]),
        ],
        97,
        49,
    )
}

#[test]
fn emf_elliptical_arcs_validate_exact_boxes_vectors_direction_and_work() {
    for kind in [45, 46, 47, 55] {
        let record = arc_record(kind, [8, 8, 88, 40], [48, 8], [48, 32]);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            128
        );
        assert!(inspect(&emf(
            &[
                path_record(59),
                record.clone(),
                path_record(60),
                emf_record(62, &[8, 8, 88, 40]),
            ],
            96,
            48
        ))
        .is_ok());
        let mut short = record.clone();
        short.truncate(36);
        put32(&mut short, 4, 36);
        assert!(inspect(&emf(&[short], 96, 48)).is_err());
        let mut trailing = record.clone();
        trailing.extend_from_slice(&[0; 4]);
        put32(&mut trailing, 4, 44);
        assert!(inspect(&emf(&[trailing], 96, 48)).is_err());
        for at in [8, 12, 16, 20, 24, 28, 32, 36] {
            let mut invalid = record.clone();
            put32(&mut invalid, at, 1_000_001);
            assert!(inspect(&emf(&[invalid], 96, 48)).is_err());
        }
    }
    for direction in [1, 2] {
        assert!(inspect(&emf(&[emf_record(57, &[direction])], 96, 48)).is_ok());
    }
    for direction in [0, 3, -1] {
        assert!(inspect(&emf(&[emf_record(57, &[direction])], 96, 48)).is_err());
    }
    assert!(inspect(&emf(
        &[
            emf_record(57, &[1]),
            path_record(59),
            emf_record(57, &[2]),
            arc_record(45, [0, 0, 96, 48], [96, 24], [0, 24]),
            path_record(60),
            path_record(68),
        ],
        96,
        48
    ))
    .is_err());
    let arcs = vec![arc_record(45, [0, 0, 96, 48], [96, 24], [0, 24]); 256];
    assert_eq!(inspect(&emf(&arcs, 1, 1)).unwrap().primitive_work, 32768);
    let mut too_many = arcs;
    too_many.push(arc_record(45, [0, 0, 96, 48], [96, 24], [0, 24]));
    assert!(inspect(&emf(&too_many, 1, 1)).is_err());
}

#[test]
fn emf_polyline_to_accepts_current_position_chains_in_both_point_widths() {
    for kind in [6, 89] {
        assert_eq!(
            inspect(&emf(
                &[
                    emf_record(27, &[8, 8]),
                    curve_record(kind, &[[16, 16], [80, 16], [80, 32]]),
                ],
                96,
                48
            ))
            .unwrap()
            .primitive_work,
            5
        );
        assert_eq!(
            inspect(&emf(&[curve_record(kind, &[[8, 8]])], 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
        assert!(inspect(&emf(&[curve_record(kind, &[])], 96, 48)).is_err());
        let record = curve_record(kind, &[[16, 16], [80, 16]]);
        let mut truncated = record.clone();
        let last = if kind == 89 { 4 } else { 8 };
        truncated.truncate(record.len() - last);
        let length = truncated.len() as u32;
        put32(&mut truncated, 4, length);
        assert!(inspect(&emf(&[truncated], 96, 48)).is_err());
        let mut trailing = record.clone();
        trailing.extend_from_slice(&[0; 4]);
        let length = trailing.len() as u32;
        put32(&mut trailing, 4, length);
        assert!(inspect(&emf(&[trailing], 96, 48)).is_err());
        assert!(inspect(&emf(
            &[
                path_record(59),
                curve_record(kind, &[[16, 16], [80, 16], [80, 32]]),
                path_record(60),
                emf_record(62, &[16, 16, 80, 32]),
            ],
            96,
            48
        ))
        .is_ok());
    }
    assert_eq!(
        inspect(&emf(&[curve_record(6, &vec![[0, 0]; 32768])], 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    assert!(inspect(&emf(&[curve_record(6, &vec![[0, 0]; 32769])], 1, 1)).is_err());
    assert!(inspect(&emf(&[curve_record(6, &[[1_000_001, 0]])], 96, 48)).is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_arcs_and_polyline_to_render_in_private_memory() {
    for kind in [45, 46, 47, 55] {
        let pixels = super::decode(&red_elliptical_arc_emf(kind))
            .unwrap()
            .to_rgba8();
        assert_eq!(pixels.dimensions(), (98, 50));
        assert!(pixels.pixels().any(|pixel| {
            pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
        }));
        if matches!(kind, 46 | 47) {
            assert_eq!(pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);
        }
    }
    for kind in [6, 89] {
        let pixels = super::decode(&red_polyline_to_emf(kind))
            .unwrap()
            .to_rgba8();
        assert_eq!(pixels.dimensions(), (98, 50));
        assert_eq!(pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);
        assert_eq!(pixels.get_pixel(4, 4).0[3], 0);
    }
}

fn polydraw_record(kind: u32, points: &[[i32; 2]], types: &[u8]) -> Vec<u8> {
    let mut record = emf_record(kind, &[0, 0, 96, 48, points.len() as i32]);
    for point in points {
        for value in point {
            if kind == 92 {
                record.extend_from_slice(&(*value as i16).to_le_bytes());
            } else {
                record.extend_from_slice(&value.to_le_bytes());
            }
        }
    }
    record.extend_from_slice(types);
    while !record.len().is_multiple_of(4) {
        record.push(0);
    }
    let length = record.len() as u32;
    put32(&mut record, 4, length);
    record
}

fn red_polydraw_path_emf(kind: u32) -> Vec<u8> {
    emf(
        &[
            emf_record(39, &[1, 0, 0x000000ff, 0]),
            emf_record(37, &[1]),
            path_record(59),
            polydraw_record(kind, &[[16, 16], [80, 16], [80, 32]], &[6, 2, 3]),
            path_record(60),
            emf_record(62, &[16, 16, 80, 32]),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(40, &[1]),
        ],
        97,
        49,
    )
}

fn red_polydraw_curve_emf(kind: u32) -> Vec<u8> {
    emf(
        &[
            emf_record(38, &[2, 0, 3, 0, 0x000000ff]),
            emf_record(37, &[2]),
            polydraw_record(kind, &[[8, 40], [24, 4], [72, 4], [88, 40]], &[6, 4, 4, 5]),
            emf_record(37, &[0x80000007u32 as i32]),
            emf_record(40, &[2]),
        ],
        97,
        49,
    )
}

#[test]
fn emf_polydraw_validates_aligned_layout_types_geometry_and_weighted_work() {
    for kind in [56, 92] {
        assert_eq!(
            inspect(&emf(
                &[polydraw_record(kind, &[[0, 0], [8, 0], [8, 8]], &[6, 2, 3],)],
                96,
                48
            ))
            .unwrap()
            .primitive_work,
            6
        );
        assert_eq!(
            inspect(&emf(
                &[
                    path_record(59),
                    polydraw_record(kind, &[[16, 16], [80, 16], [80, 32]], &[6, 2, 3]),
                    path_record(60),
                    emf_record(62, &[16, 16, 80, 32]),
                ],
                96,
                48
            ))
            .unwrap()
            .primitive_work,
            12
        );
        assert_eq!(
            inspect(&emf(
                &[polydraw_record(
                    kind,
                    &[[8, 40], [24, 4], [72, 4], [88, 40]],
                    &[6, 4, 4, 5],
                )],
                96,
                48
            ))
            .unwrap()
            .primitive_work,
            98
        );
        let record = polydraw_record(kind, &[[0, 0], [8, 0]], &[6, 2]);
        let mut trailing = record.clone();
        trailing.extend_from_slice(&[0; 4]);
        let length = trailing.len() as u32;
        put32(&mut trailing, 4, length);
        assert!(inspect(&emf(&[trailing], 96, 48)).is_err());
        let mut truncated = record;
        truncated.truncate(truncated.len() - 4);
        let length = truncated.len() as u32;
        put32(&mut truncated, 4, length);
        assert!(inspect(&emf(&[truncated], 96, 48)).is_err());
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
        assert!(inspect(&emf(&[polydraw_record(56, &points, &types)], 96, 48)).is_err());
    }
    for types in [vec![2], vec![3], vec![6], vec![4, 4, 4], vec![4, 4, 5]] {
        let points = vec![[0, 0]; types.len()];
        assert!(inspect(&emf(&[polydraw_record(56, &points, &types)], 96, 48)).is_ok());
    }
    assert!(inspect(&emf(
        &[polydraw_record(56, &[[1_000_001, 0]], &[6])],
        96,
        48
    ))
    .is_err());

    let lines = vec![[0, 0]; 16384];
    assert_eq!(
        inspect(&emf(&[polydraw_record(56, &lines, &vec![2; 16384])], 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    let lines = vec![[0, 0]; 16385];
    assert!(inspect(&emf(&[polydraw_record(56, &lines, &vec![2; 16385])], 1, 1)).is_err());
    let curves = vec![[0, 0]; 1023];
    assert_eq!(
        inspect(&emf(&[polydraw_record(56, &curves, &vec![4; 1023])], 1, 1))
            .unwrap()
            .primitive_work,
        32736
    );
    let curves = vec![[0, 0]; 1026];
    assert!(inspect(&emf(&[polydraw_record(56, &curves, &vec![4; 1026])], 1, 1)).is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_polydraw_paths_and_curves_render_in_private_memory() {
    for kind in [56, 92] {
        let filled = super::decode(&red_polydraw_path_emf(kind))
            .unwrap()
            .to_rgba8();
        assert_eq!(filled.dimensions(), (98, 50));
        assert_eq!(filled.get_pixel(48, 24).0, [255, 0, 0, 255]);
        assert_eq!(filled.get_pixel(4, 4).0[3], 0);

        let curved = super::decode(&red_polydraw_curve_emf(kind))
            .unwrap()
            .to_rgba8();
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

fn polypoly_record(kind: u32, groups: &[Vec<[i32; 2]>]) -> Vec<u8> {
    let count: usize = groups.iter().map(Vec::len).sum();
    let mut record = emf_record(kind, &[0, 0, 96, 48, groups.len() as i32, count as i32]);
    for group in groups {
        record.extend_from_slice(&(group.len() as i32).to_le_bytes());
    }
    for group in groups {
        for point in group {
            for value in point {
                if kind >= 90 {
                    record.extend_from_slice(&(*value as i16).to_le_bytes());
                } else {
                    record.extend_from_slice(&value.to_le_bytes());
                }
            }
        }
    }
    let length = record.len() as u32;
    put32(&mut record, 4, length);
    record
}

fn angle_arc_record(center: [i32; 2], radius: i32, start: f32, sweep: f32) -> Vec<u8> {
    emf_record(
        41,
        &[
            center[0],
            center[1],
            radius,
            start.to_bits() as i32,
            sweep.to_bits() as i32,
        ],
    )
}

fn red_polypolygon_emf(kind: u32) -> Vec<u8> {
    let groups = vec![
        vec![[16, 16], [80, 16], [80, 32], [16, 32]],
        vec![[20, 4], [40, 4], [40, 10], [20, 10]],
    ];
    emf(
        &[
            emf_record(39, &[1, 0, 0x000000ff, 0]),
            emf_record(37, &[1]),
            polypoly_record(kind, &groups),
            emf_record(37, &[0x80000000u32 as i32]),
            emf_record(40, &[1]),
        ],
        97,
        49,
    )
}

fn red_polypolyline_emf(kind: u32) -> Vec<u8> {
    let groups = vec![
        vec![[16, 12], [80, 12], [80, 36]],
        vec![[16, 36], [48, 24], [32, 36]],
    ];
    emf(
        &[
            emf_record(38, &[2, 0, 3, 0, 0x000000ff]),
            emf_record(37, &[2]),
            polypoly_record(kind, &groups),
            emf_record(37, &[0x80000007u32 as i32]),
            emf_record(40, &[2]),
        ],
        97,
        49,
    )
}

fn red_angle_arc_emf() -> Vec<u8> {
    emf(
        &[
            emf_record(38, &[2, 0, 3, 0, 0x000000ff]),
            emf_record(37, &[2]),
            emf_record(27, &[64, 24]),
            angle_arc_record([48, 24], 16, 0.0, 180.0),
            emf_record(37, &[0x80000007u32 as i32]),
            emf_record(40, &[2]),
        ],
        97,
        49,
    )
}

#[test]
fn emf_polypoly_records_require_matching_subpaths_and_exact_point_widths() {
    for kind in [7, 8, 90, 91] {
        let groups = vec![
            vec![[16, 16], [80, 16], [80, 32], [16, 32]],
            vec![[20, 4], [40, 4], [40, 10], [20, 10]],
        ];
        let record = polypoly_record(kind, &groups);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            8
        );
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
        assert!(inspect(&emf(&[truncated], 96, 48)).is_err());
        let mut trailing = record.clone();
        trailing.extend_from_slice(&[0; 4]);
        let length = trailing.len() as u32;
        put32(&mut trailing, 4, length);
        assert!(inspect(&emf(&[trailing], 96, 48)).is_err());

        let mut bad_count = record;
        put32(&mut bad_count, 28, 7);
        assert!(inspect(&emf(&[bad_count], 96, 48)).is_err());
    }
    for kind in [7, 90] {
        let too_short = polypoly_record(kind, &[vec![[0, 0]]]);
        assert!(inspect(&emf(&[too_short], 96, 48)).is_err());
    }
    for kind in [8, 91] {
        let too_short = polypoly_record(kind, &[vec![[0, 0], [8, 0]]]);
        assert!(inspect(&emf(&[too_short], 96, 48)).is_err());
    }
    for kind in [7, 8] {
        assert!(inspect(&emf(
            &[polypoly_record(
                kind,
                &[vec![[1_000_001, 0], [8, 0], [8, 8]]],
            )],
            96,
            48
        ))
        .is_err());
    }
    assert!(inspect(&emf(&[emf_record(7, &[0, 0, 96, 48, 0, 0])], 96, 48)).is_err());
    let groups = vec![vec![[0, 0]; 4]; 8192];
    assert_eq!(
        inspect(&emf(&[polypoly_record(7, &groups)], 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    let mut groups = vec![vec![[0, 0]; 2]; 16384];
    groups.push(vec![[0, 0]; 2]);
    assert!(inspect(&emf(&[polypoly_record(7, &groups)], 1, 1)).is_err());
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
        assert_eq!(
            inspect(&emf(&[record], 96, 48)).unwrap().primitive_work,
            expected
        );
    }
    assert_eq!(
        inspect(&emf(&[angle_arc_record([48, 24], 16, 0.0, 360.1)], 96, 48))
            .unwrap()
            .primitive_work,
        256
    );
    assert_eq!(
        inspect(&emf(
            &[
                path_record(59),
                angle_arc_record([48, 24], 16, 0.0, 180.0),
                path_record(60),
                emf_record(64, &[8, 8, 88, 40]),
            ],
            96,
            48
        ))
        .unwrap()
        .primitive_work,
        384
    );
    for sweep in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 3600.1, -3600.1] {
        let record = angle_arc_record([48, 24], 16, 0.0, sweep);
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    for start in [f32::NAN, f32::INFINITY, 3600.1, -3600.1] {
        let record = angle_arc_record([48, 24], 16, start, 180.0);
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    for radius in [0, 4097, -1] {
        let record = angle_arc_record([48, 24], radius, 0.0, 180.0);
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    assert!(inspect(&emf(
        &[angle_arc_record([1_000_001, 24], 16, 0.0, 180.0)],
        96,
        48
    ))
    .is_err());
    let record = angle_arc_record([48, 24], 16, 0.0, 180.0);
    let mut truncated = record.clone();
    truncated.truncate(record.len() - 4);
    let length = truncated.len() as u32;
    put32(&mut truncated, 4, length);
    assert!(inspect(&emf(&[truncated], 96, 48)).is_err());
    let arcs = vec![angle_arc_record([0, 0], 1, 0.0, 0.0); 256];
    assert_eq!(inspect(&emf(&arcs, 1, 1)).unwrap().primitive_work, 32768);
    let mut too_many = arcs;
    too_many.push(angle_arc_record([0, 0], 1, 0.0, 0.0));
    assert!(inspect(&emf(&too_many, 1, 1)).is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_polypoly_and_angle_arc_render_in_private_memory() {
    for kind in [8, 91] {
        let pixels = super::decode(&red_polypolygon_emf(kind))
            .unwrap()
            .to_rgba8();
        assert_eq!(pixels.dimensions(), (98, 50));
        assert_eq!(pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);
        assert_eq!(pixels.get_pixel(28, 8).0, [255, 0, 0, 255]);
        assert_eq!(pixels.get_pixel(4, 4).0[3], 0);
    }
    for kind in [7, 90] {
        let pixels = super::decode(&red_polypolyline_emf(kind))
            .unwrap()
            .to_rgba8();
        assert_eq!(pixels.dimensions(), (98, 50));
        assert_eq!(pixels.get_pixel(48, 12).0, [255, 0, 0, 255]);
        assert_eq!(pixels.get_pixel(32, 30).0, [255, 0, 0, 255]);
    }
    let pixels = super::decode(&red_angle_arc_emf()).unwrap().to_rgba8();
    assert_eq!(pixels.dimensions(), (98, 50));
    assert_eq!(pixels.get_pixel(64, 24).0, [255, 0, 0, 255]);
    assert_eq!(pixels.get_pixel(32, 24).0, [255, 0, 0, 255]);
}

#[test]
fn emf_set_pixel_requires_exact_layout_bounded_point_and_color() {
    assert_eq!(
        inspect(&emf(&[emf_record(15, &[48, 24, 0x000000ff])], 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
    for record in [
        emf_record(15, &[1_000_001, 0, 0]),
        emf_record(15, &[0, -1_000_001, 0]),
        emf_record(15, &[0, 0, 0x01000000]),
    ] {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    let record = emf_record(15, &[0, 0, 0]);
    for malformed in [record[..16].to_vec(), [record.as_slice(), &[0; 4]].concat()] {
        assert!(inspect(&emf(&[malformed], 96, 48)).is_err());
    }
    assert!(inspect(&emf(
        &[
            path_record(59),
            emf_record(15, &[48, 24, 0x000000ff]),
            path_record(60),
        ],
        96,
        48
    ))
    .is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_set_pixel_renders_one_exact_pixel_in_private_memory() {
    let pixels = super::decode(&emf(&[emf_record(15, &[48, 24, 0x000000ff])], 97, 49))
        .unwrap()
        .to_rgba8();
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
        assert_eq!(
            inspect(&emf(std::slice::from_ref(record), 96, 48))
                .unwrap()
                .primitive_work,
            128
        );
    }
    for record in [
        emf_record(29, &[0, 0, 1_000_001, 1]),
        emf_record(30, &[0, -1_000_001, 1, 1]),
    ] {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    // GDI+ private-memory playback ignores EMR_OFFSETCLIPRGN, so admission
    // refuses record 26 instead of drawing the file without its offset.
    for offset in [
        emf_record(26, &[0, 0]),
        emf_record(26, &[8, -8]),
        emf_record(26, &[1_000_001, 0]),
    ] {
        assert!(inspect(&emf(&[offset], 96, 48)).is_err());
    }
    for record in records {
        assert!(inspect(&emf(
            &[path_record(59), record.clone(), path_record(60)],
            96,
            48
        ))
        .is_err());
        let mut truncated = record.clone();
        truncated.truncate(record.len() - 4);
        assert!(inspect(&emf(&[truncated], 96, 48)).is_err());
        let mut trailing = record;
        trailing.extend_from_slice(&[0; 4]);
        assert!(inspect(&emf(&[trailing], 96, 48)).is_err());
    }
    let edits = vec![emf_record(30, &[0, 0, 1, 1]); 256];
    assert_eq!(inspect(&emf(&edits, 1, 1)).unwrap().primitive_work, 32768);
    let mut too_many = edits;
    too_many.push(emf_record(30, &[0, 0, 1, 1]));
    assert!(inspect(&emf(&too_many, 1, 1)).is_err());
}

#[test]
fn emf_set_metaregion_requires_exact_empty_layout_and_work() {
    let record = emf_record(28, &[]);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&record), 96, 48))
            .unwrap()
            .primitive_work,
        128
    );
    for invalid in [emf_record(28, &[0]), record[..4].to_vec()] {
        assert!(inspect(&emf(&[invalid], 96, 48)).is_err());
    }
    assert!(inspect(&emf(
        &[path_record(59), record.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());
    let edits = vec![record; 256];
    assert_eq!(inspect(&emf(&edits, 1, 1)).unwrap().primitive_work, 32768);
    let mut too_many = edits;
    too_many.push(emf_record(28, &[]));
    assert!(inspect(&emf(&too_many, 1, 1)).is_err());
}

fn red_filled_canvas(clips: &[Vec<u8>]) -> Vec<u8> {
    let mut records = vec![
        emf_record(39, &[1, 0, 0x000000ff, 0]),
        emf_record(37, &[1]),
        emf_record(37, &[0x80000008u32 as i32]),
    ];
    records.extend(clips.iter().cloned());
    records.extend([
        emf_record(43, &[0, 0, 96, 48]),
        emf_record(37, &[0x80000000u32 as i32]),
        emf_record(40, &[1]),
    ]);
    emf(&records, 97, 49)
}

#[cfg(windows)]
#[test]
fn real_emf_set_metaregion_preserves_saved_clip_in_private_memory() {
    let metaregion = red_filled_canvas(&[
        emf_record(30, &[8, 8, 48, 40]),
        emf_record(28, &[]),
        region_record(5, &[[0, 0, 96, 48]]),
    ]);
    let pixels = super::decode(&metaregion).unwrap().to_rgba8();
    assert_eq!(pixels.dimensions(), (98, 50));
    for point in [(8, 8), (32, 24), (47, 39)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [255, 0, 0, 255]);
    }
    for point in [(4, 4), (7, 8), (48, 24), (32, 40)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0[3], 0);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_exclude_and_intersect_clips_render_in_private_memory() {
    let plain = super::decode(&red_filled_canvas(&[])).unwrap().to_rgba8();
    assert_eq!(plain.dimensions(), (98, 50));
    assert_eq!(plain.get_pixel(4, 4).0, [255, 0, 0, 255]);
    assert_eq!(plain.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(plain.get_pixel(96, 24).0[3], 0);

    // GDI+ private-memory playback ignores EMR_OFFSETCLIPRGN, so the complete
    // file must be refused rather than rendered as if it were unclipped.
    let offset = red_filled_canvas(&[emf_record(26, &[8, 8])]);
    assert!(super::decode(&offset).is_err());

    let intersected = super::decode(&red_filled_canvas(&[emf_record(30, &[16, 8, 80, 40])]))
        .unwrap()
        .to_rgba8();
    assert_eq!(intersected.dimensions(), (98, 50));
    assert_eq!(intersected.get_pixel(16, 8).0, [255, 0, 0, 255]);
    assert_eq!(intersected.get_pixel(79, 39).0, [255, 0, 0, 255]);
    assert_eq!(intersected.get_pixel(15, 8).0[3], 0);
    assert_eq!(intersected.get_pixel(48, 7).0[3], 0);
    assert_eq!(intersected.get_pixel(8, 24).0[3], 0);
    assert_eq!(intersected.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(intersected.get_pixel(80, 24).0[3], 0);
    assert_eq!(intersected.get_pixel(48, 44).0[3], 0);

    let excluded = super::decode(&red_filled_canvas(&[emf_record(29, &[32, 16, 64, 32])]))
        .unwrap()
        .to_rgba8();
    assert_eq!(excluded.dimensions(), (98, 50));
    assert_eq!(excluded.get_pixel(32, 16).0[3], 0);
    assert_eq!(excluded.get_pixel(48, 24).0[3], 0);
    assert_eq!(excluded.get_pixel(63, 31).0[3], 0);
    assert_eq!(excluded.get_pixel(64, 32).0, [255, 0, 0, 255]);
    assert_eq!(excluded.get_pixel(8, 24).0, [255, 0, 0, 255]);
    assert_eq!(excluded.get_pixel(80, 24).0, [255, 0, 0, 255]);
    assert_eq!(excluded.get_pixel(48, 44).0, [255, 0, 0, 255]);
}

fn xform_record(kind: u32, values: [f32; 6], mode: Option<u32>) -> Vec<u8> {
    let mut fields = values
        .iter()
        .map(|value| value.to_bits() as i32)
        .collect::<Vec<_>>();
    if let Some(mode) = mode {
        fields.push(mode as i32);
    }
    emf_record(kind, &fields)
}

#[test]
fn emf_set_world_transform_requires_exact_bounded_invertible_matrix() {
    let valid = xform_record(35, [1.0, 0.0, 0.0, 1.0, 24.0, 8.0], None);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&valid), 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
    for matrix in [
        [0.0, 1.0, -1.0, 0.0, 48.0, 24.0],
        [-64.0, 0.0, 0.0, 64.0, 1_000_000.0, -1_000_000.0],
    ] {
        assert!(inspect(&emf(&[xform_record(35, matrix, None)], 96, 48)).is_ok());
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
        assert!(inspect(&emf(&[xform_record(35, matrix, None)], 96, 48)).is_err());
    }
    for malformed in [valid[..28].to_vec(), [valid.as_slice(), &[0; 4]].concat()] {
        assert!(inspect(&emf(&[malformed], 96, 48)).is_err());
    }
    assert!(inspect(&emf(&[path_record(59), valid, path_record(60)], 96, 48)).is_err());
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
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&identity), 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
    let set = xform_record(36, [2.0, 0.0, 0.0, 2.0, 24.0, 8.0], Some(4));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&set), 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
    for mode in [2, 3] {
        assert!(inspect(&emf(
            &[xform_record(
                36,
                [2.0, 0.0, 0.0, 2.0, 24.0, 8.0],
                Some(mode)
            )],
            96,
            48
        ))
        .is_ok());
    }
    for mode in [0, 5, u32::MAX] {
        assert!(inspect(&emf(
            &[xform_record(36, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], Some(mode))],
            96,
            48
        ))
        .is_err());
    }
    for mode in [2, 3, 4] {
        for matrix in [
            [f32::NAN, 0.0, 0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            [65.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        ] {
            assert!(inspect(&emf(&[xform_record(36, matrix, Some(mode))], 96, 48)).is_err());
        }
    }
    let translated = xform_record(35, [1.0, 0.0, 0.0, 1.0, 600_000.0, 0.0], None);
    let scaled = xform_record(36, [2.0, 0.0, 0.0, 2.0, 0.0, 0.0], Some(2));
    assert!(inspect(&emf(&[translated.clone(), scaled], 96, 48)).is_ok());
    let scaled = xform_record(36, [2.0, 0.0, 0.0, 2.0, 0.0, 0.0], Some(3));
    assert!(inspect(&emf(&[translated, scaled], 96, 48)).is_err());
    for mode in [2, 3] {
        let sequence = [
            xform_record(35, [1.0, 0.0, 0.0, 1.0e-5, 0.0, 0.0], None),
            xform_record(36, [1.0, 0.0, 0.0, 1.0e-5, 0.0, 0.0], Some(mode)),
        ];
        assert!(inspect(&emf(&sequence, 96, 48)).is_err());
        let sequence = [
            xform_record(35, [64.0, 0.0, 0.0, 1.0, 0.0, 0.0], None),
            xform_record(36, [2.0, 0.0, 0.0, 1.0, 0.0, 0.0], Some(mode)),
        ];
        assert!(inspect(&emf(&sequence, 96, 48)).is_err());
    }
    let restored_overflow = [
        xform_record(35, [64.0, 0.0, 0.0, 1.0, 0.0, 0.0], None),
        emf_record(33, &[]),
        xform_record(36, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], Some(1)),
        emf_record(34, &[-1]),
        xform_record(36, [2.0, 0.0, 0.0, 1.0, 0.0, 0.0], Some(2)),
    ];
    assert!(inspect(&emf(&restored_overflow, 96, 48)).is_err());
    for malformed in [set[..32].to_vec(), [set.as_slice(), &[0; 4]].concat()] {
        assert!(inspect(&emf(&[malformed], 96, 48)).is_err());
    }
    assert!(inspect(&emf(&[path_record(59), set, path_record(60)], 96, 48)).is_err());
}

fn red_rectangle_after_records(records_to_apply: Vec<Vec<u8>>, bounds: [i32; 4]) -> Vec<u8> {
    let mut records = vec![
        emf_record(39, &[1, 0, 0x000000ff, 0]),
        emf_record(37, &[1]),
        emf_record(37, &[0x80000008u32 as i32]),
    ];
    records.extend(records_to_apply);
    records.extend([
        emf_record(43, &bounds),
        emf_record(37, &[0x80000000u32 as i32]),
        emf_record(40, &[1]),
    ]);
    emf(&records, 97, 49)
}

fn red_rectangle_with_transform(transform: Vec<u8>, bounds: [i32; 4]) -> Vec<u8> {
    red_rectangle_after_records(vec![transform], bounds)
}

#[cfg(windows)]
#[test]
fn real_emf_set_world_transform_scales_and_rotates_in_private_memory() {
    let scaled = super::decode(&red_rectangle_with_transform(
        xform_record(35, [2.0, 0.0, 0.0, 2.0, 24.0, 8.0], None),
        [8, 8, 16, 16],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(scaled.dimensions(), (98, 50));
    assert_eq!(scaled.get_pixel(48, 32).0, [255, 0, 0, 255]);
    assert_eq!(scaled.get_pixel(12, 12).0[3], 0);
    assert_eq!(scaled.get_pixel(36, 20).0[3], 0);

    let rotated = super::decode(&red_rectangle_with_transform(
        xform_record(35, [0.0, 1.0, -1.0, 0.0, 48.0, 24.0], None),
        [16, 24, 24, 32],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(rotated.dimensions(), (98, 50));
    assert_eq!(rotated.get_pixel(20, 44).0, [255, 0, 0, 255]);
    assert_eq!(rotated.get_pixel(20, 28).0[3], 0);
    assert_eq!(rotated.get_pixel(48, 24).0[3], 0);
}

#[cfg(windows)]
#[test]
fn real_emf_modify_world_transform_set_identity_and_restore_render_in_private_memory() {
    let set = super::decode(&red_rectangle_after_records(
        vec![xform_record(36, [1.0, 0.0, 0.0, 1.0, 24.0, 8.0], Some(4))],
        [8, 8, 16, 16],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(set.dimensions(), (98, 50));
    assert_eq!(set.get_pixel(36, 20).0, [255, 0, 0, 255]);
    assert_eq!(set.get_pixel(12, 12).0[3], 0);

    let identity = super::decode(&red_rectangle_after_records(
        vec![
            xform_record(35, [2.0, 0.0, 0.0, 2.0, 24.0, 8.0], None),
            xform_record(36, [0.0; 6], Some(1)),
        ],
        [8, 8, 16, 16],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(identity.get_pixel(12, 12).0, [255, 0, 0, 255]);
    assert_eq!(identity.get_pixel(48, 32).0[3], 0);

    let restored = super::decode(&red_rectangle_after_records(
        vec![
            xform_record(35, [1.0, 0.0, 0.0, 1.0, 24.0, 8.0], None),
            emf_record(33, &[]),
            xform_record(35, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], None),
            emf_record(34, &[-1]),
        ],
        [8, 8, 16, 16],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(restored.get_pixel(36, 20).0, [255, 0, 0, 255]);
    assert_eq!(restored.get_pixel(12, 12).0[3], 0);
}

#[cfg(windows)]
#[test]
fn real_emf_modify_world_transform_multipliers_render_in_private_memory() {
    let left_mode = super::decode(&red_rectangle_after_records(
        vec![
            xform_record(35, [1.0, 0.0, 0.0, 1.0, 24.0, 8.0], None),
            xform_record(36, [2.0, 0.0, 0.0, 2.0, 0.0, 0.0], Some(2)),
        ],
        [8, 8, 16, 16],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(left_mode.dimensions(), (98, 50));
    assert_eq!(left_mode.get_pixel(48, 32).0, [255, 0, 0, 255]);
    assert_eq!(left_mode.get_pixel(70, 40).0[3], 0);

    let right_mode = super::decode(&red_rectangle_after_records(
        vec![
            xform_record(35, [1.0, 0.0, 0.0, 1.0, 24.0, 8.0], None),
            xform_record(36, [2.0, 0.0, 0.0, 2.0, 0.0, 0.0], Some(3)),
        ],
        [8, 8, 16, 16],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(right_mode.dimensions(), (98, 50));
    assert_eq!(right_mode.get_pixel(70, 40).0, [255, 0, 0, 255]);
    assert_eq!(right_mode.get_pixel(48, 32).0[3], 0);
}

#[test]
fn emf_set_brush_origin_requires_exact_layout_and_bounded_point() {
    let valid = emf_record(13, &[4, -4]);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&valid), 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
    for record in [
        emf_record(13, &[1_000_001, 0]),
        emf_record(13, &[0, -1_000_001]),
        [valid.as_slice(), &[0; 4]].concat(),
        valid[..12].to_vec(),
    ] {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    assert!(inspect(&emf(&[path_record(59), valid, path_record(60)], 96, 48)).is_err());
}

fn hatched_rectangle_emf(origin: Option<[i32; 2]>) -> Vec<u8> {
    let mut records = vec![
        emf_record(39, &[1, 2, 0x000000ff, 0]),
        emf_record(37, &[1]),
        emf_record(37, &[0x80000008u32 as i32]),
    ];
    if let Some(origin) = origin {
        records.push(emf_record(13, &origin));
    }
    records.extend([
        emf_record(43, &[8, 8, 88, 40]),
        emf_record(37, &[0x80000000u32 as i32]),
        emf_record(40, &[1]),
    ]);
    emf(&records, 97, 49)
}

#[cfg(windows)]
#[test]
fn real_emf_set_brush_origin_shifts_hatch_pattern_in_private_memory() {
    let default = super::decode(&hatched_rectangle_emf(None))
        .unwrap()
        .to_rgba8();
    let shifted = super::decode(&hatched_rectangle_emf(Some([4, 4])))
        .unwrap()
        .to_rgba8();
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
        assert_eq!(
            inspect(&emf(&[emf_record(22, &[value])], 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
    }
    for value in [4, 0x10, 0x20, 0x200, 0x104, 0xffff_ffffu32 as i32] {
        assert!(inspect(&emf(&[emf_record(22, &[value])], 96, 48)).is_err());
    }
    let color_record = emf_record(24, &[0x0000ff00]);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&color_record), 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
    for record in [
        emf_record(24, &[0x01000000]),
        [color_record.as_slice(), &[0; 4]].concat(),
        color_record[..8].to_vec(),
    ] {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    for record in [emf_record(22, &[0]), color_record] {
        assert!(inspect(&emf(
            &[path_record(59), record.clone(), path_record(60)],
            96,
            48
        ))
        .is_err());
    }
}

#[cfg(windows)]
#[test]
fn real_emf_text_state_preserves_vector_output_in_private_memory() {
    let baseline = super::decode(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]))
        .unwrap()
        .to_rgba8();
    let with_text_state = super::decode(&red_rectangle_after_records(
        vec![emf_record(22, &[0x0000011f]), emf_record(24, &[0x0000ff00])],
        [8, 8, 88, 40],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(baseline.dimensions(), (98, 50));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(baseline.as_raw(), with_text_state.as_raw());
}

fn miter_limit_record(limit: u32) -> Vec<u8> {
    emf_record(58, &[limit as i32])
}

#[test]
fn emf_mapper_stretch_and_miter_state_require_exact_layouts_and_valid_values() {
    for flags in [0, 1] {
        let record = emf_record(16, &[flags]);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
        assert!(inspect(&emf(&[path_record(59), record, path_record(60)], 96, 48)).is_err());
    }
    let mapper = emf_record(16, &[0]);
    for record in [
        emf_record(16, &[2]),
        emf_record(16, &[-1]),
        [mapper.as_slice(), &[0; 4]].concat(),
        mapper[..8].to_vec(),
    ] {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    for mode in [1, 2, 3, 4] {
        let record = emf_record(21, &[mode]);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
        assert!(inspect(&emf(&[path_record(59), record, path_record(60)], 96, 48)).is_err());
    }
    let stretch = emf_record(21, &[1]);
    for record in [
        emf_record(21, &[0]),
        emf_record(21, &[5]),
        emf_record(21, &[-1]),
        [stretch.as_slice(), &[0; 4]].concat(),
        stretch[..8].to_vec(),
    ] {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    for limit in [0u32, 1, 2, 3, 4, 10, 65_535] {
        let record = miter_limit_record(limit);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
        assert!(inspect(&emf(&[path_record(59), record, path_record(60)], 96, 48)).is_err());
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
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
}

#[cfg(windows)]
#[test]
fn real_emf_mapper_stretch_and_miter_state_preserve_vector_output_in_private_memory() {
    let baseline = super::decode(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]))
        .unwrap()
        .to_rgba8();
    let with_state = super::decode(&red_rectangle_after_records(
        vec![
            emf_record(16, &[1]),
            emf_record(21, &[4]),
            miter_limit_record(1),
        ],
        [8, 8, 88, 40],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(baseline.dimensions(), (98, 50));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(baseline.as_raw(), with_state.as_raw());
}

fn emf_geometric_miter_curve(limits: &[u32]) -> Vec<u8> {
    let mut records: Vec<Vec<u8>> = limits
        .iter()
        .map(|&limit| miter_limit_record(limit))
        .collect();
    records.extend([
        emf_ext_create_pen_record(1, 0x0001_2000, 12, 0, 0x0000_00ff, 0, &[]),
        emf_record(37, &[1]),
        curve_record(4, &[[20, 4], [76, 46], [32, 46], [64, 46]]),
        emf_record(37, &[0x8000_0007u32 as i32]),
        emf_record(40, &[1]),
    ]);
    emf(&records, 96, 48)
}

#[cfg(windows)]
#[test]
fn real_emf_miter_limits_change_geometric_polyline_joins_in_private_memory() {
    let default = super::decode(&emf_geometric_miter_curve(&[]))
        .unwrap()
        .to_rgba8();
    let zero = super::decode(&emf_geometric_miter_curve(&[0]))
        .unwrap()
        .to_rgba8();
    let bevel = super::decode(&emf_geometric_miter_curve(&[1]))
        .unwrap()
        .to_rgba8();
    let miter = super::decode(&emf_geometric_miter_curve(&[10]))
        .unwrap()
        .to_rgba8();
    let bevel_then_zero = super::decode(&emf_geometric_miter_curve(&[1, 0]))
        .unwrap()
        .to_rgba8();
    let bevel_then_miter = super::decode(&emf_geometric_miter_curve(&[1, 10]))
        .unwrap()
        .to_rgba8();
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
            assert_eq!(
                inspect(&emf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .primitive_work,
                1
            );
            assert!(inspect(&emf(&[path_record(59), record, path_record(60)], 96, 48)).is_err());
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
            assert!(inspect(&emf(&[record], 96, 48)).is_err());
        }
    }
}

fn scaled_mapping_rectangle_emf(scale: Option<(u32, [i32; 4])>) -> Vec<u8> {
    let mut records = vec![
        emf_record(39, &[1, 0, 0x000000ff, 0]),
        emf_record(37, &[1]),
        emf_record(37, &[0x80000008u32 as i32]),
        emf_record(17, &[8]),
        emf_record(9, &[96, 96]),
        emf_record(11, &[96, 96]),
    ];
    if let Some((kind, operands)) = scale {
        records.push(emf_record(kind, &operands));
    }
    records.extend([
        emf_record(43, &[12, 12, 60, 44]),
        emf_record(37, &[0x80000000u32 as i32]),
        emf_record(40, &[1]),
    ]);
    emf(&records, 97, 49)
}

#[cfg(windows)]
#[test]
fn real_emf_scale_window_and_viewport_extents_change_private_memory_output() {
    let baseline = super::decode(&scaled_mapping_rectangle_emf(None))
        .unwrap()
        .to_rgba8();
    assert_eq!(baseline.dimensions(), (98, 50));
    assert!(baseline.pixels().any(|pixel| {
        pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
    }));
    for (kind, operands) in [(31, [2, 1, 1, 1]), (32, [2, 1, 1, 1])] {
        let scaled = super::decode(&scaled_mapping_rectangle_emf(Some((kind, operands))))
            .unwrap()
            .to_rgba8();
        assert_eq!(scaled.dimensions(), (98, 50));
        assert!(scaled.pixels().any(|pixel| {
            pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
        }));
        assert_ne!(baseline.as_raw(), scaled.as_raw());
    }
}

fn region_data(rectangles: &[[i32; 4]]) -> Vec<u8> {
    let mut data = Vec::new();
    if !rectangles.is_empty() {
        let mut bounds = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
        for rect in rectangles {
            bounds[0] = bounds[0].min(rect[0]);
            bounds[1] = bounds[1].min(rect[1]);
            bounds[2] = bounds[2].max(rect[2]);
            bounds[3] = bounds[3].max(rect[3]);
        }
        let count = rectangles.len() as u32;
        for value in [32u32, 1, count, count * 16] {
            data.extend_from_slice(&value.to_le_bytes());
        }
        for value in bounds {
            data.extend_from_slice(&value.to_le_bytes());
        }
        for rect in rectangles {
            for value in rect {
                data.extend_from_slice(&value.to_le_bytes());
            }
        }
    }
    data
}

fn region_record(mode: u32, rectangles: &[[i32; 4]]) -> Vec<u8> {
    let data = region_data(rectangles);
    let mut record = Vec::new();
    record.extend_from_slice(&75u32.to_le_bytes());
    record.extend_from_slice(&((16 + data.len()) as u32).to_le_bytes());
    record.extend_from_slice(&(data.len() as u32).to_le_bytes());
    record.extend_from_slice(&mode.to_le_bytes());
    record.extend_from_slice(&data);
    record
}

#[test]
fn emf_ext_select_clip_region_requires_bounded_rectangular_data() {
    let valid = region_record(5, &[[24, 12, 72, 36]]);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&valid), 96, 48))
            .unwrap()
            .primitive_work,
        132
    );
    assert_eq!(
        inspect(&emf(
            &[region_record(1, &[[0, 0, 8, 8], [16, 16, 24, 24]])],
            96,
            48
        ))
        .unwrap()
        .primitive_work,
        136
    );
    let empty_copy = region_record(5, &[]);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&empty_copy), 96, 48))
            .unwrap()
            .primitive_work,
        128
    );
    assert!(inspect(&emf(
        &[path_record(59), valid.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(
        &[path_record(59), empty_copy.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());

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
    let mut empty_size_mismatch = empty_copy.clone();
    put32(&mut empty_size_mismatch, 8, 4);
    invalid.push(empty_size_mismatch);
    let mut wrong_header = valid.clone();
    put32(&mut wrong_header, 16, 28);
    invalid.push(wrong_header);
    let mut wrong_type = valid.clone();
    put32(&mut wrong_type, 20, 2);
    invalid.push(wrong_type);
    let mut zero_count = valid.clone();
    put32(&mut zero_count, 24, 0);
    invalid.push(zero_count);
    let mut wrong_size = valid.clone();
    put32(&mut wrong_size, 28, 12);
    invalid.push(wrong_size);
    let mut outside_bounds = valid.clone();
    put32(&mut outside_bounds, 48, 8);
    invalid.push(outside_bounds);
    let mut degenerate = valid.clone();
    put32(&mut degenerate, 56, 24);
    invalid.push(degenerate);
    let mut wrong_data_size = valid.clone();
    put32(&mut wrong_data_size, 8, 44);
    invalid.push(wrong_data_size);
    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }

    let dense = vec![[0, 0, 1, 1]; 1024];
    assert_eq!(
        inspect(&emf(&[region_record(5, &dense)], 1, 1))
            .unwrap()
            .primitive_work,
        4224
    );
    let too_dense = vec![[0, 0, 1, 1]; 1025];
    assert!(inspect(&emf(&[region_record(5, &too_dense)], 1, 1)).is_err());
    let edits = vec![region_record(5, &[[0, 0, 1, 1]]); 248];
    assert_eq!(inspect(&emf(&edits, 1, 1)).unwrap().primitive_work, 32736);
    let mut too_many = edits;
    too_many.push(region_record(5, &[[0, 0, 1, 1]]));
    assert!(inspect(&emf(&too_many, 1, 1)).is_err());

    let empty_resets = vec![region_record(5, &[]); 256];
    assert_eq!(
        inspect(&emf(&empty_resets, 1, 1)).unwrap().primitive_work,
        32768
    );
    let mut too_many_empty_resets = empty_resets;
    too_many_empty_resets.push(region_record(5, &[]));
    assert!(inspect(&emf(&too_many_empty_resets, 1, 1)).is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_ext_select_clip_region_renders_modes_in_private_memory() {
    let copy = region_record(5, &[[24, 12, 72, 36]]);
    let copied = super::decode(&red_filled_canvas(&[copy]))
        .unwrap()
        .to_rgba8();
    assert_eq!(copied.dimensions(), (98, 50));
    assert_eq!(copied.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(copied.get_pixel(30, 20).0, [255, 0, 0, 255]);
    assert_eq!(copied.get_pixel(65, 30).0, [255, 0, 0, 255]);
    for (x, y) in [(4, 4), (48, 4), (90, 24), (48, 44)] {
        assert_eq!(copied.get_pixel(x, y).0[3], 0);
    }

    let intersect = region_record(1, &[[24, 12, 72, 36]]);
    let intersected = super::decode(&red_filled_canvas(&[intersect]))
        .unwrap()
        .to_rgba8();
    assert_eq!(intersected.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(intersected.get_pixel(4, 4).0[3], 0);
    assert_eq!(intersected.get_pixel(90, 24).0[3], 0);

    let exclude = region_record(4, &[[24, 12, 72, 36]]);
    let excluded = super::decode(&red_filled_canvas(&[exclude]))
        .unwrap()
        .to_rgba8();
    assert_eq!(excluded.get_pixel(48, 24).0[3], 0);
    assert_eq!(excluded.get_pixel(4, 4).0, [255, 0, 0, 255]);
    assert_eq!(excluded.get_pixel(90, 24).0, [255, 0, 0, 255]);

    let mut excluded_then_union = vec![emf_record(29, &[24, 12, 72, 36])];
    excluded_then_union.push(region_record(2, &[[24, 12, 72, 36]]));
    let union = super::decode(&red_filled_canvas(&excluded_then_union))
        .unwrap()
        .to_rgba8();
    assert_eq!(union.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(union.get_pixel(4, 4).0, [255, 0, 0, 255]);

    let mut excluded_then_xor = vec![emf_record(29, &[24, 12, 72, 36])];
    excluded_then_xor.push(region_record(3, &[[24, 12, 72, 36]]));
    let xor = super::decode(&red_filled_canvas(&excluded_then_xor))
        .unwrap()
        .to_rgba8();
    assert_eq!(xor.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(xor.get_pixel(4, 4).0, [255, 0, 0, 255]);

    let mut excluded_then_reset = vec![emf_record(29, &[24, 12, 72, 36])];
    excluded_then_reset.push(region_record(5, &[[0, 0, 96, 48]]));
    let reset = super::decode(&red_filled_canvas(&excluded_then_reset))
        .unwrap()
        .to_rgba8();
    assert_eq!(reset.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(reset.get_pixel(4, 4).0, [255, 0, 0, 255]);

    let excluded_then_empty_reset = vec![emf_record(29, &[24, 12, 72, 36]), region_record(5, &[])];
    let empty_reset = super::decode(&red_filled_canvas(&excluded_then_empty_reset))
        .unwrap()
        .to_rgba8();
    assert_eq!(empty_reset.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(empty_reset.get_pixel(4, 4).0, [255, 0, 0, 255]);
}

fn wmf_region_record(bounds: [i16; 4], bands: &[(i16, i16, Vec<i16>)]) -> Vec<u8> {
    let scan_bytes = bands
        .iter()
        .map(|(_, _, scanlines)| 8 + scanlines.len() * 2)
        .sum::<usize>();
    let mut region = Vec::new();
    region.extend_from_slice(&0u16.to_le_bytes());
    region.extend_from_slice(&6u16.to_le_bytes());
    region.extend_from_slice(&0u32.to_le_bytes());
    region.extend_from_slice(&((24 + scan_bytes) as u16).to_le_bytes());
    region.extend_from_slice(&(bands.len() as u16).to_le_bytes());
    region.extend_from_slice(
        &(bands
            .iter()
            .map(|(_, _, scanlines)| scanlines.len())
            .max()
            .unwrap_or(0) as u16)
            .to_le_bytes(),
    );
    for value in bounds {
        region.extend_from_slice(&value.to_le_bytes());
    }
    for (top, bottom, scanlines) in bands {
        region.extend_from_slice(&(scanlines.len() as u16).to_le_bytes());
        region.extend_from_slice(&top.to_le_bytes());
        region.extend_from_slice(&bottom.to_le_bytes());
        for value in scanlines {
            region.extend_from_slice(&value.to_le_bytes());
        }
        region.extend_from_slice(&(scanlines.len() as u16).to_le_bytes());
    }
    let mut record = wmf_record(0x06ff, &[]);
    record.extend_from_slice(&region);
    let words = record.len() as u32 / 2;
    put32(&mut record, 0, words);
    record
}

fn wmf_polypolygon_record(groups: &[Vec<[i16; 2]>]) -> Vec<u8> {
    let mut words = Vec::new();
    words.push(groups.len() as u16);
    words.extend(groups.iter().map(|group| group.len() as u16));
    for group in groups {
        for point in group {
            words.push(point[0] as u16);
            words.push(point[1] as u16);
        }
    }
    wmf_record(0x0538, &words)
}

fn wmf_scale_extent_record(kind: u16, operands: [i16; 4]) -> Vec<u8> {
    let words = operands.map(|value| value as u16);
    wmf_record(kind, &words)
}

fn wmf_offset_origin_record(kind: u16, offsets: [i16; 2]) -> Vec<u8> {
    let words = offsets.map(|value| value as u16);
    wmf_record(kind, &words)
}

#[test]
fn wmf_polypolygon_records_require_exact_group_and_point_layouts() {
    let groups = vec![
        vec![[8, 8], [40, 8], [40, 40], [8, 40]],
        vec![[56, 8], [88, 8], [88, 40], [56, 40]],
    ];
    let record = wmf_polypolygon_record(&groups);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&record), 96, 48))
            .unwrap()
            .primitive_work,
        8
    );
    assert_eq!(
        inspect(&wmf(
            &[wmf_polypolygon_record(&[vec![[8, 8], [72, 8], [40, 40]]])],
            96,
            48
        ))
        .unwrap()
        .primitive_work,
        3
    );
    // Win32 PolyPolygon requires at least two vertices per polygon.
    assert_eq!(
        inspect(&wmf(
            &[wmf_polypolygon_record(&[vec![[8, 8], [88, 40]]])],
            96,
            48
        ))
        .unwrap()
        .primitive_work,
        2
    );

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
        assert!(inspect(&wmf(&[malformed], 96, 48)).is_err());
    }
    let mut mismatched = vec![2u16, 4, 3];
    mismatched.extend_from_slice(&[0; 16]);
    assert!(inspect(&wmf(&[wmf_record(0x0538, &mismatched)], 96, 48)).is_err());

    let mut maximum = vec![16384u16];
    maximum.resize(1 + 16384, 2);
    maximum.resize(1 + 16384 + 32768 * 2, 0);
    let maximum = wmf_record(0x0538, &maximum);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    let mut too_many_groups = vec![16385u16];
    too_many_groups.resize(1 + 16385, 2);
    too_many_groups.resize(1 + 16385 + 32770 * 2, 0);
    assert!(inspect(&wmf(&[wmf_record(0x0538, &too_many_groups)], 1, 1)).is_err());
    let prior = wmf_record(0x0324, &[3, 0, 0, 0, 0, 0, 0]);
    assert!(inspect(&wmf(&[prior, maximum], 1, 1)).is_err());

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
        assert_eq!(
            inspect(&wmf(&[character], 96, 48)).unwrap().primitive_work,
            1
        );
        let justification = wmf_record(0x020a, &[value, value]);
        assert_eq!(
            inspect(&wmf(&[justification], 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
    }
    for record in [
        wmf_record(0x0108, &[]),
        wmf_record(0x0108, &[0, 0]),
        wmf_record(0x020a, &[0]),
        wmf_record(0x020a, &[0, 0, 0]),
    ] {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
}

#[test]
fn placeable_wmf_scale_extents_require_nonzero_operands_and_exact_layouts() {
    for kind in [0x0410u16, 0x0412u16] {
        for operands in [[1, 2, 1, 2], [-1, 2, -2, 1], [-32768, 32767, -1, 1]] {
            let record = wmf_scale_extent_record(kind, operands);
            assert_eq!(
                inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .primitive_work,
                1
            );
        }
        for operands in [[0, 1, 1, 1], [1, 0, 1, 1], [1, 1, 0, 1], [1, 1, 1, 0]] {
            assert!(inspect(&wmf(&[wmf_scale_extent_record(kind, operands)], 96, 48)).is_err());
        }
        for words in [&[1u16, 2, 1][..], &[1, 2, 1, 2, 0][..]] {
            assert!(inspect(&wmf(&[wmf_record(kind, words)], 96, 48)).is_err());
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
            assert_eq!(
                inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .primitive_work,
                1
            );
        }
        for words in [&[][..], &[0u16][..], &[0, 0, 0][..]] {
            assert!(inspect(&wmf(&[wmf_record(kind, words)], 96, 48)).is_err());
        }
        let record = wmf_offset_origin_record(kind, [8, 12]);
        assert!(inspect(&recorded_frame_wmf(&[record], [0, 0, 96, 48])).is_err());
    }
}

#[test]
fn wmf_state_pixel_clip_and_arc_records_require_exact_layouts_and_values() {
    for mode in [1, 2, 3, 4] {
        assert_eq!(
            inspect(&wmf(&[wmf_record(0x0107, &[mode])], 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
    }
    for mode in [0, 5, 0xffff] {
        assert!(inspect(&wmf(&[wmf_record(0x0107, &[mode])], 96, 48)).is_err());
    }
    assert!(inspect(&wmf(&[wmf_record(0x0107, &[1, 0])], 96, 48)).is_err());

    for align in [0, 1, 2, 6, 8, 0x18, 0x11f] {
        assert_eq!(
            inspect(&wmf(&[wmf_record(0x012e, &[align])], 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
    }
    for align in [4, 0x10, 0x20, 0x200, 0xffff] {
        assert!(inspect(&wmf(&[wmf_record(0x012e, &[align])], 96, 48)).is_err());
    }
    assert!(inspect(&wmf(&[wmf_record(0x012e, &[])], 96, 48)).is_err());
    assert!(inspect(&wmf(&[wmf_record(0x012e, &[0, 0])], 96, 48)).is_err());

    assert_eq!(
        inspect(&wmf(&[wmf_record(0x0209, &[0x00ff, 0])], 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
    for record in [
        wmf_record(0x0209, &[0x00ff, 0x0100]),
        wmf_record(0x0209, &[0x00ff]),
        wmf_record(0x0209, &[0x00ff, 0, 0]),
    ] {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }

    for value in [0, 1] {
        assert_eq!(
            inspect(&wmf(&[wmf_record(0x0231, &[value, 0])], 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
    }
    for record in [
        wmf_record(0x0231, &[2, 0]),
        wmf_record(0x0231, &[0, 1]),
        wmf_record(0x0231, &[1]),
        wmf_record(0x0231, &[1, 0, 0]),
    ] {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }

    for kind in [0x0415, 0x0416] {
        assert_eq!(
            inspect(&wmf(&[wmf_record(kind, &[40, 80, 8, 16])], 96, 48))
                .unwrap()
                .primitive_work,
            128
        );
        for words in [&[40u16, 80, 8][..], &[40, 80, 8, 16, 0][..]] {
            assert!(inspect(&wmf(&[wmf_record(kind, words)], 96, 48)).is_err());
        }
    }
    assert_eq!(
        inspect(&wmf(&[wmf_record(0x041f, &[0x00ff, 0, 24, 48])], 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
    for words in [
        &[0x00ffu16, 0, 24][..],
        &[0x00ff, 0x0100, 24, 48][..],
        &[0x00ff, 0, 24, 48, 0][..],
    ] {
        assert!(inspect(&wmf(&[wmf_record(0x041f, words)], 96, 48)).is_err());
    }
    for kind in [0x0817, 0x081a, 0x0830] {
        let words = [40, 48, 8, 48, 40, 88, 8, 8];
        assert_eq!(
            inspect(&wmf(&[wmf_record(kind, &words)], 96, 48))
                .unwrap()
                .primitive_work,
            128
        );
        assert!(inspect(&wmf(&[wmf_record(kind, &words[..7])], 96, 48)).is_err());
        let mut longer = words.to_vec();
        longer.push(0);
        assert!(inspect(&wmf(&[wmf_record(kind, &longer)], 96, 48)).is_err());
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
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&record), 96, 48))
            .unwrap()
            .primitive_work,
        128
    );
    assert!(inspect(&recorded_frame_wmf(
        std::slice::from_ref(&record),
        [0, 0, 96, 48]
    ))
    .is_ok());
    for offsets in [&[8u16][..], &[8u16, 16, 0][..]] {
        assert!(inspect(&wmf(&[wmf_record(0x0220, offsets)], 96, 48)).is_err());
    }
    for offsets in [[0x8000u16, 0x7fff], [0x7fff, 0x8000]] {
        assert_eq!(
            inspect(&wmf(&[wmf_record(0x0220, &offsets)], 96, 48))
                .unwrap()
                .primitive_work,
            128
        );
    }
    let edits = vec![record; 256];
    assert_eq!(inspect(&wmf(&edits, 1, 1)).unwrap().primitive_work, 32768);
    let mut too_many = edits;
    too_many.push(wmf_record(0x0220, &[0, 0]));
    assert!(inspect(&wmf(&too_many, 1, 1)).is_err());
}

#[test]
fn wmf_scanline_regions_require_bounded_scans_object_lifetimes_and_work() {
    let block = wmf_region_record([8, 8, 40, 32], &[(8, 32, vec![8, 40])]);
    let red_brush = wmf_record(0x02fc, &[0, 0xff, 0, 0]);
    let select_brush = wmf_record(0x012d, &[0]);
    let mut base = vec![red_brush.clone(), select_brush.clone(), block.clone()];
    assert_eq!(inspect(&wmf(&base, 96, 48)).unwrap().primitive_work, 132);

    let two_bands = wmf_region_record(
        [0, 0, 96, 48],
        &[(0, 24, vec![8, 40]), (24, 48, vec![56, 88])],
    );
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&two_bands), 96, 48))
            .unwrap()
            .primitive_work,
        136
    );
    let extreme = wmf_region_record(
        [i16::MIN, i16::MIN, i16::MAX, i16::MAX],
        &[(i16::MIN, i16::MAX, vec![i16::MIN, i16::MAX])],
    );
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&extreme), 96, 48))
            .unwrap()
            .primitive_work,
        132
    );

    let operations = [
        wmf_record(0x0228, &[1, 0]),
        wmf_record(0x0429, &[1, 0, 4, 4]),
        wmf_record(0x012a, &[1]),
        wmf_record(0x012b, &[1]),
        wmf_record(0x012c, &[1]),
    ];
    for operation in operations {
        let mut records = base.clone();
        records.push(operation);
        assert_eq!(inspect(&wmf(&records, 96, 48)).unwrap().primitive_work, 260);
    }
    let clear_clip = wmf(&[wmf_record(0x012c, &[0])], 96, 48);
    assert_eq!(inspect(&clear_clip).unwrap().primitive_work, 128);
    base.push(wmf_record(0x012d, &[1]));
    assert_eq!(inspect(&wmf(&base, 96, 48)).unwrap().primitive_work, 132);

    let mut copied_clip = vec![
        red_brush.clone(),
        select_brush.clone(),
        block.clone(),
        wmf_record(0x012c, &[1]),
        wmf_record(0x01f0, &[1]),
    ];
    assert_eq!(
        inspect(&wmf(&copied_clip, 96, 48)).unwrap().primitive_work,
        260
    );
    copied_clip.push(wmf_record(0x012a, &[1]));
    assert!(inspect(&wmf(&copied_clip, 96, 48)).is_err());

    let mut invalid = Vec::new();
    for (offset, value) in [
        (8, 5u16),
        (14, 34),
        (16, 0),
        (18, 4),
        (24, 8),
        (30, 7),
        (32, 8),
        (34, 40),
        (38, 0),
    ] {
        let mut record = block.clone();
        put16(&mut record, offset, value);
        invalid.push(record);
    }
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
    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }

    let mut invalid_sequences = vec![
        vec![
            red_brush.clone(),
            select_brush.clone(),
            block.clone(),
            wmf_record(0x0228, &[2, 0]),
        ],
        vec![
            red_brush.clone(),
            select_brush.clone(),
            block.clone(),
            wmf_record(0x0228, &[1, 2]),
        ],
        vec![
            red_brush.clone(),
            select_brush.clone(),
            block.clone(),
            wmf_record(0x0228, &[1, 1]),
        ],
        vec![
            red_brush.clone(),
            select_brush.clone(),
            block.clone(),
            wmf_record(0x0228, &[0, 0]),
        ],
        vec![
            red_brush.clone(),
            select_brush.clone(),
            block.clone(),
            wmf_record(0x01f0, &[1]),
            wmf_record(0x012a, &[1]),
        ],
        vec![
            red_brush.clone(),
            select_brush.clone(),
            block.clone(),
            wmf_record(0x012c, &[2]),
        ],
    ];
    for dimensions in [
        [1, 0, 0, 4],
        [1, 0, 4, 0],
        [1, 0, 0xffff, 4],
        [1, 0, 4, 4097],
    ] {
        invalid_sequences.push(vec![
            red_brush.clone(),
            select_brush.clone(),
            block.clone(),
            wmf_record(0x0429, &dimensions),
        ]);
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
        let mut records = base.clone();
        records.push(record);
        invalid_sequences.push(records);
    }
    for records in invalid_sequences {
        assert!(inspect(&wmf(&records, 96, 48)).is_err());
    }

    let mut framed = vec![
        red_brush.clone(),
        select_brush.clone(),
        block.clone(),
        wmf_record(0x0228, &[1, 0]),
    ];
    assert!(inspect(&recorded_frame_wmf(&framed, [0, 0, 96, 48])).is_ok());
    framed.extend([wmf_record(0x020b, &[1, 1]), wmf_record(0x0228, &[1, 0])]);
    assert!(inspect(&recorded_frame_wmf(&framed, [0, 0, 96, 48])).is_err());

    let dense_scanlines: Vec<i16> = (0..2048).collect();
    let dense = wmf_region_record([0, 0, 2048, 1], &[(0, 1, dense_scanlines)]);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&dense), 1, 1))
            .unwrap()
            .primitive_work,
        4224
    );
    let too_dense_scanlines: Vec<i16> = (0..2050).collect();
    let too_dense = wmf_region_record([0, 0, 2050, 1], &[(0, 1, too_dense_scanlines)]);
    assert!(inspect(&wmf(&[too_dense], 1, 1)).is_err());

    let fill = wmf_record(0x0228, &[1, 0]);
    let mut work = vec![red_brush, select_brush, block];
    work.extend(vec![fill.clone(); 254]);
    assert_eq!(inspect(&wmf(&work, 1, 1)).unwrap().primitive_work, 32644);
    work.push(fill);
    assert!(inspect(&wmf(&work, 1, 1)).is_err());
}

fn wmf_with_red_brush(extra: Vec<Vec<u8>>) -> Vec<u8> {
    let mut records = vec![
        wmf_record(0x0103, &[8]),
        wmf_record(0x020c, &[48, 96]),
        wmf_record(0x020e, &[48, 96]),
        wmf_record(0x02fc, &[0, 0xff, 0, 0]),
        wmf_record(0x012d, &[0]),
        wmf_record(0x012d, &[0x8008]),
    ];
    records.extend(extra);
    wmf(&records, 96, 48)
}

#[cfg(windows)]
#[test]
fn real_wmf_offset_clip_moves_private_memory_clip() {
    let pixels = super::decode(&wmf_with_red_brush(vec![
        wmf_record(0x0416, &[32, 40, 8, 8]),
        wmf_record(0x0220, &[8, 8]),
        wmf_record(0x041b, &[48, 96, 0, 0]),
    ]))
    .unwrap()
    .to_rgba8();
    assert_eq!(pixels.dimensions(), (96, 48));
    for point in [(16, 16), (32, 24), (47, 39)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [255, 0, 0, 255]);
    }
    for point in [(8, 8), (12, 12), (48, 24), (32, 40)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0[3], 0);
    }
}

#[cfg(windows)]
#[test]
fn real_wmf_scanline_regions_render_operations_in_private_memory() {
    let two_bands = wmf_region_record(
        [0, 0, 96, 48],
        &[(0, 24, vec![8, 40]), (24, 48, vec![56, 88])],
    );
    let fill = super::decode(&wmf_with_red_brush(vec![
        two_bands,
        wmf_record(0x0228, &[1, 0]),
    ]))
    .unwrap()
    .to_rgba8();
    assert_eq!(fill.dimensions(), (96, 48));
    for point in [(24, 12), (72, 36)] {
        assert_eq!(fill.get_pixel(point.0, point.1).0, [255, 0, 0, 255]);
    }
    for point in [(4, 24), (72, 12), (24, 36)] {
        assert_eq!(fill.get_pixel(point.0, point.1).0[3], 0);
    }

    let block = wmf_region_record([24, 12, 72, 36], &[(12, 36, vec![24, 72])]);
    let frame = super::decode(&wmf_with_red_brush(vec![
        block.clone(),
        wmf_record(0x0429, &[1, 0, 4, 4]),
    ]))
    .unwrap()
    .to_rgba8();
    assert_eq!(frame.dimensions(), (96, 48));
    for point in [(26, 24), (48, 14)] {
        assert_eq!(frame.get_pixel(point.0, point.1).0, [255, 0, 0, 255]);
    }
    for point in [(4, 4), (48, 24)] {
        assert_eq!(frame.get_pixel(point.0, point.1).0[3], 0);
    }

    let inverted = super::decode(&wmf_with_red_brush(vec![
        wmf_record(0x041b, &[48, 96, 0, 0]),
        block.clone(),
        wmf_record(0x012a, &[1]),
    ]))
    .unwrap()
    .to_rgba8();
    assert_eq!(inverted.dimensions(), (96, 48));
    for point in [(26, 24), (48, 24), (71, 35)] {
        let color = inverted.get_pixel(point.0, point.1).0;
        assert!(
            color[0] < 16 && color[1] > 239 && color[2] > 239,
            "expected inverted cyan at {point:?}, got {color:?}"
        );
    }
    for point in [(4, 4), (23, 12), (48, 11), (48, 36), (72, 24)] {
        assert_eq!(inverted.get_pixel(point.0, point.1).0, [255, 0, 0, 255]);
    }

    let painted = super::decode(&wmf_with_red_brush(vec![
        block.clone(),
        wmf_record(0x012b, &[1]),
    ]))
    .unwrap()
    .to_rgba8();
    assert_eq!(painted.dimensions(), (96, 48));
    assert_eq!(painted.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(painted.get_pixel(4, 4).0[3], 0);

    let clipped = super::decode(&wmf_with_red_brush(vec![
        block.clone(),
        wmf_record(0x012c, &[1]),
        wmf_record(0x01f0, &[1]),
        wmf_record(0x041b, &[48, 96, 0, 0]),
    ]))
    .unwrap()
    .to_rgba8();
    assert_eq!(clipped.dimensions(), (96, 48));
    assert_eq!(clipped.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(clipped.get_pixel(4, 4).0[3], 0);
    assert_eq!(clipped.get_pixel(24, 12).0, [255, 0, 0, 255]);
    assert_eq!(clipped.get_pixel(23, 12).0[3], 0);

    let recorded_clip = super::decode(&wmf_with_red_brush(vec![
        block,
        wmf_record(0x012d, &[1]),
        wmf_record(0x01f0, &[1]),
        wmf_record(0x041b, &[48, 96, 0, 0]),
    ]))
    .unwrap()
    .to_rgba8();
    assert_eq!(recorded_clip.dimensions(), (96, 48));
    assert_eq!(recorded_clip.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(recorded_clip.get_pixel(4, 4).0[3], 0);
}

#[cfg(windows)]
#[test]
fn real_wmf_state_records_preserve_vector_output_in_private_memory() {
    let rectangle = wmf_record(0x041b, &[40, 88, 8, 8]);
    let baseline = super::decode(&wmf_with_red_brush(vec![rectangle]))
        .unwrap()
        .to_rgba8();
    let with_state = super::decode(&wmf_with_red_brush(vec![
        wmf_record(0x0107, &[4]),
        wmf_record(0x0108, &[3]),
        wmf_record(0x012e, &[0x11f]),
        wmf_record(0x0209, &[0x00ff, 0]),
        wmf_record(0x020a, &[2, 6]),
        wmf_record(0x0231, &[1, 0]),
        wmf_record(0x041b, &[40, 88, 8, 8]),
    ]))
    .unwrap()
    .to_rgba8();
    assert_eq!(baseline.dimensions(), (96, 48));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(baseline.as_raw(), with_state.as_raw());
}

#[cfg(windows)]
#[test]
fn real_wmf_set_pixel_renders_one_exact_pixel_in_private_memory() {
    let pixel = wmf_record(0x041f, &[0x00ff, 0, 24, 48]);
    let pixels = super::decode(&wmf_with_red_brush(vec![pixel]))
        .unwrap()
        .to_rgba8();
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
        let pixels = super::decode(&wmf_with_red_brush(records))
            .unwrap()
            .to_rgba8();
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
    let intersected = super::decode(&wmf_with_red_brush(vec![
        wmf_record(0x0416, &[40, 80, 8, 16]),
        wmf_record(0x041b, &[48, 96, 0, 0]),
    ]))
    .unwrap()
    .to_rgba8();
    assert_eq!(intersected.dimensions(), (96, 48));
    assert_eq!(intersected.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(intersected.get_pixel(12, 24).0[3], 0);
    assert_eq!(intersected.get_pixel(83, 24).0[3], 0);

    let excluded = super::decode(&wmf_with_red_brush(vec![
        wmf_record(0x0415, &[32, 64, 16, 32]),
        wmf_record(0x041b, &[48, 96, 0, 0]),
    ]))
    .unwrap()
    .to_rgba8();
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
    let pixels = super::decode(&wmf_with_red_brush(vec![record]))
        .unwrap()
        .to_rgba8();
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
    let baseline = super::decode(&wmf_with_red_brush(vec![rectangle.clone()]))
        .unwrap()
        .to_rgba8();
    assert_eq!(baseline.dimensions(), (96, 48));
    assert!(baseline.pixels().any(|pixel| {
        pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
    }));
    for kind in [0x0410u16, 0x0412u16] {
        let scaled = super::decode(&wmf_with_red_brush(vec![
            wmf_scale_extent_record(kind, [1, 2, 1, 2]),
            rectangle.clone(),
        ]))
        .unwrap()
        .to_rgba8();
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
    let baseline = super::decode(&wmf_with_red_brush(vec![rectangle.clone()]))
        .unwrap()
        .to_rgba8();
    assert_eq!(baseline.dimensions(), (96, 48));
    assert!(baseline.pixels().any(|pixel| {
        pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
    }));
    for kind in [0x020fu16, 0x0211u16] {
        let shifted = super::decode(&wmf_with_red_brush(vec![
            wmf_offset_origin_record(kind, [8, 12]),
            rectangle.clone(),
        ]))
        .unwrap()
        .to_rgba8();
        assert_eq!(shifted.dimensions(), (96, 48));
        assert!(shifted.pixels().any(|pixel| {
            pixel.0[0] > 200 && pixel.0[1] < 40 && pixel.0[2] < 40 && pixel.0[3] > 200
        }));
        assert_ne!(baseline.as_raw(), shifted.as_raw());
    }
}

fn color_adjustment_record(fields: [i32; 12]) -> Vec<u8> {
    let mut record = vec![0u8; 32];
    put32(&mut record, 0, 23);
    put32(&mut record, 4, 32);
    for (index, value) in fields.iter().enumerate() {
        put16(&mut record, 8 + index * 2, *value as u16);
    }
    record
}

#[test]
fn emf_color_adjustment_requires_exact_documented_ranges() {
    let neutral = [24, 0, 0, 10000, 10000, 10000, 0, 10000, 0, 0, 0, 0];
    let extreme = [
        24, 3, 8, 2500, 65000, 2500, 4000, 6000, -100, 100, -100, 100,
    ];
    for fields in [neutral, extreme] {
        let record = color_adjustment_record(fields);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
        assert!(inspect(&emf(&[path_record(59), record, path_record(60)], 96, 48)).is_err());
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
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    for record in [valid[..28].to_vec(), [valid.as_slice(), &[0; 4]].concat()] {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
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
            assert!(inspect(&emf(&records, 96, 48)).is_ok());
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
        assert!(inspect(&emf(
            &[color_adjustment_record(fields), emf_stretchblt_record(&dib)],
            96,
            48
        ))
        .is_err());
    }

    for selected in [None, Some(1), Some(2), Some(3), Some(4)] {
        let mut records = vec![non_neutral.clone()];
        if let Some(selected) = selected {
            records.push(stretch_mode(selected));
        }
        records.push(emf_bitblt_record(&dib));
        assert!(inspect(&emf(&records, 96, 48)).is_err());
    }

    for transfer in [emf_stretchblt_record(&dib), emf_stretchdibits_record(&dib)] {
        for selected in [None, Some(1), Some(2), Some(3)] {
            let mut records = vec![non_neutral.clone()];
            if let Some(selected) = selected {
                records.push(stretch_mode(selected));
            }
            records.push(transfer.clone());
            assert!(inspect(&emf(&records, 96, 48)).is_err());
        }
        assert!(inspect(&emf(
            &[non_neutral.clone(), stretch_mode(4), transfer.clone(),],
            96,
            48
        ))
        .is_ok());
    }

    for selected in [None, Some(1), Some(2), Some(3), Some(4)] {
        let mut records = vec![non_neutral.clone()];
        if let Some(selected) = selected {
            records.push(stretch_mode(selected));
        }
        records.push(emf_setdibits_record(&dib));
        assert!(inspect(&emf(&records, 96, 48)).is_ok());
    }

    assert!(inspect(&emf(
        &[non_neutral.clone(), neutral, emf_stretchblt_record(&dib),],
        96,
        48
    ))
    .is_ok());

    let save = emf_record(33, &[]);
    let restore = emf_record(34, &[-1]);
    assert!(inspect(&emf(
        &[
            non_neutral.clone(),
            stretch_mode(4),
            save.clone(),
            stretch_mode(1),
            restore.clone(),
            emf_stretchblt_record(&dib),
        ],
        96,
        48
    ))
    .is_ok());
    assert!(inspect(&emf(
        &[
            non_neutral.clone(),
            save.clone(),
            stretch_mode(4),
            restore.clone(),
            emf_stretchblt_record(&dib),
        ],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(
        &[save, non_neutral, restore, emf_stretchblt_record(&dib),],
        96,
        48
    ))
    .is_ok());
}

#[cfg(windows)]
#[test]
fn real_emf_color_adjustment_preserves_vector_output_in_private_memory() {
    let baseline = super::decode(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]))
        .unwrap()
        .to_rgba8();
    let adjustment = color_adjustment_record([
        24, 3, 8, 2500, 65000, 2500, 4000, 6000, -100, 100, -100, 100,
    ]);
    let adjusted = super::decode(&red_rectangle_after_records(
        vec![adjustment],
        [8, 8, 88, 40],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(baseline.dimensions(), (98, 50));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(baseline.as_raw(), adjusted.as_raw());
}

#[test]
fn emf_icm_mode_admits_enumeration_values() {
    for mode in 1..=4 {
        let record = emf_record(98, &[mode]);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
        assert!(inspect(&emf(&[path_record(59), record, path_record(60)], 96, 48)).is_err());
    }
    let valid = emf_record(98, &[1]);
    for record in [
        emf_record(98, &[0]),
        emf_record(98, &[5]),
        emf_record(98, &[u32::MAX as i32]),
        valid[..8].to_vec(),
        [valid.as_slice(), &[0; 4]].concat(),
    ] {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
}

#[cfg(windows)]
#[test]
fn real_emf_icm_modes_preserve_admitted_output() {
    let baseline = super::decode(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]))
        .unwrap()
        .to_rgba8();
    let dib_record = emf_alpha_blend_record(&alpha_blend_dib(3, 2, 0));
    let dib_baseline = super::decode(&emf(std::slice::from_ref(&dib_record), 97, 49))
        .unwrap()
        .to_rgba8();
    let text_baseline = super::decode(&emf_with_text_font(
        emf_font_record("Arial"),
        1,
        0,
        emf_small_text_out_record(0x0100, "ICM"),
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(baseline.dimensions(), (98, 50));
    assert_eq!(baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    for mode in 1..=4 {
        let with_mode = super::decode(&red_rectangle_after_records(
            vec![emf_record(98, &[mode])],
            [8, 8, 88, 40],
        ))
        .unwrap()
        .to_rgba8();
        assert_eq!(
            baseline.as_raw(),
            with_mode.as_raw(),
            "ICM mode {mode} changed admitted vector output"
        );
        let dib_with_mode =
            super::decode(&emf(&[emf_record(98, &[mode]), dib_record.clone()], 97, 49))
                .unwrap()
                .to_rgba8();
        assert_eq!(
            dib_baseline.as_raw(),
            dib_with_mode.as_raw(),
            "ICM mode {mode} changed admitted bitmap output"
        );
        let text_with_mode = super::decode(&emf(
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
        ))
        .unwrap()
        .to_rgba8();
        assert_eq!(
            text_baseline.as_raw(),
            text_with_mode.as_raw(),
            "ICM mode {mode} changed admitted text output"
        );
    }
}

fn gradient_fill_record(
    mode: u32,
    bounds: [i32; 4],
    vertices: &[(i32, i32, u16, u16, u16)],
    meshes: &[Vec<u32>],
) -> Vec<u8> {
    let mut record = Vec::new();
    record.extend_from_slice(&118u32.to_le_bytes());
    record.extend_from_slice(&0u32.to_le_bytes());
    for value in bounds {
        record.extend_from_slice(&value.to_le_bytes());
    }
    record.extend_from_slice(&(vertices.len() as u32).to_le_bytes());
    record.extend_from_slice(&(meshes.len() as u32).to_le_bytes());
    record.extend_from_slice(&mode.to_le_bytes());
    for &(x, y, red, green, blue) in vertices {
        record.extend_from_slice(&x.to_le_bytes());
        record.extend_from_slice(&y.to_le_bytes());
        for value in [red, green, blue, u16::MAX] {
            record.extend_from_slice(&value.to_le_bytes());
        }
    }
    for mesh in meshes {
        for &index in mesh {
            record.extend_from_slice(&index.to_le_bytes());
        }
        if mode != 2 {
            record.extend_from_slice(&[0; 4]);
        }
    }
    let length = record.len() as u32;
    put32(&mut record, 4, length);
    record
}

#[test]
fn emf_gradient_fill_requires_exact_modes_vertices_indices_and_work_bounds() {
    let red = (8, 8, u16::MAX, 0, 0);
    let green = (88, 8, 0, u16::MAX, 0);
    let blue = (48, 40, 0, 0, u16::MAX);
    for mode in [0, 1] {
        let record = gradient_fill_record(mode, [8, 8, 88, 40], &[red, blue], &[vec![0, 1]]);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            18
        );
        let mut padded = record.clone();
        let padding = padded.len() - 4;
        put32(&mut padded, padding, u32::MAX);
        assert!(inspect(&emf(&[padded], 96, 48)).is_ok());
    }
    let triangle = gradient_fill_record(2, [8, 8, 88, 40], &[red, green, blue], &[vec![0, 1, 2]]);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&triangle), 96, 48))
            .unwrap()
            .primitive_work,
        19
    );
    assert!(inspect(&emf(
        &[path_record(59), triangle.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());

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
    let mut wrong_count = valid.clone();
    put32(&mut wrong_count, 24, 3);
    invalid.push(wrong_count);
    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }

    let meshes = vec![vec![0, 1]; 2047];
    let maximum = gradient_fill_record(0, [8, 8, 88, 40], &[red, blue], &meshes);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32754
    );
    let mut too_much = meshes;
    too_much.push(vec![0, 1]);
    let over = gradient_fill_record(0, [8, 8, 88, 40], &[red, blue], &too_much);
    assert!(inspect(&emf(&[over], 1, 1)).is_err());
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
        let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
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
    let pixels = super::decode(&emf(&[triangle], 97, 49)).unwrap().to_rgba8();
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

fn emf_ext_create_pen_record(
    index: u32,
    pen_style: u32,
    width: u32,
    brush_style: u32,
    color_ref: u32,
    brush_hatch: u32,
    entries: &[u32],
) -> Vec<u8> {
    let mut record = Vec::new();
    record.extend_from_slice(&95u32.to_le_bytes());
    record.extend_from_slice(&0u32.to_le_bytes());
    for value in [
        index,
        0,
        0,
        0,
        0,
        pen_style,
        width,
        brush_style,
        color_ref,
        brush_hatch,
        entries.len() as u32,
    ] {
        record.extend_from_slice(&value.to_le_bytes());
    }
    for &entry in entries {
        record.extend_from_slice(&entry.to_le_bytes());
    }
    let length = record.len() as u32;
    put32(&mut record, 4, length);
    record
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
        assert_eq!(
            inspect(&emf(std::slice::from_ref(record), 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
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
    for offset in [12, 16, 20, 24] {
        let mut with_dib = valid.clone();
        put32(&mut with_dib, offset, 4);
        invalid.push(with_dib);
    }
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
    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }

    let mut out_of_range = valid.clone();
    put32(&mut out_of_range, 8, 8);
    assert!(inspect(&emf(&[out_of_range], 96, 48)).is_err());
    assert!(inspect(&emf(&[valid.clone(), valid.clone()], 96, 48)).is_err());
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
    assert!(inspect(&emf(
        &[path_record(59), valid.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());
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
    let pixels = super::decode(&document).unwrap().to_rgba8();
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

#[allow(clippy::too_many_arguments)]
fn emf_ext_create_pen_dib_record(
    index: u32,
    pen_style: u32,
    width: u32,
    brush_style: u32,
    color_ref: u32,
    entries: &[u32],
    dib: &[u8],
    gap: usize,
) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let bits_per_pixel = u16::from_le_bytes([dib[14], dib[15]]);
    let palette_entries: usize = match bits_per_pixel {
        1 => 2,
        4 => 16,
        8 => 256,
        _ => 0,
    };
    let cb_bmi = 40 + palette_entries * 4;
    let bits = dib.get(cb_bmi..).unwrap_or_default();
    let off_bmi = 52 + entries.len() * 4 + gap;
    let off_bits = off_bmi + cb_bmi;
    let mut record = Vec::with_capacity(off_bits + bits.len());
    record.extend_from_slice(&95u32.to_le_bytes());
    record.extend_from_slice(&0u32.to_le_bytes());
    record.extend_from_slice(&index.to_le_bytes());
    record.extend_from_slice(&(off_bmi as u32).to_le_bytes());
    record.extend_from_slice(&(cb_bmi as u32).to_le_bytes());
    record.extend_from_slice(&(off_bits as u32).to_le_bytes());
    record.extend_from_slice(&(bits.len() as u32).to_le_bytes());
    record.extend_from_slice(&pen_style.to_le_bytes());
    record.extend_from_slice(&width.to_le_bytes());
    record.extend_from_slice(&brush_style.to_le_bytes());
    record.extend_from_slice(&color_ref.to_le_bytes());
    record.extend_from_slice(&0u32.to_le_bytes());
    record.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for entry in entries {
        record.extend_from_slice(&entry.to_le_bytes());
    }
    record.resize(off_bmi, 0xa5);
    record.extend_from_slice(&dib[..cb_bmi.min(dib.len())]);
    record.extend_from_slice(bits);
    let size = record.len() as u32;
    put32(&mut record, 4, size);
    record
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
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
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

    for (offset, value) in [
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
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }

    let mut missing_dib = base.clone();
    for offset in [12, 16, 20, 24] {
        put32(&mut missing_dib, offset, 0);
    }
    invalid.push(missing_dib);

    let mut separated_bits = base.clone();
    put32(&mut separated_bits, 20, 96);
    invalid.push(separated_bits);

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
        let mut record = base.clone();
        put32(&mut record, header + offset, value);
        invalid.push(record);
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
        let mut record = base.clone();
        put32(&mut record, header + offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(12usize, 2u16), (14, 2), (14, 12), (14, 48)] {
        let mut record = base.clone();
        put16(&mut record, header + offset, value);
        invalid.push(record);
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
    let mut bad_palette_count = indexed_base.clone();
    put32(&mut bad_palette_count, 52 + 32, 15);
    invalid.push(bad_palette_count);
    let mut bad_palette_entry = indexed_base;
    bad_palette_entry[52 + 40 + 3] = 1;
    invalid.push(bad_palette_entry);

    for (case, record) in invalid.into_iter().enumerate() {
        assert!(
            inspect(&emf(&[record], 96, 48)).is_err(),
            "invalid case {case} was admitted"
        );
    }

    assert!(inspect(&emf(
        &[path_record(59), base.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(&[base.clone(), base.clone()], 96, 48)).is_err());
    assert!(inspect(&emf(
        &[base.clone(), emf_record(37, &[1]), emf_record(40, &[1])],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(&[base.clone(), emf_record(40, &[1])], 96, 48)).is_ok());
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
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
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
    assert!(inspect(&emf(&[over], 1, 1)).is_err());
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
        assert!(inspect(&emf(&[oversized], 1, 1)).is_err());
    }

    let repeated_dib = pattern_dib(200, 100, 24, 0);
    let first = emf_ext_create_pen_dib_record(1, 0x0001_0000, 8, 6, 0, &[], &repeated_dib, 0);
    let second = emf_ext_create_pen_dib_record(2, 0x0001_0000, 8, 6, 0, &[], &repeated_dib, 0);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&first), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&emf(&[first, second], 1, 1)).is_err());

    let balanced =
        emf_ext_create_pen_dib_record(1, 0x0001_0000, 8, 6, 0, &[], &pattern_dib(8, 8, 24, 0), 0);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&balanced), 1024, 1024))
            .unwrap()
            .primitive_work,
        64
    );
    assert!(inspect(&emf(&[balanced], 1025, 1024)).is_err());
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
        let pixels = super::decode(&document).unwrap().to_rgba8();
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
        for point in [(48u32, 36u32), (12, 12)] {
            assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
        }
    }
}

fn emf_ext_flood_fill_record(start: [i32; 2], color: u32, mode: u32) -> Vec<u8> {
    emf_record(53, &[start[0], start[1], color as i32, mode as i32])
}

#[test]
fn emf_ext_flood_fill_requires_exact_layout_bounded_start_color_and_mode() {
    for mode in [0, 1] {
        for start in [[-1_000_000, 1_000_000], [0, 0]] {
            let record = emf_ext_flood_fill_record(start, 0x00ff_ffff, mode);
            assert_eq!(
                inspect(&emf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .primitive_work,
                128
            );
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
    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    assert!(inspect(&emf(
        &[path_record(59), valid.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());
    let mut fills = vec![valid.clone(); 256];
    assert_eq!(inspect(&emf(&fills, 1, 1)).unwrap().primitive_work, 32768);
    fills.push(valid);
    assert!(inspect(&emf(&fills, 1, 1)).is_err());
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
    let pixels = super::decode(&border_fill).unwrap().to_rgba8();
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
    let pixels = super::decode(&surface_fill).unwrap().to_rgba8();
    assert_eq!(pixels.dimensions(), (98, 50));
    for point in [(48, 32), (20, 24)] {
        let color = pixels.get_pixel(point.0, point.1).0;
        assert!(color[2] > 200 && color[0] < 60 && color[3] > 200);
    }
    assert_eq!(pixels.get_pixel(12, 32).0, [0, 0, 0, 0]);
    assert_eq!(pixels.get_pixel(4, 4).0, [0, 0, 0, 0]);
}

fn wmf_ext_flood_fill_record(start: [i16; 2], color: u32, mode: u16) -> Vec<u8> {
    wmf_record(
        0x0548,
        &[
            mode,
            color as u16,
            (color >> 16) as u16,
            start[1] as u16,
            start[0] as u16,
        ],
    )
}

fn wmf_flood_fill_record(start: [i16; 2], color: u32) -> Vec<u8> {
    wmf_record(
        0x0419,
        &[
            color as u16,
            (color >> 16) as u16,
            start[1] as u16,
            start[0] as u16,
        ],
    )
}

fn wmf_patblt_record(rop: u32, x: i16, y: i16, width: i16, height: i16) -> Vec<u8> {
    wmf_record(
        0x061d,
        &[
            rop as u16,
            (rop >> 16) as u16,
            height as u16,
            width as u16,
            y as u16,
            x as u16,
        ],
    )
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
            assert_eq!(
                inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .primitive_work,
                4
            );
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
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }

    let framed = recorded_frame_wmf(std::slice::from_ref(&valid), [0, 0, 96, 48]);
    assert_eq!(inspect(&framed).unwrap().primitive_work, 4);
    assert!(inspect(&recorded_frame_wmf(
        &[valid.clone(), wmf_record(0x020b, &[1, 1]), valid.clone()],
        [0, 0, 96, 48],
    ))
    .is_err());

    let repeated = vec![valid.clone(); 4095];
    assert_eq!(
        inspect(&wmf(&repeated, 1, 1)).unwrap().primitive_work,
        16_380
    );
    let mut too_many = repeated;
    too_many.push(valid);
    assert!(inspect(&wmf(&too_many, 1, 1)).is_err());
}

fn wmf_bitblt_no_bitmap_record(
    rop: u32,
    source: [i16; 2],
    reserved: i16,
    destination: [i16; 4],
) -> Vec<u8> {
    let [y_src, x_src] = source;
    let [x_dest, y_dest, width, height] = destination;
    wmf_record(
        0x0922,
        &[
            rop as u16,
            (rop >> 16) as u16,
            y_src as u16,
            x_src as u16,
            reserved as u16,
            height as u16,
            width as u16,
            y_dest as u16,
            x_dest as u16,
        ],
    )
}

fn wmf_stretchblt_no_bitmap_record(
    rop: u32,
    source_size: [i16; 2],
    source: [i16; 2],
    reserved: i16,
    destination: [i16; 4],
) -> Vec<u8> {
    let [source_height, source_width] = source_size;
    let [y_src, x_src] = source;
    let [x_dest, y_dest, width, height] = destination;
    wmf_record(
        0x0b23,
        &[
            rop as u16,
            (rop >> 16) as u16,
            source_height as u16,
            source_width as u16,
            y_src as u16,
            x_src as u16,
            reserved as u16,
            height as u16,
            width as u16,
            y_dest as u16,
            x_dest as u16,
        ],
    )
}

fn wmf_dib_bitblt_no_bitmap_record(
    rop: u32,
    source: [i16; 2],
    reserved: i16,
    destination: [i16; 4],
) -> Vec<u8> {
    let [y_src, x_src] = source;
    let [x_dest, y_dest, width, height] = destination;
    wmf_record(
        0x0940,
        &[
            rop as u16,
            (rop >> 16) as u16,
            y_src as u16,
            x_src as u16,
            reserved as u16,
            height as u16,
            width as u16,
            y_dest as u16,
            x_dest as u16,
        ],
    )
}

fn wmf_dib_stretchblt_no_bitmap_record(
    rop: u32,
    source_size: [i16; 2],
    source: [i16; 2],
    reserved: i16,
    destination: [i16; 4],
) -> Vec<u8> {
    let [source_height, source_width] = source_size;
    let [y_src, x_src] = source;
    let [x_dest, y_dest, width, height] = destination;
    wmf_record(
        0x0b41,
        &[
            rop as u16,
            (rop >> 16) as u16,
            source_height as u16,
            source_width as u16,
            y_src as u16,
            x_src as u16,
            reserved as u16,
            height as u16,
            width as u16,
            y_dest as u16,
            x_dest as u16,
        ],
    )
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
                assert_eq!(
                    inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                        .unwrap()
                        .primitive_work,
                    4
                );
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
    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }

    for record in [bitblt.clone(), stretchblt.clone()] {
        assert!(inspect(&recorded_frame_wmf(
            &[record.clone(), wmf_record(0x020b, &[1, 1]), record.clone(),],
            [0, 0, 96, 48],
        ))
        .is_err());
    }
    let mut records = vec![bitblt; 2047];
    records.extend(vec![stretchblt; 2048]);
    assert_eq!(
        inspect(&wmf(&records, 1, 1)).unwrap().primitive_work,
        16_380
    );
    records.push(wmf_bitblt_no_bitmap_record(
        0x0000_0042,
        [0, 0],
        0,
        [8, 12, 40, 20],
    ));
    assert!(inspect(&wmf(&records, 1, 1)).is_err());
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
                assert_eq!(
                    inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                        .unwrap()
                        .primitive_work,
                    4
                );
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
    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }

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
fn real_wmf_constant_blts_render_black_and_white_rectangles_in_private_memory() {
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
    ];
    for (record, color) in expected {
        let pixels = super::decode(&wmf(
            &[
                wmf_record(0x0103, &[8]),
                wmf_record(0x020c, &[48, 96]),
                wmf_record(0x020e, &[48, 96]),
                record,
            ],
            96,
            48,
        ))
        .unwrap()
        .to_rgba8();
        assert_eq!(pixels.dimensions(), (96, 48));
        for y in 12u32..32 {
            for x in 8u32..48 {
                assert_eq!(pixels.get_pixel(x, y).0, color);
            }
        }
        for point in [(7u32, 12u32), (48, 12), (8, 11), (8, 32), (4, 4)] {
            assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
        }
    }
}

#[cfg(windows)]
#[test]
fn real_wmf_constant_dib_blts_render_black_and_white_rectangles_in_private_memory() {
    const BLACKNESS: u32 = 0x0000_0042;
    const WHITENESS: u32 = 0x00ff_0062;
    let expected = [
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
        let pixels = super::decode(&wmf(
            &[
                wmf_record(0x0103, &[8]),
                wmf_record(0x020c, &[48, 96]),
                wmf_record(0x020e, &[48, 96]),
                record,
            ],
            96,
            48,
        ))
        .unwrap()
        .to_rgba8();
        assert_eq!(pixels.dimensions(), (96, 48));
        for y in 12u32..32 {
            for x in 8u32..48 {
                assert_eq!(pixels.get_pixel(x, y).0, color);
            }
        }
        for point in [(7u32, 12u32), (48, 12), (8, 11), (8, 32), (4, 4)] {
            assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
        }
    }
}

#[test]
fn wmf_ext_flood_fill_requires_exact_layout_bounded_color_and_mode() {
    for mode in [0, 1] {
        for start in [[i16::MIN, i16::MAX], [0, 0]] {
            let record = wmf_ext_flood_fill_record(start, 0x00ff_ffff, mode);
            assert_eq!(
                inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .primitive_work,
                128
            );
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
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
    let framed = recorded_frame_wmf(std::slice::from_ref(&valid), [0, 0, 96, 48]);
    assert_eq!(inspect(&framed).unwrap().primitive_work, 128);
    assert!(inspect(&recorded_frame_wmf(
        &[valid.clone(), wmf_record(0x020b, &[1, 1]), valid.clone(),],
        [0, 0, 96, 48],
    ))
    .is_err());
    let mut fills = vec![valid.clone(); 256];
    assert_eq!(inspect(&wmf(&fills, 1, 1)).unwrap().primitive_work, 32768);
    fills.push(valid);
    assert!(inspect(&wmf(&fills, 1, 1)).is_err());
}

#[test]
fn wmf_flood_fill_requires_exact_layout_bounded_color_and_stable_frame() {
    for start in [[i16::MIN, i16::MAX], [0, 0]] {
        let record = wmf_flood_fill_record(start, 0x00ff_ffff);
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            128
        );
    }
    let valid = wmf_flood_fill_record([8, 8], 0x0000_00ff);
    for record in [
        wmf_flood_fill_record([8, 8], 0x0100_0000),
        valid[..12].to_vec(),
        [valid.as_slice(), &[0, 0]].concat(),
    ] {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
    let framed = recorded_frame_wmf(std::slice::from_ref(&valid), [0, 0, 96, 48]);
    assert_eq!(inspect(&framed).unwrap().primitive_work, 128);
    assert!(inspect(&recorded_frame_wmf(
        &[valid.clone(), wmf_record(0x020b, &[1, 1]), valid.clone(),],
        [0, 0, 96, 48],
    ))
    .is_err());
    let mut fills = vec![valid.clone(); 256];
    assert_eq!(inspect(&wmf(&fills, 1, 1)).unwrap().primitive_work, 32768);
    fills.push(valid);
    assert!(inspect(&wmf(&fills, 1, 1)).is_err());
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
    let pixels = super::decode(&border_fill).unwrap().to_rgba8();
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
    let pixels = super::decode(&legacy_border_fill).unwrap().to_rgba8();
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
    let pixels = super::decode(&surface_fill).unwrap().to_rgba8();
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
    let pixels = super::decode(&wmf_with_red_brush(vec![wmf_patblt_record(
        0x00f0_0021,
        8,
        12,
        40,
        20,
    )]))
    .unwrap()
    .to_rgba8();
    assert_eq!(pixels.dimensions(), (96, 48));
    for point in [(8, 12), (24, 20), (47, 31)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [255, 0, 0, 255]);
    }
    for point in [(7, 12), (48, 12), (8, 11), (8, 32), (4, 4)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0[3], 0);
    }

    let black = super::decode(&wmf_with_red_brush(vec![wmf_patblt_record(
        0x0000_0042,
        8,
        12,
        40,
        20,
    )]))
    .unwrap()
    .to_rgba8();
    assert_eq!(black.get_pixel(24, 20).0, [0, 0, 0, 255]);
    assert_eq!(black.get_pixel(4, 4).0[3], 0);

    let white = super::decode(&wmf_with_red_brush(vec![wmf_patblt_record(
        0x00ff_0062,
        8,
        12,
        40,
        20,
    )]))
    .unwrap()
    .to_rgba8();
    assert_eq!(white.get_pixel(24, 20).0, [255, 255, 255, 255]);
    assert_eq!(white.get_pixel(4, 4).0[3], 0);
}

#[test]
fn emf_set_text_justification_requires_exact_layout_and_bounded_values() {
    for (extra, count) in [(0, 0), (-1_000_000, 1_000_000), (1_000_000, 0)] {
        let record = emf_record(120, &[extra, count]);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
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
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    assert!(inspect(&emf(&[path_record(59), valid, path_record(60)], 96, 48)).is_err());
}

#[test]
fn emf_and_wmf_layout_records_admit_only_default_ltr_state() {
    let emf_layout = emf_record(115, &[0]);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&emf_layout), 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
    for reserved in [0, 0xabcd, u16::MAX] {
        let wmf_layout = wmf_record(0x0149, &[0, reserved]);
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&wmf_layout), 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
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
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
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
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
    assert!(inspect(&emf(
        &[path_record(59), emf_layout, path_record(60)],
        96,
        48
    ))
    .is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_set_text_justification_preserves_vector_output_in_private_memory() {
    let baseline = super::decode(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]))
        .unwrap()
        .to_rgba8();
    let with_state = super::decode(&red_rectangle_after_records(
        vec![emf_record(120, &[8, 2])],
        [8, 8, 88, 40],
    ))
    .unwrap()
    .to_rgba8();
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
        let pixels = super::decode(&emf(&records, 96, 48)).unwrap().to_rgba8();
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
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            8
        );
        for color_space in [EMF_COLORSPACE_SRGB, EMF_COLORSPACE_WINDOWS] {
            for intent in [1, 2, 4, 8] {
                let record = emf_color_space_record(1, wide, color_space, intent);
                assert_eq!(
                    inspect(&emf(std::slice::from_ref(&record), 96, 48))
                        .unwrap()
                        .primitive_work,
                    8
                );
            }
        }
    }

    let ansi = emf_color_space_record(1, false, EMF_COLORSPACE_SRGB, 2);
    let second = emf_color_space_record(2, true, EMF_COLORSPACE_WINDOWS, 4);
    assert_eq!(
        inspect(&emf(&[ansi.clone(), emf_record(100, &[1])], 96, 48))
            .unwrap()
            .primitive_work,
        8
    );
    assert_eq!(
        inspect(&emf(&[ansi.clone(), emf_record(101, &[1])], 96, 48))
            .unwrap()
            .primitive_work,
        8
    );
    assert_eq!(
        inspect(&emf(
            &[
                ansi.clone(),
                second.clone(),
                emf_record(100, &[1]),
                emf_record(101, &[2]),
            ],
            96,
            48
        ))
        .unwrap()
        .primitive_work,
        16
    );
    assert_eq!(
        inspect(&emf(
            &[
                ansi.clone(),
                emf_record(33, &[]),
                emf_record(100, &[1]),
                emf_record(34, &[-1]),
                emf_record(101, &[1]),
            ],
            96,
            48
        ))
        .unwrap()
        .primitive_work,
        8
    );
}

#[test]
fn emf_color_space_records_reject_invalid_layouts_and_lifecycles() {
    const SRGB: u32 = 0x7352_4742;

    let ansi = emf_color_space_record(1, false, SRGB, 2);
    let wide = emf_color_space_record(1, true, SRGB, 2);
    assert!(inspect(&emf(&[emf_color_space_record(0, false, SRGB, 2)], 96, 48)).is_err());
    assert!(inspect(&emf(&[emf_color_space_record(256, false, SRGB, 2)], 96, 48)).is_err());

    let mut invalid = Vec::new();
    for (offset, value) in [
        (12usize, 0x4241_4421u32),
        (16, 0x0000_0401),
        (20, 324),
        (24, 0),
        (24, 0x1234_5678),
        (28, 0),
        (28, 3),
        (28, 5),
        (28, 16),
    ] {
        let mut record = ansi.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }
    for is_wide in [false, true] {
        let base = if is_wide { &wide } else { &ansi };
        let metadata_end = if is_wide { 600 } else { 340 };
        for offset in [80, metadata_end - 1] {
            let mut record = base.clone();
            record[offset] = 1;
            invalid.push(record);
        }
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
    for (offset, value) in [(20usize, 584u32), (600, 1), (604, 4)] {
        let mut record = wide.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }
    let mut wide_data = wide.clone();
    let wide_data_size = wide_data.len() as u32 + 4;
    put32(&mut wide_data, 4, wide_data_size);
    put32(&mut wide_data, 604, 4);
    wide_data.extend_from_slice(&[0; 4]);
    invalid.push(wide_data);

    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }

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
        assert!(inspect(&emf(&records, 96, 48)).is_err());
    }
}

#[cfg(windows)]
#[test]
fn real_emf_color_space_records_preserve_private_memory_output() {
    let baseline = super::decode(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]))
        .unwrap()
        .to_rgba8();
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
        let pixels = super::decode(&red_rectangle_after_records(records, [8, 8, 88, 40]))
            .unwrap()
            .to_rgba8();
        assert_eq!(baseline.as_raw(), pixels.as_raw());
    }
}

#[cfg(windows)]
#[test]
fn real_emf_and_wmf_default_layout_state_preserve_vector_output() {
    let emf_baseline = super::decode(&red_rectangle_after_records(Vec::new(), [8, 8, 88, 40]))
        .unwrap()
        .to_rgba8();
    let emf_with_layout = super::decode(&red_rectangle_after_records(
        vec![emf_record(115, &[0])],
        [8, 8, 88, 40],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(emf_baseline.dimensions(), (98, 50));
    assert_eq!(emf_baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(emf_baseline.as_raw(), emf_with_layout.as_raw());

    let rectangle = wmf_record(0x041b, &[40, 88, 8, 8]);
    let wmf_baseline = super::decode(&wmf_with_red_brush(vec![rectangle.clone()]))
        .unwrap()
        .to_rgba8();
    let wmf_with_layout = super::decode(&wmf_with_red_brush(vec![
        wmf_record(0x0149, &[0, 0]),
        rectangle,
    ]))
    .unwrap()
    .to_rgba8();
    assert_eq!(wmf_baseline.dimensions(), (96, 48));
    assert_eq!(wmf_baseline.get_pixel(48, 24).0, [255, 0, 0, 255]);
    assert_eq!(wmf_baseline.as_raw(), wmf_with_layout.as_raw());
}

fn emf_region_record(
    kind: u32,
    bounds: [i32; 4],
    brush: Option<u32>,
    stroke: Option<[i32; 2]>,
    rectangles: &[[i32; 4]],
) -> Vec<u8> {
    let data = region_data(rectangles);
    let mut record = Vec::new();
    record.extend_from_slice(&kind.to_le_bytes());
    record.extend_from_slice(&0u32.to_le_bytes());
    for value in bounds {
        record.extend_from_slice(&value.to_le_bytes());
    }
    record.extend_from_slice(&(data.len() as u32).to_le_bytes());
    if let Some(brush) = brush {
        record.extend_from_slice(&brush.to_le_bytes());
    }
    if let Some(stroke) = stroke {
        for value in stroke {
            record.extend_from_slice(&value.to_le_bytes());
        }
    }
    record.extend_from_slice(&data);
    let length = record.len() as u32;
    put32(&mut record, 4, length);
    record
}

#[test]
fn emf_region_fills_frames_inversion_and_paint_require_bounded_rectangles_and_brushes() {
    let block = [[24, 12, 72, 36]];
    let blue_brush = emf_record(39, &[1, 0, 0x00ff_0000, 0]);
    let fill = emf_region_record(71, [16, 8, 80, 40], Some(1), None, &block);
    let frame = emf_region_record(72, [16, 8, 80, 40], Some(0x8000_0000), Some([4, 3]), &block);
    let paint = emf_region_record(74, [16, 8, 80, 40], None, None, &block);
    let invert = emf_region_record(73, [16, 8, 80, 40], None, None, &block);
    assert_eq!(
        inspect(&emf(&[blue_brush.clone(), fill.clone()], 96, 48))
            .unwrap()
            .primitive_work,
        132
    );
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&frame), 96, 48))
            .unwrap()
            .primitive_work,
        132
    );
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&paint), 96, 48))
            .unwrap()
            .primitive_work,
        132
    );
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&invert), 96, 48))
            .unwrap()
            .primitive_work,
        132
    );
    let two = [[0, 0, 8, 8], [16, 16, 24, 24]];
    let invert_two = emf_region_record(73, [0, 0, 24, 24], None, None, &two);
    assert_eq!(
        inspect(&emf(&[invert_two], 96, 48)).unwrap().primitive_work,
        136
    );
    assert_eq!(
        inspect(&emf(
            &[
                blue_brush.clone(),
                emf_region_record(71, [0, 0, 24, 24], Some(1), None, &two),
                emf_region_record(74, [0, 0, 24, 24], None, None, &two),
            ],
            96,
            48
        ))
        .unwrap()
        .primitive_work,
        272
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
    let mut wrong_size = paint.clone();
    put32(&mut wrong_size, 24, 44);
    invalid.push(wrong_size);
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
    for (offset, value) in [(28, 28), (32, 2), (36, 0), (40, 12), (44, 76), (60, 4)] {
        let mut corrupted = paint.clone();
        put32(&mut corrupted, offset, value);
        invalid.push(corrupted);
    }
    let mut outside_bounds = paint.clone();
    put32(&mut outside_bounds, 8, 1_000_001);
    invalid.push(outside_bounds);
    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }

    let pen_at_one = emf_record(38, &[1, 0, 1, 0, 0x0000_00ff]);
    assert!(inspect(&emf(&[pen_at_one, fill.clone()], 96, 48)).is_err());
    assert!(inspect(&emf(
        &[blue_brush.clone(), emf_record(40, &[1]), fill.clone(),],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(
        &[blue_brush, path_record(59), fill.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(&[path_record(59), frame, path_record(60)], 96, 48)).is_err());
    assert!(inspect(&emf(
        &[path_record(59), paint.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(&[path_record(59), invert, path_record(60)], 96, 48)).is_err());

    let records = vec![paint.clone(); 248];
    assert_eq!(inspect(&emf(&records, 1, 1)).unwrap().primitive_work, 32736);
    let mut over = records;
    over.push(paint);
    assert!(inspect(&emf(&over, 1, 1)).is_err());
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
    let pixels = super::decode(&fill).unwrap().to_rgba8();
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
    let pixels = super::decode(&frame).unwrap().to_rgba8();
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
    let pixels = super::decode(&paint).unwrap().to_rgba8();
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
    let pixels = super::decode(&inverted).unwrap().to_rgba8();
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

fn emf_force_ufi_mapping_record(ufi: [u32; 2]) -> Vec<u8> {
    emf_record(109, &[ufi[0] as i32, ufi[1] as i32])
}

fn emf_set_linked_ufis_record(ufis: &[[u32; 2]], reserved: [u32; 2]) -> Vec<u8> {
    let mut values = Vec::with_capacity(3 + ufis.len() * 2);
    values.push(ufis.len() as i32);
    for ufi in ufis {
        values.extend([ufi[0] as i32, ufi[1] as i32]);
    }
    values.extend([reserved[0] as i32, reserved[1] as i32]);
    emf_record(119, &values)
}

#[test]
fn emf_ufi_mapping_state_records_require_exact_bounded_layouts() {
    for ufi in [[0, 0], [0x1234_5678, 0x9abc_def0], [u32::MAX; 2]] {
        let record = emf_force_ufi_mapping_record(ufi);
        assert_eq!(record.len(), 16);
        assert_eq!(inspect(&emf(&[record], 96, 48)).unwrap().primitive_work, 1);
    }

    let force = emf_force_ufi_mapping_record([0x1234_5678, 1]);
    for record in [
        force[..12].to_vec(),
        [force.as_slice(), &[0, 0, 0, 0]].concat(),
    ] {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }

    let empty = emf_set_linked_ufis_record(&[], [u32::MAX; 2]);
    assert_eq!(empty.len(), 20);
    assert_eq!(inspect(&emf(&[empty], 96, 48)).unwrap().primitive_work, 1);

    let exact = vec![[0x1234_5678, 1]; 64];
    let full = emf_set_linked_ufis_record(&exact, [u32::MAX; 2]);
    assert_eq!(full.len(), 20 + 64 * 8);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&full), 96, 48))
            .unwrap()
            .primitive_work,
        1
    );

    let too_many = emf_set_linked_ufis_record(&vec![[1, 2]; 65], [0, 0]);
    assert_eq!(too_many.len(), 20 + 65 * 8);
    assert!(inspect(&emf(&[too_many], 96, 48)).is_err());

    let mut wrong_count = full.clone();
    put32(&mut wrong_count, 8, 63);
    let mut truncated = full.clone();
    truncated.truncate(full.len() - 4);
    let mut trailing = full;
    trailing.extend_from_slice(&[0, 0, 0, 0]);
    let huge_count = emf_record(119, &[u32::MAX as i32, 0, 0]);
    assert_eq!(huge_count.len(), 20);
    for record in [wrong_count, truncated, trailing, huge_count] {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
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
    let baseline = super::decode(&emf(&drawing, 96, 48)).unwrap().to_rgba8();
    assert!(baseline.pixels().any(|pixel| pixel.0 == [255, 0, 0, 255]));

    let mut with_state = vec![
        emf_force_ufi_mapping_record([0x1234_5678, 1]),
        emf_set_linked_ufis_record(
            &[[0x89ab_cdef, 2], [0x1357_2468, 3]],
            [0xffff_ffff, 0xffff_ffff],
        ),
    ];
    with_state.extend(drawing);
    let preserved = super::decode(&emf(&with_state, 96, 48)).unwrap().to_rgba8();
    assert_eq!(baseline.as_raw(), preserved.as_raw());
}

#[test]
fn emf_and_wmf_set_rop2_accept_only_deterministic_modes() {
    for mode in [1u32, 4, 11, 13, 16] {
        assert_eq!(
            inspect(&emf(&[emf_record(20, &[mode as i32])], 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
        assert_eq!(
            inspect(&wmf(&[wmf_record(0x0104, &[mode as u16])], 96, 48))
                .unwrap()
                .primitive_work,
            1
        );
    }

    for mode in [0u32, 2, 3, 5, 6, 7, 8, 9, 10, 12, 14, 15, 17, 255] {
        assert!(inspect(&emf(&[emf_record(20, &[mode as i32])], 96, 48)).is_err());
        assert!(inspect(&wmf(&[wmf_record(0x0104, &[mode as u16])], 96, 48)).is_err());
    }
    assert!(inspect(&emf(&[emf_record(20, &[-1])], 96, 48)).is_err());
    for record in [
        emf_record(20, &[13])[..8].to_vec(),
        [emf_record(20, &[13]).as_slice(), &[0, 0, 0, 0]].concat(),
    ] {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    for record in [wmf_record(0x0104, &[]), wmf_record(0x0104, &[13, 0])] {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
}

fn wmf_red_outline_with_rop2(mode: u16) -> Vec<u8> {
    wmf(
        &[
            wmf_record(0x0103, &[8]),
            wmf_record(0x020c, &[48, 96]),
            wmf_record(0x020e, &[48, 96]),
            wmf_record(0x02fa, &[0, 3, 0, 0x00ff, 0]),
            wmf_record(0x02fc, &[1, 0, 0, 0]),
            wmf_record(0x012d, &[0]),
            wmf_record(0x012d, &[1]),
            wmf_record(0x0104, &[mode]),
            wmf_record(0x041b, &[40, 88, 8, 8]),
        ],
        96,
        48,
    )
}

fn emf_red_outline_with_rop2(mode: u32) -> Vec<u8> {
    emf(
        &[
            emf_record(38, &[1, 0, 3, 0, 0x00ff]),
            emf_record(39, &[2, 1, 0, 0]),
            emf_record(37, &[1]),
            emf_record(37, &[2]),
            emf_record(20, &[mode as i32]),
            emf_record(43, &[8, 8, 88, 40]),
        ],
        96,
        48,
    )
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
            let pixels = super::decode(&encoded).unwrap().to_rgba8();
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

fn wmf_byte_record(kind: u16, payload: &[u8]) -> Vec<u8> {
    assert_eq!(payload.len() % 2, 0);
    let words = 3 + payload.len() / 2;
    let mut record = Vec::with_capacity(6 + payload.len());
    record.extend_from_slice(&(words as u32).to_le_bytes());
    record.extend_from_slice(&kind.to_le_bytes());
    record.extend_from_slice(payload);
    record
}

fn wmf_dib_24(width: i32, height: i32, image_size: u32) -> Vec<u8> {
    assert!(width > 0);
    assert!(height != 0);
    let signed_height = height;
    let height = signed_height.unsigned_abs() as usize;
    let width = width as usize;
    let stride = (width * 3 + 3) & !3;
    let mut dib = Vec::with_capacity(40 + stride * height);
    dib.extend_from_slice(&40u32.to_le_bytes());
    dib.extend_from_slice(&(width as i32).to_le_bytes());
    dib.extend_from_slice(&signed_height.to_le_bytes());
    dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&24u16.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&image_size.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    let mut value = 0u8;
    for _ in 0..height {
        for _ in 0..width * 3 {
            dib.push(value);
            value = value.wrapping_add(29);
        }
        dib.resize(dib.len() + stride - width * 3, 0x5a);
    }
    dib
}

fn wmf_dib_direct(width: i32, height: i32, bits_per_pixel: u16, image_size: u32) -> Vec<u8> {
    assert!(width > 0);
    assert!(height != 0);
    assert!(matches!(bits_per_pixel, 16 | 32));
    let stride = (width as usize * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    let pixel_bytes = stride * height.unsigned_abs() as usize;
    let mut dib = Vec::with_capacity(40 + pixel_bytes);
    dib.extend_from_slice(&40u32.to_le_bytes());
    dib.extend_from_slice(&width.to_le_bytes());
    dib.extend_from_slice(&height.to_le_bytes());
    dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&bits_per_pixel.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&image_size.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend((0..pixel_bytes).map(|index| index as u8));
    dib
}

fn wmf_dib_record(stretch: bool, dib: &[u8]) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap());
    assert!(width > 0 && height != 0);
    let source = [0, 0, width as i16, height.unsigned_abs() as i16];
    wmf_dib_crop_record(stretch, dib, source, [8, 10, source[2], source[3]])
}

fn wmf_dib_crop_record(
    stretch: bool,
    dib: &[u8],
    source: [i16; 4],
    destination: [i16; 4],
) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let mut payload = Vec::new();
    payload.extend_from_slice(&0x00cc_0020u32.to_le_bytes());
    if stretch {
        payload.extend_from_slice(&0u16.to_le_bytes());
        payload.extend_from_slice(&source[3].to_le_bytes());
        payload.extend_from_slice(&source[2].to_le_bytes());
        payload.extend_from_slice(&source[1].to_le_bytes());
        payload.extend_from_slice(&source[0].to_le_bytes());
        payload.extend_from_slice(&destination[3].to_le_bytes());
        payload.extend_from_slice(&destination[2].to_le_bytes());
        payload.extend_from_slice(&destination[1].to_le_bytes());
        payload.extend_from_slice(&destination[0].to_le_bytes());
    } else {
        assert_eq!(destination[2..], source[2..]);
        payload.extend_from_slice(&source[1].to_le_bytes());
        payload.extend_from_slice(&source[0].to_le_bytes());
        payload.extend_from_slice(&source[3].to_le_bytes());
        payload.extend_from_slice(&source[2].to_le_bytes());
        payload.extend_from_slice(&destination[1].to_le_bytes());
        payload.extend_from_slice(&destination[0].to_le_bytes());
    }
    payload.extend_from_slice(dib);
    wmf_byte_record(if stretch { 0x0f43 } else { 0x0940 }, &payload)
}

#[test]
fn wmf_embedded_dib_transfers_admit_packed_24_bit_src_copy_variants() {
    for stretch in [false, true] {
        for height in [2, -2] {
            for image_size in [0, 24] {
                let record = wmf_dib_record(stretch, &wmf_dib_24(3, height, image_size));
                assert_eq!(
                    inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                        .unwrap()
                        .primitive_work,
                    6
                );
                let ordinary = recorded_frame_wmf(std::slice::from_ref(&record), [0, 0, 96, 48]);
                let admitted = inspect(&ordinary).unwrap();
                assert_eq!(
                    admitted.kind,
                    Kind::WmfRecordFrame {
                        bounds: [0, 0, 96, 48]
                    }
                );
                assert_eq!(admitted.primitive_work, 6);
            }
        }
    }

    let mut dib = wmf_dib_24(3, 2, 0);
    put32(&mut dib, 24, i32::MIN as u32);
    put32(&mut dib, 28, i32::MAX as u32);
    let record = wmf_dib_record(false, &dib);
    assert_eq!(inspect(&wmf(&[record], 96, 48)).unwrap().primitive_work, 6);

    for stretch in [false, true] {
        for coordinate in [i16::MIN, i16::MAX] {
            let mut record = wmf_dib_record(stretch, &wmf_dib_24(3, 2, 0));
            let (x, y) = if stretch { (26, 24) } else { (20, 18) };
            put16(&mut record, x, coordinate as u16);
            put16(&mut record, y, coordinate as u16);
            assert_eq!(inspect(&wmf(&[record], 96, 48)).unwrap().primitive_work, 6);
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
                assert_eq!(
                    inspect(&wmf(&[mirrored], 96, 48)).unwrap().primitive_work,
                    16
                );
            }
            let crop = wmf_dib_crop_record(true, &dib, [1, 1, 2, 2], [10, 10, 2, 2]);
            for (height, width) in [(2i16, 2i16), (2, -2), (-2, 2), (-2, -2)] {
                let mut mirrored = crop.clone();
                put16(&mut mirrored, 20, height as u16);
                put16(&mut mirrored, 22, width as u16);
                assert_eq!(
                    inspect(&wmf(&[mirrored], 96, 48)).unwrap().primitive_work,
                    16
                );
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
                    let placeable = inspect(&wmf(std::slice::from_ref(&record), 96, 48)).unwrap();
                    assert_eq!(
                        placeable.kind,
                        Kind::Wmf {
                            bounds: [0, 0, 96, 48],
                            inch: 96
                        }
                    );
                    assert_eq!(placeable.primitive_work, 16);
                    let ordinary = inspect(&recorded_frame_wmf(
                        std::slice::from_ref(&record),
                        [0, 0, 96, 48],
                    ))
                    .unwrap();
                    assert_eq!(
                        ordinary.kind,
                        Kind::WmfRecordFrame {
                            bounds: [0, 0, 96, 48]
                        }
                    );
                    assert_eq!(ordinary.primitive_work, 16);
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
            assert_eq!(inspect(&wmf(&[record], 96, 48)).unwrap().primitive_work, 16);
        }
    }
}

#[test]
fn wmf_dib_crops_reject_out_of_bounds_or_scaled_rectangles() {
    let dib = dib_crop_pattern(false, 0);
    for stretch in [false, true] {
        let base = wmf_dib_crop_record(stretch, &dib, [1, 1, 2, 2], [8, 10, 2, 2]);
        let mut invalid = Vec::new();

        let mut record = base.clone();
        put32(&mut record, 6, 0x0066_0046);
        invalid.push(record);

        let (source_x, source_y, source_width, source_height) = if stretch {
            (18, 16, 14, 12)
        } else {
            (12, 10, 16, 14)
        };
        for offset in [source_x, source_y] {
            for value in [-1i16, 3, i16::MIN, i16::MAX] {
                let mut record = base.clone();
                put16(&mut record, offset, value as u16);
                invalid.push(record);
            }
        }
        for offset in [source_width, source_height] {
            for value in [0i16, -1, 4, i16::MIN, i16::MAX] {
                let mut record = base.clone();
                put16(&mut record, offset, value as u16);
                invalid.push(record);
            }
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
            let mut record = base.clone();
            put16(&mut record, 10, 1);
            invalid.push(record);
            for (offset, values) in [
                (22usize, &[0i16, -1, 1, 3, 4, i16::MIN, i16::MAX][..]),
                (20usize, &[0i16, -1, 1, 3, 4, i16::MIN, i16::MAX][..]),
            ] {
                for value in values {
                    let mut record = base.clone();
                    put16(&mut record, offset, *value as u16);
                    invalid.push(record);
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

        for record in invalid {
            assert!(
                inspect(&wmf(&[record], 96, 48)).is_err(),
                "stretch={stretch}"
            );
        }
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
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&cropped), 1, 1))
                .unwrap()
                .primitive_work,
            32768
        );
        assert!(inspect(&wmf(&[cropped.clone(), cropped], 1, 1)).is_err());

        let repeated = wmf_dib_crop_record(
            stretch,
            &wmf_dib_24(200, 100, 0),
            [199, 99, 1, 1],
            [8, 10, 1, 1],
        );
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&repeated), 1, 1))
                .unwrap()
                .primitive_work,
            20000
        );
        assert!(inspect(&wmf(&[repeated.clone(), repeated], 1, 1)).is_err());

        let balanced = wmf_dib_crop_record(
            stretch,
            &wmf_dib_24(256, 8, 0),
            [255, 7, 1, 1],
            [8, 10, 1, 1],
        );
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&balanced), 128, 256))
                .unwrap()
                .primitive_work,
            2048
        );
        assert!(inspect(&wmf(&[balanced], 129, 256)).is_err());
    }
}

#[test]
fn wmf_embedded_dib_transfers_reject_noncanonical_formats_operations_and_sizes() {
    for stretch in [false, true] {
        let dib = wmf_dib_24(3, 2, 0);
        let base = wmf_dib_record(stretch, &dib);
        let dib_at = if stretch { 28 } else { 22 };
        let mut invalid = Vec::new();

        let mut record = base.clone();
        put32(&mut record, 6, 0x0066_0046);
        invalid.push(record);

        let mut record = base.clone();
        put16(&mut record, 4, if stretch { 0x0c43 } else { 0x0840 });
        invalid.push(record);

        let mut record = base.clone();
        let (source_y, source_x) = if stretch { (16, 18) } else { (10, 12) };
        put16(&mut record, source_y, 1);
        invalid.push(record);
        let mut record = base.clone();
        put16(&mut record, source_x, 1);
        invalid.push(record);

        let dimensions_at: &[usize] = if stretch {
            &[12, 14, 20, 22]
        } else {
            &[14, 16]
        };
        for offset in dimensions_at {
            for value in [0i16, -1, 4] {
                let mut record = base.clone();
                put16(&mut record, *offset, value as u16);
                invalid.push(record);
            }
        }
        if stretch {
            for (offset, value) in [(20usize, -3i16), (22, -2)] {
                let mut record = base.clone();
                put16(&mut record, offset, value as u16);
                invalid.push(record);
            }
        }

        if stretch {
            let mut record = base.clone();
            put16(&mut record, 10, 1);
            invalid.push(record);
        }

        for (offset, value) in [
            (0usize, 41u32),
            (4, 0),
            (4, (-1i32) as u32),
            (8, 0),
            (16, 1),
            (20, 25),
        ] {
            let mut record = base.clone();
            put32(&mut record, dib_at + offset, value);
            invalid.push(record);
        }
        for (offset, value) in [(12usize, 2u16), (14, 32)] {
            let mut record = base.clone();
            put16(&mut record, dib_at + offset, value);
            invalid.push(record);
        }
        for offset in [32usize, 36] {
            let mut record = base.clone();
            put32(&mut record, dib_at + offset, 1);
            invalid.push(record);
        }

        invalid.push(wmf_dib_record(stretch, &dib[..dib.len() - 2]));
        invalid.push(wmf_dib_record(stretch, &[dib.as_slice(), &[0, 0]].concat()));
        let mut packed = dib[..40].to_vec();
        for row in 0..2 {
            let start = 40 + row * 12;
            packed.extend_from_slice(&dib[start..start + 9]);
        }
        invalid.push(wmf_dib_record(stretch, &packed));

        for record in invalid {
            assert!(
                inspect(&wmf(&[record], 96, 48)).is_err(),
                "stretch={stretch}"
            );
        }
    }
}

#[test]
fn wmf_embedded_dib_transfers_count_pixels_against_aggregate_and_joint_limits() {
    let maximum = wmf_dib_record(false, &wmf_dib_24(256, 128, 0));
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    let over = wmf_dib_record(false, &wmf_dib_24(183, 180, 0));
    assert!(inspect(&wmf(&[over], 1, 1)).is_err());
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = wmf_dib_record(false, &wmf_dib_24(width, height, 0));
        assert!(inspect(&wmf(&[oversized], 1, 1)).is_err());
    }

    let repeated = wmf_dib_record(true, &wmf_dib_24(200, 100, 0));
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&repeated), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&wmf(&[repeated.clone(), repeated], 1, 1)).is_err());

    let balanced = wmf_dib_record(false, &wmf_dib_24(256, 8, 0));
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&balanced), 128, 256))
            .unwrap()
            .primitive_work,
        2048
    );
    assert!(inspect(&wmf(&[balanced], 129, 256)).is_err());
}

#[test]
fn ordinary_wmf_embedded_dib_transfers_require_a_stable_recorded_frame() {
    for stretch in [false, true] {
        let draw = wmf_dib_record(stretch, &wmf_dib_24(3, 2, 0));
        let unframed = wmf(std::slice::from_ref(&draw), 96, 48)[22..].to_vec();
        assert!(inspect(&unframed).is_err());

        let framed = recorded_frame_wmf(std::slice::from_ref(&draw), [0, 0, 96, 48]);
        assert_eq!(inspect(&framed).unwrap().primitive_work, 6);

        let moved = recorded_frame_wmf(
            &[draw.clone(), wmf_record(0x020b, &[1, 1]), draw],
            [0, 0, 96, 48],
        );
        assert!(inspect(&moved).is_err());
    }
}

#[cfg(windows)]
fn wmf_dib_test_pattern(top_down: bool, image_size: u32) -> Vec<u8> {
    let mut dib = wmf_dib_24(3, if top_down { -2 } else { 2 }, image_size);
    let top = [[255u8, 0, 0], [0, 255, 0], [0, 0, 255]];
    let bottom = [[255, 255, 0], [255, 0, 255], [0, 255, 255]];
    let rows = if top_down {
        [top, bottom]
    } else {
        [bottom, top]
    };
    for (row, colors) in rows.into_iter().enumerate() {
        for (column, rgb) in colors.into_iter().enumerate() {
            let offset = 40 + row * 12 + column * 3;
            dib[offset] = rgb[2];
            dib[offset + 1] = rgb[1];
            dib[offset + 2] = rgb[0];
        }
        dib[40 + row * 12 + 9..40 + row * 12 + 12].fill(0xa5);
    }
    dib
}

#[cfg(windows)]
#[test]
fn real_wmf_embedded_dib_transfers_render_exact_opaque_pixels() {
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
    for stretch in [false, true] {
        for top_down in [false, true] {
            for image_size in [0, 24] {
                let record = wmf_dib_record(stretch, &wmf_dib_test_pattern(top_down, image_size));
                let encoded = wmf(std::slice::from_ref(&record), 96, 48);
                let pixels = super::decode(&encoded).unwrap().to_rgba8();
                assert_eq!(pixels.dimensions(), (96, 48));
                for (x, y, color) in expected {
                    assert_eq!(
                        pixels.get_pixel(x, y).0,
                        color,
                        "stretch={stretch} top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
                let ordinary = recorded_frame_wmf(&[record], [0, 0, 96, 48]);
                assert_eq!(super::decode(&ordinary).unwrap().to_rgba8(), pixels);
            }
        }
    }

    for top_down in [false, true] {
        let dib = wmf_dib_test_pattern(top_down, 0);
        let mut record = wmf_dib_record(true, &dib);
        for (offset, value) in [(20usize, -2i16), (22, -3), (24, 10), (26, 10)] {
            put16(&mut record, offset, value as u16);
        }
        let pixels = super::decode(&wmf(&[record], 96, 48)).unwrap().to_rgba8();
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
    let pixels = super::decode(&clipped).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(8, 10).0, [255, 0, 0, 255]);
    for point in [(7, 10), (8, 9), (9, 10), (8, 11)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }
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
                let pixels = super::decode(&encoded).unwrap().to_rgba8();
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
                for point in [(7, 10), (10, 10), (8, 9), (8, 12)] {
                    assert_eq!(
                        pixels.get_pixel(point.0, point.1).0,
                        [0, 0, 0, 0],
                        "stretch={stretch} top_down={top_down} image_size={image_size} at {point:?}"
                    );
                }
                let ordinary = recorded_frame_wmf(&[record], [0, 0, 96, 48]);
                assert_eq!(super::decode(&ordinary).unwrap().to_rgba8(), pixels);

                let record = wmf_dib_crop_record(stretch, &dib, [0, 2, 3, 1], [8, 10, 3, 1]);
                let pixels = super::decode(&wmf(&[record], 96, 48)).unwrap().to_rgba8();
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
        let pixels = super::decode(&wmf(&[record], 96, 48)).unwrap().to_rgba8();
        for y in 0..2usize {
            for x in 0..2usize {
                assert_eq!(
                    pixels.get_pixel(10 - x as u32, 10 - y as u32).0,
                    dib_crop_color(x + 1, y + 1),
                    "mirrored crop top_down={top_down} at ({x}, {y})"
                );
            }
        }
        for point in [(11, 10), (8, 10), (10, 11), (10, 8)] {
            assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
        }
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
    let pixels = super::decode(&clipped).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(8, 10).0, dib_crop_color(1, 1));
    for point in [(7, 10), (8, 9), (9, 10), (8, 11), (9, 11)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }
}

fn emf_dib_bmi_len(dib: &[u8]) -> usize {
    assert!(dib.len() >= 40);
    let bits = u16::from_le_bytes(dib[14..16].try_into().unwrap());
    match bits {
        1 => 40 + 8,
        4 => 40 + 64,
        8 => 40 + 1024,
        16 | 24 | 32 => 40,
        _ => 40,
    }
}

fn emf_destination_axis(origin: i32, extent: i32) -> (i32, i32) {
    if extent < 0 {
        (origin + extent + 1, origin)
    } else {
        (origin, origin + extent - 1)
    }
}

fn emf_destination_bounds(
    destination_x: i32,
    destination_y: i32,
    destination_width: i32,
    destination_height: i32,
) -> [i32; 4] {
    let (left, right) = emf_destination_axis(destination_x, destination_width);
    let (top, bottom) = emf_destination_axis(destination_y, destination_height);
    [left, top, right, bottom]
}

fn emf_bitmap_dib_invalid_records(dib: &[u8], header_offset: usize, base: Vec<u8>) -> Vec<Vec<u8>> {
    let cb_bmi = emf_dib_bmi_len(dib);
    let palette_bytes = cb_bmi - 40;
    let pixel_bytes = dib.len() - cb_bmi;
    let mut invalid = Vec::new();

    for (offset, value) in [
        (80usize, 1u32),
        (88, cb_bmi as u32 - 1),
        (88, cb_bmi as u32 + 4),
        (92, (header_offset + cb_bmi - 4) as u32),
        (92, (header_offset + cb_bmi + 4) as u32),
        (96, pixel_bytes as u32 - 1),
        (96, pixel_bytes as u32 + 1),
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }

    let insert_at = header_offset + cb_bmi;
    let mut extra_palette = base[..insert_at].to_vec();
    extra_palette.extend_from_slice(&[0, 0, 0, 0]);
    extra_palette.extend_from_slice(&base[insert_at..]);
    let length = extra_palette.len() as u32;
    put32(&mut extra_palette, 4, length);
    put32(&mut extra_palette, 88, cb_bmi as u32 + 4);
    put32(&mut extra_palette, 92, (header_offset + cb_bmi + 4) as u32);
    invalid.push(extra_palette);

    for (offset, value) in [
        (header_offset + 20, 1u32),
        (header_offset + 32, 1),
        (header_offset + 36, 1),
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(header_offset + 12, 2u16), (header_offset + 16, 1)] {
        let mut record = base.clone();
        put16(&mut record, offset, value);
        invalid.push(record);
    }

    if palette_bytes > 0 {
        let mut record = base.clone();
        put32(&mut record, header_offset + 40, 0x0100_0000);
        invalid.push(record);

        let mut missing_palette = base;
        missing_palette
            .drain(insert_at - 4..insert_at)
            .for_each(drop);
        let length = missing_palette.len() as u32;
        put32(&mut missing_palette, 4, length);
        invalid.push(missing_palette);
    }

    invalid
}

fn emf_stretchdibits_record(dib: &[u8]) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    assert!(width > 0 && height > 0);
    emf_stretchdibits_crop_record(dib, 0, 0, width, height, 8, 10, width, height)
}

#[allow(clippy::too_many_arguments)]
fn emf_stretchdibits_crop_record(
    dib: &[u8],
    source_x: i32,
    source_y: i32,
    source_width: i32,
    source_height: i32,
    destination_x: i32,
    destination_y: i32,
    destination_width: i32,
    destination_height: i32,
) -> Vec<u8> {
    let cb_bmi = emf_dib_bmi_len(dib);
    assert!(dib.len() >= cb_bmi);
    let [left, top, right, bottom] = emf_destination_bounds(
        destination_x,
        destination_y,
        destination_width,
        destination_height,
    );
    let values = [
        81i32,
        0,
        left,
        top,
        right,
        bottom,
        destination_x,
        destination_y,
        source_x,
        source_y,
        source_width,
        source_height,
        80,
        cb_bmi as i32,
        (80 + cb_bmi) as i32,
        (dib.len() - cb_bmi) as i32,
        0,
        0x00cc_0020,
        destination_width,
        destination_height,
    ];
    let mut record = Vec::with_capacity(80 + dib.len());
    for value in values {
        record.extend_from_slice(&value.to_le_bytes());
    }
    record[4..8].copy_from_slice(&((80 + dib.len()) as u32).to_le_bytes());
    record.extend_from_slice(dib);
    record
}

#[test]
fn emf_stretchdibits_admit_packed_24_bit_src_copy_variants() {
    for height in [2, -2] {
        for image_size in [0, 24] {
            let record = emf_stretchdibits_record(&wmf_dib_24(3, height, image_size));
            let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
            assert_eq!(admitted.kind, Kind::Emf);
            assert_eq!(admitted.primitive_work, 6);
        }
    }

    let mut dib = wmf_dib_24(3, 2, 0);
    put32(&mut dib, 24, i32::MIN as u32);
    put32(&mut dib, 28, i32::MAX as u32);
    let record = emf_stretchdibits_record(&dib);
    assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 6);

    let mut record = emf_stretchdibits_record(&wmf_dib_24(3, 2, 0));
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
    assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 6);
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
                        let admitted =
                            inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                        assert_eq!(admitted.kind, Kind::Emf);
                        assert_eq!(admitted.primitive_work, 16);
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
            let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
            assert_eq!(admitted.kind, Kind::Emf);
            assert_eq!(admitted.primitive_work, 16);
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
                let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                assert_eq!(admitted.kind, Kind::Emf);
                assert_eq!(admitted.primitive_work, 16);
            }
        }
    }
}

#[test]
fn emf_stretchdibits_reject_monochrome_and_16_bit_sources() {
    for top_down in [false, true] {
        let (_, mono) = indexed_pattern_fixture(1, 4, top_down, 0, false);
        let record = emf_stretchdibits_crop_record(&mono, 1, 1, 2, 2, 8, 10, 2, 2);
        assert!(inspect(&emf(&[record], 97, 49)).is_err());

        let signed_height = if top_down { -4 } else { 4 };
        let dib = wmf_dib_direct(4, signed_height, 16, 0);
        let record = emf_stretchdibits_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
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

        for (offset, value) in [
            (52usize, 40u32),
            (52, cb_bmi as u32 + 4),
            (56, 80u32 + cb_bmi as u32 - 4),
            (56, 80u32 + cb_bmi as u32 + 4),
            (60, pixel_bytes as u32 - 1),
            (60, pixel_bytes as u32 + 1),
            (64, 1),
        ] {
            let mut record = base.clone();
            put32(&mut record, offset, value);
            invalid.push(record);
        }

        let insert_at = 80 + cb_bmi;
        let mut extra_palette = base[..insert_at].to_vec();
        extra_palette.extend_from_slice(&[0, 0, 0, 0]);
        extra_palette.extend_from_slice(&base[insert_at..]);
        let length = extra_palette.len() as u32;
        put32(&mut extra_palette, 4, length);
        put32(&mut extra_palette, 52, cb_bmi as u32 + 4);
        put32(&mut extra_palette, 56, 80u32 + cb_bmi as u32 + 4);
        invalid.push(extra_palette);

        let mut record = base.clone();
        put32(&mut record, 80 + 40, 0x0100_0000);
        invalid.push(record);

        for (offset, value) in [(20usize, 1u32), (32, 1), (36, 1)] {
            let mut record = base.clone();
            put32(&mut record, 80 + offset, value);
            invalid.push(record);
        }
        for (offset, value) in [(12usize, 2u16), (16, 1)] {
            let mut record = base.clone();
            put16(&mut record, 80 + offset, value);
            invalid.push(record);
        }

        let missing = 80 + cb_bmi - 4;
        let mut missing_palette = base.clone();
        missing_palette.drain(missing..missing + 4).for_each(drop);
        let length = missing_palette.len() as u32;
        put32(&mut missing_palette, 4, length);
        invalid.push(missing_palette);
    }

    let direct = wmf_dib_direct(4, 4, 32, 0);
    let base = emf_stretchdibits_crop_record(&direct, 1, 1, 2, 2, 8, 10, 2, 2);
    for (offset, value) in [
        (52usize, 44u32),
        (56, 124),
        (60, 63),
        (80 + 16, 1),
        (80 + 32, 1),
        (80 + 36, 1),
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
}

#[test]
fn emf_stretchdibits_reject_noncanonical_layouts_operations_and_sizes() {
    let dib = wmf_dib_24(3, 2, 0);
    let base = emf_stretchdibits_record(&dib);
    let mut invalid = Vec::new();

    for offset in [8usize, 12, 16, 20] {
        for value in [-1_000_001i32, 1_000_001] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for offset in [24usize, 28] {
        for value in [-1_000_001i32, 1_000_001] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for offset in [32usize, 36] {
        let mut record = base.clone();
        put32(&mut record, offset, 1);
        invalid.push(record);
    }
    for (offset, value) in [
        (48usize, 84u32),
        (48, 79),
        (52, 44),
        (56, 124),
        (56, 116),
        (60, 25),
        (64, 1),
        (68, 0x0066_0046),
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }
    for offset in [40usize, 44, 72, 76] {
        for value in [0i32, -1, 4] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }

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
        let mut record = base.clone();
        put32(&mut record, 80 + offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(12usize, 2u16), (14, 2), (14, 12), (14, 48)] {
        let mut record = base.clone();
        put16(&mut record, 80 + offset, value);
        invalid.push(record);
    }

    let mut truncated = base[..116].to_vec();
    put32(&mut truncated, 4, 116);
    invalid.push(truncated);
    let mut truncated = emf_stretchdibits_record(&dib[..dib.len() - 4]);
    put32(&mut truncated, 60, 24);
    invalid.push(truncated);
    let mut trailing = emf_stretchdibits_record(&[dib.as_slice(), &[0, 0, 0, 0]].concat());
    put32(&mut trailing, 60, 24);
    invalid.push(trailing);
    let mut packed = dib[..40].to_vec();
    for row in 0..2 {
        let start = 40 + row * 12;
        packed.extend_from_slice(&dib[start..start + 9]);
    }
    packed.extend_from_slice(&[0, 0]);
    invalid.push(emf_stretchdibits_record(&packed));

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
    assert!(inspect(&emf(
        &[
            path_record(59),
            emf_stretchdibits_record(&dib),
            path_record(60),
        ],
        97,
        49
    ))
    .is_err());
}

#[test]
fn emf_stretchdibits_count_pixels_against_aggregate_and_joint_limits() {
    let maximum = emf_stretchdibits_record(&wmf_dib_24(256, 128, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    let over = emf_stretchdibits_record(&wmf_dib_24(183, 180, 0));
    assert!(inspect(&emf(&[over], 1, 1)).is_err());
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = emf_stretchdibits_record(&wmf_dib_24(width, height, 0));
        assert!(inspect(&emf(&[oversized], 1, 1)).is_err());
    }

    let repeated = emf_stretchdibits_record(&wmf_dib_24(200, 100, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&repeated), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&emf(&[repeated.clone(), repeated], 1, 1)).is_err());

    let balanced = emf_stretchdibits_record(&wmf_dib_24(256, 8, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&balanced), 128, 256))
            .unwrap()
            .primitive_work,
        2048
    );
    assert!(inspect(&emf(&[balanced], 129, 256)).is_err());

    for bits in [4u16, 8] {
        let palette = indexed_pattern_palette(bits);
        let dib = indexed_pattern_dib(256, 128, bits, &palette, 0, 0);
        let cropped = emf_stretchdibits_crop_record(&dib, 255, 127, 1, 1, 8, 10, 1, 1);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&cropped), 1, 1))
                .unwrap()
                .primitive_work,
            32768
        );
        assert!(inspect(&emf(&[cropped.clone(), cropped], 1, 1)).is_err());
    }

    let direct = wmf_dib_direct(256, 128, 32, 0);
    let cropped = emf_stretchdibits_crop_record(&direct, 255, 127, 1, 1, 8, 10, 1, 1);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&cropped), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    assert!(inspect(&emf(&[cropped.clone(), cropped], 1, 1)).is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_stretchdibits_render_exact_opaque_pixels() {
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
            let record = emf_stretchdibits_record(&wmf_dib_test_pattern(top_down, image_size));
            let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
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

    let record = emf_stretchdibits_record(&wmf_dib_test_pattern(false, 0));
    let clipped = emf(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    let pixels = super::decode(&clipped).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(8, 10).0, [255, 0, 0, 255]);
    for point in [(7, 10), (8, 9), (9, 10), (8, 11)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }
}

fn emf_setdibits_record(dib: &[u8]) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    assert!(width > 0 && height > 0);
    emf_setdibits_crop_record(dib, 0, width, height, 8, 10)
}

fn emf_setdibits_crop_record(
    dib: &[u8],
    source_x: i32,
    width: i32,
    height: i32,
    destination_x: i32,
    destination_y: i32,
) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let bits = u16::from_le_bytes(dib[14..16].try_into().unwrap());
    let palette_bytes = match bits {
        1 => 8,
        4 => 64,
        8 => 1024,
        16 | 24 | 32 => 0,
        _ => 0,
    };
    let cb_bmi = 40 + palette_bytes;
    assert!(dib.len() >= cb_bmi);
    let values = [
        80i32,
        0,
        destination_x,
        destination_y,
        destination_x + width - 1,
        destination_y + height - 1,
        destination_x,
        destination_y,
        source_x,
        0,
        width,
        height,
        76,
        cb_bmi as i32,
        (76 + cb_bmi) as i32,
        (dib.len() - cb_bmi) as i32,
        0,
        0,
        height,
    ];
    let mut record = Vec::with_capacity(76 + dib.len());
    for value in values {
        record.extend_from_slice(&value.to_le_bytes());
    }
    record[4..8].copy_from_slice(&((76 + dib.len()) as u32).to_le_bytes());
    record.extend_from_slice(dib);
    record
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
    assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 16);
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
    assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 6);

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
    assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 6);
}

#[test]
fn emf_setdibits_reject_partial_noncanonical_and_oversized_sources() {
    let dib = wmf_dib_24(3, 2, 0);
    let base = emf_setdibits_record(&dib);
    let mut invalid = Vec::new();

    for offset in [8usize, 12, 16, 20] {
        for value in [-1_000_001i32, 1_000_001] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for offset in [24usize, 28] {
        for value in [-1_000_001i32, 1_000_001] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for offset in [32usize, 36] {
        let mut record = base.clone();
        put32(&mut record, offset, 1);
        invalid.push(record);
    }
    for offset in [40usize, 44] {
        for value in [0i32, -1, 4] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for (offset, value) in [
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
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }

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
        let mut record = base.clone();
        put32(&mut record, 76 + offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(12usize, 2u16), (14, 2), (14, 12), (14, 48)] {
        let mut record = base.clone();
        put16(&mut record, 76 + offset, value);
        invalid.push(record);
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

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
    assert!(inspect(&emf(
        &[path_record(59), emf_setdibits_record(&dib), path_record(60),],
        97,
        49
    ))
    .is_err());
}

#[test]
fn emf_setdibits_reject_out_of_bounds_or_mismatched_scan_bands() {
    let dib = dib_crop_pattern(false, 0);
    let base = emf_setdibits_crop_record(&dib, 1, 2, 2, 8, 10);
    let mut invalid = Vec::new();

    for (offset, value) in [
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
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value as u32);
        invalid.push(record);
    }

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

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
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

        for (offset, value) in [
            (52usize, 40u32),
            (52, cb_bmi as u32 + 4),
            (56, 76u32 + cb_bmi as u32 - 4),
            (56, 76u32 + cb_bmi as u32 + 4),
            (60, 15),
            (60, 17),
            (64, 1),
        ] {
            let mut record = base.clone();
            put32(&mut record, offset, value);
            invalid.push(record);
        }

        let insert_at = 76 + cb_bmi;
        let mut extra_palette = base[..insert_at].to_vec();
        extra_palette.extend_from_slice(&[0, 0, 0, 0]);
        extra_palette.extend_from_slice(&base[insert_at..]);
        let length = extra_palette.len() as u32;
        put32(&mut extra_palette, 4, length);
        put32(&mut extra_palette, 52, cb_bmi as u32 + 4);
        put32(&mut extra_palette, 56, 76u32 + cb_bmi as u32 + 4);
        invalid.push(extra_palette);

        let mut record = base.clone();
        put32(&mut record, 76 + 40, 0x0100_0000);
        invalid.push(record);

        for (offset, value) in [(32usize, 1u32), (36, 1), (20, 1)] {
            let mut record = base.clone();
            put32(&mut record, 76 + offset, value);
            invalid.push(record);
        }

        let mut missing_palette = dib[..40 + palette_bytes - 4].to_vec();
        missing_palette.extend_from_slice(&dib[40 + palette_bytes..]);
        invalid.push(emf_setdibits_crop_record(&missing_palette, 1, 2, 2, 8, 10));
    }

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
}

#[test]
fn emf_setdibits_count_pixels_against_aggregate_and_joint_limits() {
    let maximum = emf_setdibits_record(&wmf_dib_24(256, 128, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    let over = emf_setdibits_record(&wmf_dib_24(183, 180, 0));
    assert!(inspect(&emf(&[over], 1, 1)).is_err());
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = emf_setdibits_record(&wmf_dib_24(width, height, 0));
        assert!(inspect(&emf(&[oversized], 1, 1)).is_err());
    }

    let repeated = emf_setdibits_record(&wmf_dib_24(200, 100, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&repeated), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&emf(&[repeated.clone(), repeated], 1, 1)).is_err());

    let balanced = emf_setdibits_record(&wmf_dib_24(256, 8, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&balanced), 128, 256))
            .unwrap()
            .primitive_work,
        2048
    );
    assert!(inspect(&emf(&[balanced], 129, 256)).is_err());
}

#[test]
fn emf_setdibits_cropping_keeps_full_dib_work_and_limits() {
    let cropped = emf_setdibits_crop_record(&wmf_dib_24(256, 128, 0), 255, 1, 1, 8, 10);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&cropped), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    assert!(inspect(&emf(&[cropped.clone(), cropped], 1, 1)).is_err());

    let oversized = emf_setdibits_crop_record(&wmf_dib_24(4097, 1, 0), 4096, 1, 1, 8, 10);
    assert!(inspect(&emf(&[oversized], 1, 1)).is_err());

    let repeated = emf_setdibits_crop_record(&wmf_dib_24(200, 100, 0), 199, 1, 1, 8, 10);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&repeated), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&emf(&[repeated.clone(), repeated], 1, 1)).is_err());

    let balanced = emf_setdibits_crop_record(&wmf_dib_24(256, 8, 0), 255, 1, 1, 8, 10);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&balanced), 128, 256))
            .unwrap()
            .primitive_work,
        2048
    );
    assert!(inspect(&emf(&[balanced], 129, 256)).is_err());

    for bits in [1u16, 4, 8] {
        let palette = indexed_pattern_palette(bits);
        let dib = indexed_pattern_dib(256, 128, bits, &palette, 0, 0);
        let cropped = emf_setdibits_crop_record(&dib, 255, 1, 1, 8, 10);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&cropped), 1, 1))
                .unwrap()
                .primitive_work,
            32768
        );
        assert!(inspect(&emf(&[cropped.clone(), cropped], 1, 1)).is_err());
    }
    for bits in [16u16, 32] {
        let dib = wmf_dib_direct(256, 128, bits, 0);
        let cropped = emf_setdibits_crop_record(&dib, 255, 1, 1, 8, 10);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&cropped), 1, 1))
                .unwrap()
                .primitive_work,
            32768
        );
        assert!(inspect(&emf(&[cropped.clone(), cropped], 1, 1)).is_err());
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
            let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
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
    let pixels = super::decode(&clipped).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(8, 10).0, [255, 0, 0, 255]);
    for point in [(7, 10), (8, 9), (9, 10), (8, 11)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }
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
                    let pixels = super::decode(&emf(std::slice::from_ref(&record), 97, 49))
                        .unwrap()
                        .to_rgba8();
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
                    for point in [
                        (7, 10),
                        (8 + width as u32, 10),
                        (8, 9),
                        (8, 10 + height as u32),
                    ] {
                        assert_eq!(
                            pixels.get_pixel(point.0, point.1).0,
                            [0, 0, 0, 0],
                            "top_down={top_down} image_size={image_size} height={height} source_x={source_x} width={width} at {point:?}"
                        );
                    }
                }
            }
        }
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_setdibits_crop_record(&dib, 1, 2, 2, 8, 10);
    let clipped = emf(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    let pixels = super::decode(&clipped).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(8, 10).0, dib_crop_color(1, 2));
    for point in [(7, 10), (8, 9), (9, 10), (8, 11)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }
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
                    let pixels = super::decode(&emf(std::slice::from_ref(&record), 97, 49))
                        .unwrap()
                        .to_rgba8();
                    assert_eq!(pixels.dimensions(), (98, 50));
                    let source_y = if top_down { 0 } else { 2 };
                    assert_wmf_indexed_dib_pixels(
                        &pixels, &palette, bits, 1, source_y, 2, 2, 8, 10,
                    );
                    for point in [(7, 10), (10, 10), (8, 9), (8, 12)] {
                        assert_eq!(
                            pixels.get_pixel(point.0, point.1).0,
                            [0, 0, 0, 0],
                            "bits={bits} top_down={top_down} full_palette={full_palette} image_size={image_size} at {point:?}"
                        );
                    }
                }
            }

            let (palette, dib) = indexed_pattern_fixture(bits, 4, top_down, 0, false);
            for (source_x, width, height) in [(0, 4, 1), (1, 3, 3), (3, 1, 4)] {
                let record = emf_setdibits_crop_record(&dib, source_x, width, height, 8, 10);
                let pixels = super::decode(&emf(std::slice::from_ref(&record), 97, 49))
                    .unwrap()
                    .to_rgba8();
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
                for point in [
                    (7, 10),
                    (8 + width as u32, 10),
                    (8, 9),
                    (8, 10 + height as u32),
                ] {
                    assert_eq!(
                        pixels.get_pixel(point.0, point.1).0,
                        [0, 0, 0, 0],
                        "bits={bits} top_down={top_down} source_x={source_x} width={width} height={height} at {point:?}"
                    );
                }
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
                    let pixels = super::decode(&emf(std::slice::from_ref(&record), 97, 49))
                        .unwrap()
                        .to_rgba8();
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
                    for point in [
                        (7, 10),
                        (8 + width as u32, 10),
                        (8, 9),
                        (8, 10 + height as u32),
                    ] {
                        assert_eq!(
                            pixels.get_pixel(point.0, point.1).0,
                            [0, 0, 0, 0],
                            "bits={bits} top_down={top_down} height={height} source_x={source_x} width={width} at {point:?}"
                        );
                    }
                }
            }
        }
    }
}

fn emf_bitblt_record(dib: &[u8]) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    assert!(width > 0 && height > 0);
    emf_bitblt_crop_record(dib, 0, 0, width, height, 8, 10)
}

fn emf_bitblt_crop_record(
    dib: &[u8],
    source_x: i32,
    source_y: i32,
    width: i32,
    height: i32,
    destination_x: i32,
    destination_y: i32,
) -> Vec<u8> {
    let cb_bmi = emf_dib_bmi_len(dib);
    assert!(dib.len() >= cb_bmi);
    let values = [
        76i32,
        0,
        destination_x,
        destination_y,
        destination_x + width - 1,
        destination_y + height - 1,
        destination_x,
        destination_y,
        width,
        height,
        0x00cc_0020,
        source_x,
        source_y,
        0x3f80_0000,
        0,
        0,
        0x3f80_0000,
        0,
        0,
        0x00ff_ffff,
        0,
        100,
        cb_bmi as i32,
        (100 + cb_bmi) as i32,
        (dib.len() - cb_bmi) as i32,
    ];
    let mut record = Vec::with_capacity(100 + dib.len());
    for value in values {
        record.extend_from_slice(&value.to_le_bytes());
    }
    record[4..8].copy_from_slice(&((100 + dib.len()) as u32).to_le_bytes());
    record.extend_from_slice(dib);
    record
}

#[test]
fn emf_bitblt_admit_identity_24_bit_src_copy_transfers() {
    for height in [2, -2] {
        for image_size in [0, 24] {
            let record = emf_bitblt_record(&wmf_dib_24(3, height, image_size));
            let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
            assert_eq!(admitted.kind, Kind::Emf);
            assert_eq!(admitted.primitive_work, 6);
        }
    }

    let mut dib = wmf_dib_24(3, 2, 0);
    put32(&mut dib, 24, i32::MIN as u32);
    put32(&mut dib, 28, i32::MAX as u32);
    let record = emf_bitblt_record(&dib);
    assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 6);

    for (offset, value) in [
        (8usize, 999_997u32),
        (12, 999_998),
        (16, 999_999),
        (20, 999_999),
        (24, 999_997),
        (28, 999_998),
        (76, 0x0012_3456),
    ] {
        let mut record = emf_bitblt_record(&wmf_dib_24(3, 2, 0));
        put32(&mut record, offset, value);
        assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 6);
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
                    let bitblt = emf_bitblt_crop_record(&dib, 1, 0, 2, 4, 8, 10);
                    assert_eq!(
                        inspect(&emf(std::slice::from_ref(&bitblt), 97, 49))
                            .unwrap()
                            .primitive_work,
                        16
                    );
                    let stretchblt = emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
                    assert_eq!(
                        inspect(&emf(std::slice::from_ref(&stretchblt), 97, 49))
                            .unwrap()
                            .primitive_work,
                        16
                    );
                    if !top_down {
                        let row = emf_stretchblt_crop_record(&dib, 0, 2, 3, 1, 8, 10, 3, 1);
                        assert_eq!(
                            inspect(&emf(std::slice::from_ref(&row), 97, 49))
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
        let signed_height = if top_down { -4 } else { 4 };
        let mut direct = wmf_dib_direct(4, signed_height, 32, 0);
        for row in 0..4 {
            for x in 0..4 {
                direct[40 + row * 16 + x * 4 + 3] = 0x80;
            }
        }
        for image_size in [0, 64] {
            put32(&mut direct, 20, image_size);
            let bitblt = emf_bitblt_crop_record(&direct, 1, 0, 2, 4, 8, 10);
            assert_eq!(
                inspect(&emf(std::slice::from_ref(&bitblt), 97, 49))
                    .unwrap()
                    .primitive_work,
                16
            );
            let stretchblt = emf_stretchblt_crop_record(&direct, 1, 1, 2, 2, 8, 10, 2, 2);
            assert_eq!(
                inspect(&emf(std::slice::from_ref(&stretchblt), 97, 49))
                    .unwrap()
                    .primitive_work,
                16
            );
        }
    }
}

#[test]
fn emf_bitblt_and_stretchblt_reject_monochrome_and_16_bit_sources() {
    for top_down in [false, true] {
        let (_, mono) = indexed_pattern_fixture(1, 4, top_down, 0, false);
        let bitblt = emf_bitblt_crop_record(&mono, 1, 0, 2, 4, 8, 10);
        let stretchblt = emf_stretchblt_crop_record(&mono, 1, 1, 2, 2, 8, 10, 2, 2);
        assert!(inspect(&emf(&[bitblt], 97, 49)).is_err());
        assert!(inspect(&emf(&[stretchblt], 97, 49)).is_err());

        let signed_height = if top_down { -4 } else { 4 };
        let direct = wmf_dib_direct(4, signed_height, 16, 0);
        let bitblt = emf_bitblt_crop_record(&direct, 1, 0, 2, 4, 8, 10);
        let stretchblt = emf_stretchblt_crop_record(&direct, 1, 1, 2, 2, 8, 10, 2, 2);
        assert!(inspect(&emf(&[bitblt], 97, 49)).is_err());
        assert!(inspect(&emf(&[stretchblt], 97, 49)).is_err());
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

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
}

#[test]
fn emf_bitblt_reject_nonidentity_operations_transforms_and_sizes() {
    let dib = wmf_dib_24(3, 2, 0);
    let base = emf_bitblt_record(&dib);
    let mut invalid = Vec::new();

    for offset in [8usize, 12, 16, 20] {
        for value in [-1_000_001i32, 1_000_001] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for offset in [24usize, 28] {
        for value in [-1_000_001i32, 1_000_001] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for offset in [32usize, 36] {
        for value in [0i32, -1, 4] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for (offset, value) in [
        (40usize, 0x0066_0046u32),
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
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }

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
        let mut record = base.clone();
        put32(&mut record, 100 + offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(12usize, 2u16), (14, 2), (14, 12), (14, 48)] {
        let mut record = base.clone();
        put16(&mut record, 100 + offset, value);
        invalid.push(record);
    }

    let mut truncated = base[..136].to_vec();
    put32(&mut truncated, 4, 136);
    invalid.push(truncated);
    let mut truncated = emf_bitblt_record(&dib[..dib.len() - 4]);
    put32(&mut truncated, 96, 24);
    invalid.push(truncated);
    let mut trailing = emf_bitblt_record(&[dib.as_slice(), &[0, 0, 0, 0]].concat());
    put32(&mut trailing, 96, 24);
    invalid.push(trailing);
    let mut packed = dib[..40].to_vec();
    for row in 0..2 {
        let start = 40 + row * 12;
        packed.extend_from_slice(&dib[start..start + 9]);
    }
    packed.extend_from_slice(&[0, 0]);
    invalid.push(emf_bitblt_record(&packed));

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
    assert!(inspect(&emf(
        &[path_record(59), emf_bitblt_record(&dib), path_record(60)],
        97,
        49
    ))
    .is_err());
}

#[test]
fn emf_bitblt_count_pixels_against_aggregate_and_joint_limits() {
    let maximum = emf_bitblt_record(&wmf_dib_24(256, 128, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    let over = emf_bitblt_record(&wmf_dib_24(183, 180, 0));
    assert!(inspect(&emf(&[over], 1, 1)).is_err());
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = emf_bitblt_record(&wmf_dib_24(width, height, 0));
        assert!(inspect(&emf(&[oversized], 1, 1)).is_err());
    }

    let repeated = emf_bitblt_record(&wmf_dib_24(200, 100, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&repeated), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&emf(&[repeated.clone(), repeated], 1, 1)).is_err());

    let balanced = emf_bitblt_record(&wmf_dib_24(256, 8, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&balanced), 128, 256))
            .unwrap()
            .primitive_work,
        2048
    );
    assert!(inspect(&emf(&[balanced], 129, 256)).is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_bitblt_render_exact_opaque_pixels() {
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
            let record = emf_bitblt_record(&wmf_dib_test_pattern(top_down, image_size));
            let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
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

    let record = emf_bitblt_record(&wmf_dib_test_pattern(false, 0));
    let clipped = emf(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    let pixels = super::decode(&clipped).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(8, 10).0, [255, 0, 0, 255]);
    for point in [(7, 10), (8, 9), (9, 10), (8, 11)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }
}

fn dib_crop_pattern(top_down: bool, image_size: u32) -> Vec<u8> {
    let mut dib = wmf_dib_24(4, if top_down { -4 } else { 4 }, image_size);
    for row in 0..4usize {
        let y = if top_down { row } else { 3 - row };
        for column in 0..4usize {
            let color = dib_crop_color(column, y);
            let offset = 40 + row * 12 + column * 3;
            dib[offset] = color[2];
            dib[offset + 1] = color[1];
            dib[offset + 2] = color[0];
        }
    }
    dib
}

fn dib_crop_color(x: usize, y: usize) -> [u8; 4] {
    [
        (30 + y * 50) as u8,
        (40 + x * 40) as u8,
        (200 - (x + y) * 10) as u8,
        255,
    ]
}

#[cfg(windows)]
fn assert_emf_mirrored_pixels(
    pixels: &image::RgbaImage,
    source: [usize; 4],
    destination: [i32; 2],
    mirror: [bool; 2],
    color: impl Fn(usize, usize) -> [u8; 4],
) {
    let [source_x, source_y, width, height] = source;
    let [destination_x, destination_y] = destination;
    for y in destination_y - 3..=destination_y + 3 {
        for x in destination_x - 3..=destination_x + 3 {
            let dx = if mirror[0] {
                destination_x - x
            } else {
                x - destination_x
            };
            let dy = if mirror[1] {
                destination_y - y
            } else {
                y - destination_y
            };
            let expected = if (0..width as i32).contains(&dx) && (0..height as i32).contains(&dy) {
                color(source_x + dx as usize, source_y + dy as usize)
            } else {
                [0, 0, 0, 0]
            };
            assert_eq!(
                pixels.get_pixel(x as u32, y as u32).0,
                expected,
                "source={source:?} destination={destination:?} mirror={mirror:?} at ({x}, {y})"
            );
        }
    }
}

#[test]
fn emf_stretchdibits_admit_bounded_1_to_1_source_crops() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            for (x, y, width, height) in [
                (0, 0, 4, 4),
                (1, 1, 2, 2),
                (0, 1, 1, 3),
                (0, 2, 4, 2),
                (3, 3, 1, 1),
            ] {
                let record =
                    emf_stretchdibits_crop_record(&dib, x, y, width, height, 8, 10, width, height);
                let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                assert_eq!(admitted.kind, Kind::Emf);
                assert_eq!(admitted.primitive_work, 16);
            }
            if !top_down {
                let record = emf_stretchdibits_crop_record(&dib, 1, 0, 3, 1, 8, 10, 3, 1);
                let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                assert_eq!(admitted.kind, Kind::Emf);
                assert_eq!(admitted.primitive_work, 16);
            }
        }
    }

    for top_down in [false, true] {
        let dib = wmf_dib_24(4, if top_down { -8 } else { 8 }, 0);
        for y in 0..8i32 {
            for height in 1..=8 - y {
                let record = emf_stretchdibits_crop_record(&dib, 0, y, 4, height, 8, 10, 4, height);
                let file = emf(&[record], 97, 49);
                if !top_down || y > 0 || height == 8 {
                    assert_eq!(
                        inspect(&file).unwrap().primitive_work,
                        32,
                        "top_down={top_down} y={y} height={height}"
                    );
                } else {
                    assert!(
                        inspect(&file).is_err(),
                        "top_down={top_down} y={y} height={height}"
                    );
                }
            }
        }
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_stretchdibits_crop_record(&dib, 3, 2, 1, 2, -1_000_000, 999_999, 1, 2);
    assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 16);
}

#[test]
fn emf_stretchdibits_admit_signed_destination_mirrors() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            for (x, y, width, height) in [(0, 0, 4, 4), (1, 1, 2, 2)] {
                for [mirror_x, mirror_y] in
                    [[false, false], [true, false], [false, true], [true, true]]
                {
                    let record = emf_stretchdibits_crop_record(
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
                    let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                    assert_eq!(admitted.kind, Kind::Emf);
                    assert_eq!(admitted.primitive_work, 16);
                }
            }
        }
    }

    for bits in [4u16, 8] {
        for top_down in [false, true] {
            let (_, dib) = indexed_pattern_fixture(bits, 4, top_down, 0, false);
            for (x, y, width, height) in [(0, 0, 4, 4), (1, 1, 2, 2)] {
                let record = emf_stretchdibits_crop_record(
                    &dib, x, y, width, height, 10, 10, -width, -height,
                );
                assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 16);
            }
        }
    }
    for top_down in [false, true] {
        let dib = wmf_dib_direct(4, if top_down { -4 } else { 4 }, 32, 0);
        let record = emf_stretchdibits_crop_record(&dib, 0, 0, 4, 4, 10, 10, -4, -4);
        assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 16);
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_stretchdibits_crop_record(&dib, 3, 2, 1, 2, -1_000_000, 999_999, -1, -2);
    assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 16);
}

#[test]
fn emf_stretchdibits_reject_out_of_bounds_or_scaled_source_crops() {
    let dib = dib_crop_pattern(false, 0);
    let base = emf_stretchdibits_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
    let mut invalid = Vec::new();

    for offset in [32usize, 36] {
        for value in [-1i32, 3, i32::MIN, i32::MAX] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for (offset, value) in [
        (40usize, 0i32),
        (40, -1),
        (40, 3),
        (40, i32::MAX),
        (44, 0),
        (44, -1),
        (44, 3),
        (44, i32::MAX),
        (72, 0),
        (72, -3),
        (72, -4),
        (72, 1),
        (72, 4),
        (72, i32::MIN),
        (72, i32::MAX),
        (76, 0),
        (76, -3),
        (76, -4),
        (76, 1),
        (76, 4),
        (76, i32::MIN),
        (76, i32::MAX),
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value as u32);
        invalid.push(record);
    }
    for (x, y, width, height, destination_width, destination_height) in [
        (2, 1, 3, 2, 3, 2),
        (1, 2, 2, 3, 2, 3),
        (4, 0, 1, 1, 1, 1),
        (0, 4, 1, 1, 1, 1),
        (1, 1, 2, 2, 3, 2),
        (1, 1, 2, 2, 1, 2),
        (1, 1, 2, 2, 2, 3),
        (1, 1, 2, 2, 2, 1),
        (0, 0, 0, 0, 0, 0),
    ] {
        invalid.push(emf_stretchdibits_crop_record(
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
    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }

    let top_down = dib_crop_pattern(true, 0);
    for (x, y, width, height) in [(0, 0, 4, 1), (0, 0, 4, 2), (0, 0, 3, 3), (1, 0, 2, 2)] {
        let record =
            emf_stretchdibits_crop_record(&top_down, x, y, width, height, 8, 10, width, height);
        assert!(
            inspect(&emf(&[record], 97, 49)).is_err(),
            "top-down ySrc=0 band width={width} height={height}"
        );
    }
}

#[test]
fn emf_stretchdibits_cropping_keeps_full_dib_work_and_limits() {
    let cropped =
        emf_stretchdibits_crop_record(&wmf_dib_24(256, 128, 0), 255, 127, 1, 1, 8, 10, 1, 1);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&cropped), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    assert!(inspect(&emf(&[cropped.clone(), cropped], 1, 1)).is_err());

    let oversized = emf_stretchdibits_crop_record(&wmf_dib_24(4097, 1, 0), 0, 0, 1, 1, 8, 10, 1, 1);
    assert!(inspect(&emf(&[oversized], 1, 1)).is_err());

    let repeated =
        emf_stretchdibits_crop_record(&wmf_dib_24(200, 100, 0), 199, 99, 1, 1, 8, 10, 1, 1);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&repeated), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&emf(&[repeated.clone(), repeated], 1, 1)).is_err());

    let balanced = emf_stretchdibits_crop_record(&wmf_dib_24(256, 8, 0), 255, 7, 1, 1, 8, 10, 1, 1);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&balanced), 128, 256))
            .unwrap()
            .primitive_work,
        2048
    );
    assert!(inspect(&emf(&[balanced], 129, 256)).is_err());
}

#[test]
fn emf_bitblt_admit_only_full_height_horizontal_source_crops() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            for (x, width) in [(0, 4), (1, 2), (2, 2), (3, 1)] {
                let record = emf_bitblt_crop_record(&dib, x, 0, width, 4, 8, 10);
                let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                assert_eq!(admitted.kind, Kind::Emf);
                assert_eq!(admitted.primitive_work, 16);
            }
        }
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_bitblt_crop_record(&dib, 3, 0, 1, 4, -1_000_000, 999_997);
    assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 16);
}

#[test]
fn emf_bitblt_reject_vertical_and_out_of_bounds_source_crops() {
    let dib = dib_crop_pattern(false, 0);
    let base = emf_bitblt_crop_record(&dib, 1, 0, 2, 4, 8, 10);
    let mut invalid = Vec::new();

    for value in [-1i32, 3, i32::MIN, i32::MAX] {
        let mut record = base.clone();
        put32(&mut record, 44, value as u32);
        invalid.push(record);
    }
    for value in [-1i32, 1, i32::MIN, i32::MAX] {
        let mut record = base.clone();
        put32(&mut record, 48, value as u32);
        invalid.push(record);
    }
    for value in [0i32, -1, 1, 3, 5, i32::MIN, i32::MAX] {
        let mut record = base.clone();
        put32(&mut record, 36, value as u32);
        invalid.push(record);
    }
    for value in [0i32, -1, 4, 5, i32::MIN, i32::MAX] {
        let mut record = base.clone();
        put32(&mut record, 32, value as u32);
        invalid.push(record);
    }
    for (x, y, width, height) in [
        (2, 0, 3, 4),
        (4, 0, 1, 4),
        (1, 1, 2, 4),
        (1, 0, 2, 3),
        (1, 0, 0, 4),
    ] {
        invalid.push(emf_bitblt_crop_record(&dib, x, y, width, height, 8, 10));
    }

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
}

#[test]
fn emf_bitblt_cropping_keeps_full_dib_work_and_limits() {
    let cropped = emf_bitblt_crop_record(&wmf_dib_24(256, 128, 0), 255, 0, 1, 128, 8, 10);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&cropped), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    assert!(inspect(&emf(&[cropped.clone(), cropped], 1, 1)).is_err());

    let oversized = emf_bitblt_crop_record(&wmf_dib_24(4097, 1, 0), 0, 0, 1, 1, 8, 10);
    assert!(inspect(&emf(&[oversized], 1, 1)).is_err());

    let repeated = emf_bitblt_crop_record(&wmf_dib_24(200, 100, 0), 199, 0, 1, 100, 8, 10);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&repeated), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&emf(&[repeated.clone(), repeated], 1, 1)).is_err());

    let balanced = emf_bitblt_crop_record(&wmf_dib_24(256, 8, 0), 255, 0, 1, 8, 8, 10);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&balanced), 128, 256))
            .unwrap()
            .primitive_work,
        2048
    );
    assert!(inspect(&emf(&[balanced], 129, 256)).is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_stretchdibits_render_cropped_source_regions() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            let record = emf_stretchdibits_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
            let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
            assert_eq!(pixels.dimensions(), (98, 50));
            for y in 0..2usize {
                for x in 0..2usize {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                        dib_crop_color(x + 1, y + 1),
                        "top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
            }
            for point in [(7, 10), (10, 10), (8, 9), (8, 12)] {
                assert_eq!(
                    pixels.get_pixel(point.0, point.1).0,
                    [0, 0, 0, 0],
                    "top_down={top_down} image_size={image_size} at {point:?}"
                );
            }

            let record = emf_stretchdibits_crop_record(&dib, 0, 2, 3, 1, 8, 10, 3, 1);
            let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
            for x in 0..3usize {
                assert_eq!(
                    pixels.get_pixel(8 + x as u32, 10).0,
                    dib_crop_color(x, 1),
                    "top_down={top_down} image_size={image_size} row crop at x={x}"
                );
            }
        }
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_stretchdibits_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
    let clipped = emf(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    let pixels = super::decode(&clipped).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(8, 10).0, dib_crop_color(1, 1));
    for point in [(7, 10), (8, 9), (9, 10), (8, 11)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_stretchdibits_render_paletted_and_opaque_32_bit_sources() {
    for bits in [4u16, 8] {
        for top_down in [false, true] {
            for full_palette in [false, true] {
                for image_size in [0, 16] {
                    let (palette, dib) =
                        indexed_pattern_fixture(bits, 4, top_down, image_size, full_palette);
                    for (x, y, width, height, source_y) in
                        [(0, 0, 4, 4, 0usize), (1, 1, 2, 2, 1), (3, 2, 1, 1, 1)]
                    {
                        let record = emf_stretchdibits_crop_record(
                            &dib, x, y, width, height, 8, 10, width, height,
                        );
                        let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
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
                        for point in [
                            (7, 10),
                            (8 + width as u32, 10),
                            (8, 9),
                            (8, 10 + height as u32),
                        ] {
                            assert_eq!(
                                pixels.get_pixel(point.0, point.1).0,
                                [0, 0, 0, 0],
                                "bits={bits} top_down={top_down} full_palette={full_palette} image_size={image_size} source=({x},{y},{width},{height}) at {point:?}"
                            );
                        }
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
            for (x, y, width, height, source_y) in
                [(0, 0, 4, 4, 0usize), (1, 1, 2, 2, 1), (3, 2, 1, 1, 1)]
            {
                let record =
                    emf_stretchdibits_crop_record(&dib, x, y, width, height, 8, 10, width, height);
                let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
                assert_eq!(pixels.dimensions(), (98, 50));
                for dy in 0..height as usize {
                    for dx in 0..width as usize {
                        assert_eq!(
                            pixels
                                .get_pixel(8 + dx as u32, 10 + dy as u32)
                                .0,
                            dib_crop_color(x as usize + dx, source_y + dy),
                            "top_down={top_down} image_size={image_size} source=({x},{y},{width},{height}) at ({dx},{dy})"
                        );
                    }
                }
                for point in [
                    (7, 10),
                    (8 + width as u32, 10),
                    (8, 9),
                    (8, 10 + height as u32),
                ] {
                    assert_eq!(
                        pixels.get_pixel(point.0, point.1).0,
                        [0, 0, 0, 0],
                        "top_down={top_down} image_size={image_size} source=({x},{y},{width},{height}) at {point:?}"
                    );
                }
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn real_emf_stretchdibits_render_signed_destination_mirrors() {
    let mirrors = [[false, false], [true, false], [false, true], [true, true]];
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            for source in [[0usize, 0, 4, 4], [1, 1, 2, 2]] {
                let [_, _, width, height] = source;
                for mirror in mirrors {
                    let record = emf_stretchdibits_crop_record(
                        &dib,
                        source[0] as i32,
                        source[1] as i32,
                        width as i32,
                        height as i32,
                        10,
                        10,
                        if mirror[0] {
                            -(width as i32)
                        } else {
                            width as i32
                        },
                        if mirror[1] {
                            -(height as i32)
                        } else {
                            height as i32
                        },
                    );
                    let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
                    assert_eq!(pixels.dimensions(), (98, 50));
                    assert_emf_mirrored_pixels(&pixels, source, [10, 10], mirror, dib_crop_color);
                }
            }
        }
    }

    for bits in [4u16, 8] {
        for top_down in [false, true] {
            let (palette, dib) = indexed_pattern_fixture(bits, 4, top_down, 0, false);
            for source in [[0usize, 0, 4, 4], [1, 1, 2, 2]] {
                for mirror in [[true, false], [true, true]] {
                    let [source_x, source_y, width, height] = source;
                    let record = emf_stretchdibits_crop_record(
                        &dib,
                        source_x as i32,
                        source_y as i32,
                        width as i32,
                        height as i32,
                        10,
                        10,
                        if mirror[0] {
                            -(width as i32)
                        } else {
                            width as i32
                        },
                        if mirror[1] {
                            -(height as i32)
                        } else {
                            height as i32
                        },
                    );
                    let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
                    assert_emf_mirrored_pixels(&pixels, source, [10, 10], mirror, |x, y| {
                        let index = usize::from(indexed_pattern_index(bits, x, y));
                        let color = palette[index];
                        [(color >> 16) as u8, (color >> 8) as u8, color as u8, 255]
                    });
                }
            }
        }
    }
    for top_down in [false, true] {
        let dib = wmf_dib_direct_crop_pattern(32, top_down, 0);
        for source in [[0usize, 0, 4, 4], [1, 1, 2, 2]] {
            let [source_x, source_y, width, height] = source;
            let record = emf_stretchdibits_crop_record(
                &dib,
                source_x as i32,
                source_y as i32,
                width as i32,
                height as i32,
                10,
                10,
                -(width as i32),
                -(height as i32),
            );
            let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
            assert_emf_mirrored_pixels(&pixels, source, [10, 10], [true, true], dib_crop_color);
        }
    }
}

#[cfg(windows)]
#[test]
fn real_emf_bitblt_render_horizontally_cropped_sources() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            let record = emf_bitblt_crop_record(&dib, 1, 0, 2, 4, 8, 10);
            let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
            assert_eq!(pixels.dimensions(), (98, 50));
            for y in 0..4usize {
                for x in 0..2usize {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                        dib_crop_color(x + 1, y),
                        "top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
            }
            for point in [(7, 10), (10, 10), (8, 9), (8, 14)] {
                assert_eq!(
                    pixels.get_pixel(point.0, point.1).0,
                    [0, 0, 0, 0],
                    "top_down={top_down} image_size={image_size} at {point:?}"
                );
            }
        }
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_bitblt_crop_record(&dib, 1, 0, 2, 4, 8, 10);
    let clipped = emf(&[emf_record(30, &[8, 10, 9, 11]), record], 97, 49);
    let pixels = super::decode(&clipped).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(8, 10).0, dib_crop_color(1, 0));
    for point in [(7, 10), (8, 9), (9, 10), (8, 11)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }
}

fn emf_stretchblt_record(dib: &[u8]) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    assert!(width > 0 && height > 0);
    emf_stretchblt_crop_record(dib, 0, 0, width, height, 8, 10, width, height)
}

#[allow(clippy::too_many_arguments)]
fn emf_stretchblt_crop_record(
    dib: &[u8],
    source_x: i32,
    source_y: i32,
    source_width: i32,
    source_height: i32,
    destination_x: i32,
    destination_y: i32,
    destination_width: i32,
    destination_height: i32,
) -> Vec<u8> {
    let cb_bmi = emf_dib_bmi_len(dib);
    assert!(dib.len() >= cb_bmi);
    let [left, top, right, bottom] = emf_destination_bounds(
        destination_x,
        destination_y,
        destination_width,
        destination_height,
    );
    let values = [
        77i32,
        0,
        left,
        top,
        right,
        bottom,
        destination_x,
        destination_y,
        destination_width,
        destination_height,
        0x00cc_0020,
        source_x,
        source_y,
        0x3f80_0000,
        0,
        0,
        0x3f80_0000,
        0,
        0,
        0x00ff_ffff,
        0,
        108,
        cb_bmi as i32,
        (108 + cb_bmi) as i32,
        (dib.len() - cb_bmi) as i32,
        source_width,
        source_height,
    ];
    let mut record = Vec::with_capacity(108 + dib.len());
    for value in values {
        record.extend_from_slice(&value.to_le_bytes());
    }
    record[4..8].copy_from_slice(&((108 + dib.len()) as u32).to_le_bytes());
    record.extend_from_slice(dib);
    record
}

#[test]
fn emf_stretchblt_admit_bounded_1_to_1_source_crops() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            for (x, y, width, height) in [(0, 0, 4, 4), (1, 1, 2, 2)] {
                let record =
                    emf_stretchblt_crop_record(&dib, x, y, width, height, 8, 10, width, height);
                let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                assert_eq!(admitted.kind, Kind::Emf);
                assert_eq!(admitted.primitive_work, 16);
            }
            if !top_down {
                for (x, y, width, height) in
                    [(1, 0, 3, 1), (0, 1, 1, 3), (0, 2, 4, 2), (3, 3, 1, 1)]
                {
                    let record =
                        emf_stretchblt_crop_record(&dib, x, y, width, height, 8, 10, width, height);
                    let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                    assert_eq!(admitted.kind, Kind::Emf);
                    assert_eq!(admitted.primitive_work, 16);
                }
            }
        }
    }

    for top_down in [false, true] {
        let dib = wmf_dib_24(4, if top_down { -8 } else { 8 }, 0);
        for y in 0..8i32 {
            for height in 1..=8 - y {
                let record = emf_stretchblt_crop_record(&dib, 0, y, 4, height, 8, 10, 4, height);
                let file = emf(&[record], 97, 49);
                if !top_down || 2 * y + height == 8 {
                    assert_eq!(
                        inspect(&file).unwrap().primitive_work,
                        32,
                        "top_down={top_down} y={y} height={height}"
                    );
                } else {
                    assert!(
                        inspect(&file).is_err(),
                        "top_down={top_down} y={y} height={height}"
                    );
                }
            }
        }
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_stretchblt_crop_record(&dib, 3, 2, 1, 2, -1_000_000, 999_999, 1, 2);
    assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 16);
}

#[test]
fn emf_stretchblt_admit_signed_destination_mirrors() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            for (x, y, width, height) in [(0, 0, 4, 4), (1, 1, 2, 2)] {
                for [mirror_x, mirror_y] in
                    [[false, false], [true, false], [false, true], [true, true]]
                {
                    let record = emf_stretchblt_crop_record(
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
                    let admitted = inspect(&emf(std::slice::from_ref(&record), 97, 49)).unwrap();
                    assert_eq!(admitted.kind, Kind::Emf);
                    assert_eq!(admitted.primitive_work, 16);
                }
            }
        }
    }

    for bits in [4u16, 8] {
        for top_down in [false, true] {
            let (_, dib) = indexed_pattern_fixture(bits, 4, top_down, 0, false);
            for (x, y, width, height) in [(0, 0, 4, 4), (1, 1, 2, 2)] {
                let record =
                    emf_stretchblt_crop_record(&dib, x, y, width, height, 10, 10, -width, -height);
                assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 16);
            }
        }
    }
    for top_down in [false, true] {
        let dib = wmf_dib_direct(4, if top_down { -4 } else { 4 }, 32, 0);
        let record = emf_stretchblt_crop_record(&dib, 0, 0, 4, 4, 10, 10, -4, -4);
        assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 16);
    }

    let dib = dib_crop_pattern(false, 0);
    let record = emf_stretchblt_crop_record(&dib, 3, 2, 1, 2, -1_000_000, 999_999, -1, -2);
    assert_eq!(inspect(&emf(&[record], 97, 49)).unwrap().primitive_work, 16);
}

#[test]
fn emf_stretchblt_reject_out_of_bounds_or_scaled_source_crops() {
    let dib = dib_crop_pattern(false, 0);
    let base = emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
    let mut invalid = Vec::new();

    for offset in [8usize, 12, 16, 20, 24, 28] {
        for value in [-1_000_001i32, 1_000_001] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for offset in [32usize, 36] {
        for value in [0i32, -1, -3, -4, 1, 3, i32::MIN, i32::MAX] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for offset in [44usize, 48] {
        for value in [-1i32, 3, i32::MIN, i32::MAX] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for offset in [100usize, 104] {
        for value in [0i32, -1, 3, i32::MIN, i32::MAX] {
            let mut record = base.clone();
            put32(&mut record, offset, value as u32);
            invalid.push(record);
        }
    }
    for (offset, value) in [
        (40usize, 0x0066_0046u32),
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
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }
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

    let mut truncated = base[..144].to_vec();
    put32(&mut truncated, 4, 144);
    invalid.push(truncated);

    let mut zero_width = dib_crop_pattern(false, 0);
    put32(&mut zero_width, 4, 0);
    invalid.push(emf_stretchblt_crop_record(
        &zero_width,
        1,
        1,
        2,
        2,
        8,
        10,
        2,
        2,
    ));

    let mut truncated_dib = dib_crop_pattern(false, 0);
    truncated_dib.truncate(truncated_dib.len() - 4);
    invalid.push(emf_stretchblt_record(&truncated_dib));

    let trailing_dib = [dib.as_slice(), &[0, 0, 0, 0]].concat();
    let mut trailing = emf_stretchblt_crop_record(&trailing_dib, 1, 1, 2, 2, 8, 10, 2, 2);
    put32(&mut trailing, 96, 48);
    invalid.push(trailing);

    let source = wmf_dib_24(3, 2, 0);
    let mut packed = source[..40].to_vec();
    for row in 0..2 {
        let start = 40 + row * 12;
        packed.extend_from_slice(&source[start..start + 9]);
    }
    packed.extend_from_slice(&[0, 0]);
    invalid.push(emf_stretchblt_record(&packed));

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
    assert!(inspect(&emf(&[path_record(59), base, path_record(60)], 97, 49)).is_err());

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

#[test]
fn emf_stretchblt_cropping_keeps_full_dib_work_and_limits() {
    let cropped = emf_stretchblt_crop_record(&wmf_dib_24(256, 128, 0), 255, 127, 1, 1, 8, 10, 1, 1);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&cropped), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    assert!(inspect(&emf(&[cropped.clone(), cropped], 1, 1)).is_err());

    let oversized = emf_stretchblt_crop_record(&wmf_dib_24(4097, 1, 0), 0, 0, 1, 1, 8, 10, 1, 1);
    assert!(inspect(&emf(&[oversized], 1, 1)).is_err());

    let repeated = emf_stretchblt_crop_record(&wmf_dib_24(200, 100, 0), 199, 99, 1, 1, 8, 10, 1, 1);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&repeated), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&emf(&[repeated.clone(), repeated], 1, 1)).is_err());

    let balanced = emf_stretchblt_crop_record(&wmf_dib_24(256, 8, 0), 255, 7, 1, 1, 8, 10, 1, 1);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&balanced), 128, 256))
            .unwrap()
            .primitive_work,
        2048
    );
    assert!(inspect(&emf(&[balanced], 129, 256)).is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_stretchblt_render_full_and_cropped_sources() {
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            let record = emf_stretchblt_record(&dib);
            let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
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
            for point in [(7, 10), (12, 10), (8, 9), (8, 14)] {
                assert_eq!(
                    pixels.get_pixel(point.0, point.1).0,
                    [0, 0, 0, 0],
                    "top_down={top_down} image_size={image_size} full at {point:?}"
                );
            }

            let record = emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
            let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
            for y in 0..2usize {
                for x in 0..2usize {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                        dib_crop_color(x + 1, y + 1),
                        "top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
            }
            for point in [(7, 10), (10, 10), (8, 9), (8, 12)] {
                assert_eq!(
                    pixels.get_pixel(point.0, point.1).0,
                    [0, 0, 0, 0],
                    "top_down={top_down} image_size={image_size} at {point:?}"
                );
            }

            let record = emf_stretchblt_crop_record(&dib, 0, 2, 3, 1, 8, 10, 3, 1);
            if top_down {
                assert!(inspect(&emf(&[record], 97, 49)).is_err());
            } else {
                let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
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
    let pixels = super::decode(&clipped).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(8, 10).0, dib_crop_color(1, 1));
    for point in [(7, 10), (8, 9), (9, 10), (8, 11), (9, 11)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }
}

#[cfg(windows)]
#[test]
fn real_emf_stretchblt_render_signed_destination_mirrors() {
    let mirrors = [[false, false], [true, false], [false, true], [true, true]];
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            for source in [[0usize, 0, 4, 4], [1, 1, 2, 2]] {
                let [_, _, width, height] = source;
                for mirror in mirrors {
                    let record = emf_stretchblt_crop_record(
                        &dib,
                        source[0] as i32,
                        source[1] as i32,
                        width as i32,
                        height as i32,
                        10,
                        10,
                        if mirror[0] {
                            -(width as i32)
                        } else {
                            width as i32
                        },
                        if mirror[1] {
                            -(height as i32)
                        } else {
                            height as i32
                        },
                    );
                    let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
                    assert_eq!(pixels.dimensions(), (98, 50));
                    assert_emf_mirrored_pixels(&pixels, source, [10, 10], mirror, dib_crop_color);
                }
            }
        }
    }

    for bits in [4u16, 8] {
        for top_down in [false, true] {
            let (palette, dib) = indexed_pattern_fixture(bits, 4, top_down, 0, false);
            for source in [[0usize, 0, 4, 4], [1, 1, 2, 2]] {
                for mirror in [[true, false], [true, true]] {
                    let [source_x, source_y, width, height] = source;
                    let record = emf_stretchblt_crop_record(
                        &dib,
                        source_x as i32,
                        source_y as i32,
                        width as i32,
                        height as i32,
                        10,
                        10,
                        if mirror[0] {
                            -(width as i32)
                        } else {
                            width as i32
                        },
                        if mirror[1] {
                            -(height as i32)
                        } else {
                            height as i32
                        },
                    );
                    let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
                    assert_emf_mirrored_pixels(&pixels, source, [10, 10], mirror, |x, y| {
                        let index = usize::from(indexed_pattern_index(bits, x, y));
                        let color = palette[index];
                        [(color >> 16) as u8, (color >> 8) as u8, color as u8, 255]
                    });
                }
            }
        }
    }
    for top_down in [false, true] {
        let dib = wmf_dib_direct_crop_pattern(32, top_down, 0);
        for source in [[0usize, 0, 4, 4], [1, 1, 2, 2]] {
            let [source_x, source_y, width, height] = source;
            let record = emf_stretchblt_crop_record(
                &dib,
                source_x as i32,
                source_y as i32,
                width as i32,
                height as i32,
                10,
                10,
                -(width as i32),
                -(height as i32),
            );
            let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
            assert_emf_mirrored_pixels(&pixels, source, [10, 10], [true, true], dib_crop_color);
        }
    }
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
                    let pixels = super::decode(&emf(&[bitblt], 97, 49)).unwrap().to_rgba8();
                    assert_wmf_indexed_dib_pixels(&pixels, &palette, bits, 1, 0, 2, 4, 8, 10);
                    for point in [(7, 10), (10, 10), (8, 9), (8, 14)] {
                        assert_eq!(
                            pixels.get_pixel(point.0, point.1).0,
                            [0, 0, 0, 0],
                            "BITBLT bits={bits} top_down={top_down} full_palette={full_palette} image_size={image_size} at {point:?}"
                        );
                    }

                    let stretchblt = emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
                    let pixels = super::decode(&emf(&[stretchblt], 97, 49))
                        .unwrap()
                        .to_rgba8();
                    assert_wmf_indexed_dib_pixels(&pixels, &palette, bits, 1, 1, 2, 2, 8, 10);
                    for point in [(7, 10), (10, 10), (8, 9), (8, 12)] {
                        assert_eq!(
                            pixels.get_pixel(point.0, point.1).0,
                            [0, 0, 0, 0],
                            "STRETCHBLT bits={bits} top_down={top_down} full_palette={full_palette} image_size={image_size} at {point:?}"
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

            let bitblt = emf_bitblt_crop_record(&dib, 1, 0, 2, 4, 8, 10);
            let pixels = super::decode(&emf(&[bitblt], 97, 49)).unwrap().to_rgba8();
            for y in 0..4usize {
                for x in 0..2usize {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                        dib_crop_color(x + 1, y),
                        "BITBLT top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
            }
            for point in [(7, 10), (10, 10), (8, 9), (8, 14)] {
                assert_eq!(
                    pixels.get_pixel(point.0, point.1).0,
                    [0, 0, 0, 0],
                    "BITBLT top_down={top_down} image_size={image_size} at {point:?}"
                );
            }

            let stretchblt = emf_stretchblt_crop_record(&dib, 1, 1, 2, 2, 8, 10, 2, 2);
            let pixels = super::decode(&emf(&[stretchblt], 97, 49))
                .unwrap()
                .to_rgba8();
            for y in 0..2usize {
                for x in 0..2usize {
                    assert_eq!(
                        pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                        dib_crop_color(x + 1, y + 1),
                        "STRETCHBLT top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
            }
            for point in [(7, 10), (10, 10), (8, 9), (8, 12)] {
                assert_eq!(
                    pixels.get_pixel(point.0, point.1).0,
                    [0, 0, 0, 0],
                    "STRETCHBLT top_down={top_down} image_size={image_size} at {point:?}"
                );
            }
        }
    }
}

fn pattern_dib(width: i32, height: i32, bits_per_pixel: u16, image_size: u32) -> Vec<u8> {
    assert!(width > 0 && height != 0);
    let signed_height = height;
    let width = width as usize;
    let height = signed_height.unsigned_abs() as usize;
    let stride = (width * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    let mut dib = Vec::with_capacity(40 + stride * height);
    dib.extend_from_slice(&40u32.to_le_bytes());
    dib.extend_from_slice(&(width as i32).to_le_bytes());
    dib.extend_from_slice(&signed_height.to_le_bytes());
    dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&bits_per_pixel.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&image_size.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.resize(40 + stride * height, 0);
    dib
}

const DIRECT_PATTERN_COLORS: [[u8; 4]; 4] = [
    [255, 0, 0, 255],
    [0, 255, 0, 255],
    [0, 0, 255, 255],
    [255, 255, 255, 255],
];

fn direct_pattern_color(x: usize, y: usize) -> [u8; 4] {
    DIRECT_PATTERN_COLORS[(x + 2 * y) % DIRECT_PATTERN_COLORS.len()]
}

fn direct_pattern_dib(
    bits_per_pixel: u16,
    top_down: bool,
    image_size: u32,
    width: usize,
    height: usize,
    reserved: u8,
) -> Vec<u8> {
    assert!(matches!(bits_per_pixel, 16 | 32));
    assert!(width > 0 && (1..=4096).contains(&height));
    let signed_height = i32::try_from(height).unwrap();
    let mut dib = pattern_dib(
        i32::try_from(width).unwrap(),
        if top_down {
            -signed_height
        } else {
            signed_height
        },
        bits_per_pixel,
        image_size,
    );
    let stride = (width * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    let pixel_bytes = usize::from(bits_per_pixel) / 8;
    for logical_y in 0..height {
        let row = if top_down {
            logical_y
        } else {
            height - 1 - logical_y
        };
        for x in 0..width {
            let [red, green, blue, _] = direct_pattern_color(x, logical_y);
            let offset = 40 + row * stride + x * pixel_bytes;
            if bits_per_pixel == 16 {
                let value = (u16::from(red >> 3) << 10)
                    | (u16::from(green >> 3) << 5)
                    | u16::from(blue >> 3);
                dib[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
            } else {
                dib[offset] = blue;
                dib[offset + 1] = green;
                dib[offset + 2] = red;
                dib[offset + 3] = reserved;
            }
        }
    }
    dib
}

fn mono_pattern_dib(image_size: u32) -> Vec<u8> {
    let mut dib = pattern_dib(8, 8, 1, image_size);
    for row in 0..8 {
        dib[40 + row * 4] = 0xaa;
    }
    dib
}

fn indexed_pattern_palette(bits_per_pixel: u16) -> Vec<u32> {
    let entries = match bits_per_pixel {
        1 => 2,
        4 => 16,
        8 => 256,
        _ => panic!("unsupported indexed pattern depth"),
    };
    let mut palette = vec![0u32; entries];
    palette[0] = 0x00ff_ffff;
    palette[1] = 0x00ff_0000;
    if entries >= 4 {
        palette[2] = 0x0000_ff00;
        palette[3] = 0x0000_00ff;
        palette[entries - 1] = 0x00ff_ff00;
    }
    palette
}

fn indexed_pattern_index(bits_per_pixel: u16, x: usize, y: usize) -> u8 {
    match bits_per_pixel {
        1 => ((x + y) % 2) as u8,
        4 if (x, y) == (3, 3) => 15,
        8 if (x, y) == (3, 3) => 255,
        4 | 8 => ((x + 2 * y) % 4) as u8,
        _ => panic!("unsupported indexed pattern depth"),
    }
}

fn indexed_pattern_dib(
    width: i32,
    height: i32,
    bits_per_pixel: u16,
    palette: &[u32],
    image_size: u32,
    clr_used: u32,
) -> Vec<u8> {
    let source = pattern_dib(width, height, bits_per_pixel, image_size);
    let width = width as usize;
    let height_abs = height.unsigned_abs() as usize;
    let stride = (width * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    let mut pixels = source[40..].to_vec();
    for visual_y in 0..height_abs {
        let target_y = if height > 0 {
            height_abs - 1 - visual_y
        } else {
            visual_y
        };
        for x in 0..width {
            let index = indexed_pattern_index(bits_per_pixel, x, visual_y);
            match bits_per_pixel {
                1 if index != 0 => pixels[target_y * stride + x / 8] |= 1u8 << (7 - (x % 8)),
                4 => {
                    let shift = if x % 2 == 0 { 4 } else { 0 };
                    pixels[target_y * stride + x / 2] |= (index & 0x0f) << shift;
                }
                8 => pixels[target_y * stride + x] = index,
                1 => {}
                _ => panic!("unsupported indexed pattern depth"),
            }
        }
    }
    let mut dib = source[..40].to_vec();
    put32(&mut dib, 32, clr_used);
    for color in palette {
        dib.extend_from_slice(&color.to_le_bytes());
    }
    dib.extend_from_slice(&pixels);
    dib
}

fn indexed_pattern_fixture(
    bits_per_pixel: u16,
    size: usize,
    top_down: bool,
    image_size: u32,
    full_palette: bool,
) -> (Vec<u32>, Vec<u8>) {
    let palette = indexed_pattern_palette(bits_per_pixel);
    let height = if top_down {
        -(size as i32)
    } else {
        size as i32
    };
    let clr_used = if full_palette {
        palette.len() as u32
    } else {
        0
    };
    let dib = indexed_pattern_dib(
        size as i32,
        height,
        bits_per_pixel,
        &palette,
        image_size,
        clr_used,
    );
    (palette, dib)
}

fn assert_indexed_pattern_rectangle(
    pixels: &image::RgbaImage,
    bits_per_pixel: u16,
    size: usize,
    palette: &[u32],
) {
    let extent = if size == 8 { 8 } else { 4 };
    for y in 0..extent {
        for x in 0..extent {
            let index = indexed_pattern_index(bits_per_pixel, x, y);
            let color = palette[usize::from(index)];
            let expected = [(color >> 16) as u8, (color >> 8) as u8, color as u8, 255];
            assert_eq!(
                pixels.get_pixel(8 + x as u32, 8 + y as u32).0,
                expected,
                "bits={bits_per_pixel} at pixel ({x}, {y})"
            );
        }
    }
    assert_eq!(pixels.get_pixel(7, 8).0, [0, 0, 0, 0]);
}

fn emf_pattern_brush_record(
    kind: u32,
    index: u32,
    usage: u32,
    dib: &[u8],
    off_bmi: usize,
) -> Vec<u8> {
    assert!(matches!(kind, 93 | 94));
    assert!(dib.len() >= 40);
    assert!(off_bmi >= 32);
    let palette_entries = if kind == 94 {
        match u16::from_le_bytes([dib[14], dib[15]]) {
            1 => 2,
            4 => 16,
            8 => 256,
            24 => 0,
            _ => 0,
        }
    } else {
        0
    };
    let cb_bmi = 40 + palette_entries * 4;
    let bits = dib.get(cb_bmi..).unwrap_or_default();
    let mut record = Vec::new();
    record.extend_from_slice(&kind.to_le_bytes());
    record.extend_from_slice(&0u32.to_le_bytes());
    record.extend_from_slice(&index.to_le_bytes());
    record.extend_from_slice(&usage.to_le_bytes());
    record.extend_from_slice(&(off_bmi as u32).to_le_bytes());
    record.extend_from_slice(&(cb_bmi as u32).to_le_bytes());
    record.extend_from_slice(&((off_bmi + cb_bmi) as u32).to_le_bytes());
    record.extend_from_slice(&(bits.len() as u32).to_le_bytes());
    record.resize(off_bmi, 0);
    record.extend_from_slice(&dib[..cb_bmi.min(dib.len())]);
    record.extend_from_slice(bits);
    let size = record.len() as u32;
    put32(&mut record, 4, size);
    record
}

fn pattern_brush_rectangle_emf(
    brush: Vec<u8>,
    rectangle: [i32; 4],
    text_color: Option<u32>,
    origin: Option<[i32; 2]>,
) -> Vec<u8> {
    let mut records = vec![
        brush,
        emf_record(37, &[1]),
        emf_record(37, &[0x80000008u32 as i32]),
    ];
    if let Some(color) = text_color {
        records.push(emf_record(24, &[color as i32]));
    }
    if let Some(origin) = origin {
        records.push(emf_record(13, &origin));
    }
    records.extend([
        emf_record(43, &rectangle),
        emf_record(37, &[0x80000000u32 as i32]),
        emf_record(40, &[1]),
    ]);
    emf(&records, 96, 48)
}

#[test]
fn emf_pattern_brushes_admit_windows_layouts_and_charge_tile_pixels() {
    for off_bmi in [32usize, 36] {
        for image_size in [0u32, 32] {
            let record = emf_pattern_brush_record(93, 1, 2, &mono_pattern_dib(image_size), off_bmi);
            assert_eq!(
                inspect(&emf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .primitive_work,
                64
            );
            let draw = [
                record,
                emf_record(37, &[1]),
                emf_record(43, &[8, 8, 20, 20]),
            ];
            assert_eq!(inspect(&emf(&draw, 96, 48)).unwrap().primitive_work, 68);
        }
        for (top_down, image_size) in [(false, 0u32), (true, 48)] {
            let dib = dib_crop_pattern(top_down, image_size);
            let record = emf_pattern_brush_record(94, 1, 0, &dib, off_bmi);
            assert_eq!(
                inspect(&emf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .primitive_work,
                16
            );
            let draw = [
                record,
                emf_record(37, &[1]),
                emf_record(43, &[8, 8, 20, 20]),
            ];
            assert_eq!(inspect(&emf(&draw, 96, 48)).unwrap().primitive_work, 20);
        }
    }
}

#[test]
fn emf_pattern_brushes_reject_invalid_layouts_types_and_lifecycles() {
    let dib = dib_crop_pattern(false, 48);
    let base = emf_pattern_brush_record(94, 1, 0, &dib, 36);
    let header = 36;
    let mut invalid = Vec::new();

    for (offset, value) in [
        (8usize, 0u32),
        (12, 1),
        (16, 31),
        (20, 39),
        (24, 75),
        (28, 44),
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }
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
        let mut record = base.clone();
        put32(&mut record, header + offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(12usize, 2u16), (14, 1)] {
        let mut record = base.clone();
        put16(&mut record, header + offset, value);
        invalid.push(record);
    }

    let mono = emf_pattern_brush_record(93, 1, 2, &mono_pattern_dib(0), 36);
    for (offset, value) in [(12usize, 0u32), (16, 0)] {
        let mut record = mono.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }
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
    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    assert!(inspect(&emf(
        &[path_record(59), base.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(&[base.clone(), base, emf_record(40, &[1])], 96, 48)).is_err());
    let brush = emf_pattern_brush_record(94, 1, 0, &dib, 36);
    assert!(inspect(&emf(
        &[brush.clone(), emf_record(37, &[1]), emf_record(40, &[1]),],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(&[brush, emf_record(40, &[1])], 96, 48)).is_ok());
}

#[test]
fn emf_pattern_brushes_enforce_aggregate_and_joint_work_limits() {
    let maximum = emf_pattern_brush_record(94, 1, 0, &pattern_dib(256, 128, 24, 0), 36);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    let over = emf_pattern_brush_record(94, 1, 0, &pattern_dib(257, 128, 24, 0), 36);
    assert!(inspect(&emf(&[over], 1, 1)).is_err());
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = emf_pattern_brush_record(94, 1, 0, &pattern_dib(width, height, 24, 0), 36);
        assert!(inspect(&emf(&[oversized], 1, 1)).is_err());
    }

    let repeated_dib = pattern_dib(200, 100, 24, 0);
    let first = emf_pattern_brush_record(94, 1, 0, &repeated_dib, 36);
    let second = emf_pattern_brush_record(94, 2, 0, &repeated_dib, 36);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&first), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&emf(&[first, second], 1, 1)).is_err());

    let balanced = emf_pattern_brush_record(93, 1, 2, &pattern_dib(8, 8, 1, 0), 36);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&balanced), 1024, 1024))
            .unwrap()
            .primitive_work,
        64
    );
    assert!(inspect(&emf(&[balanced], 1025, 1024)).is_err());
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
                        assert_eq!(
                            inspect(&emf(std::slice::from_ref(&record), 96, 48))
                                .unwrap()
                                .primitive_work,
                            width * height
                        );
                        let draw = [
                            record,
                            emf_record(37, &[1]),
                            emf_record(43, &[8, 8, 20, 20]),
                        ];
                        assert_eq!(
                            inspect(&emf(&draw, 96, 48)).unwrap().primitive_work,
                            width * height + 4
                        );
                    }
                }
            }
        }
        let maximum = direct_pattern_dib(bits_per_pixel, false, 0, 256, 128, 0);
        let record = emf_pattern_brush_record(94, 1, 0, &maximum, 36);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&record), 1, 1))
                .unwrap()
                .primitive_work,
            32768
        );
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
            let mut record = base.clone();
            put32(&mut record, header + offset, value);
            invalid.push(record);
        }
        for (offset, value) in [(12u16, 2u16), (14, 15)] {
            let mut record = base.clone();
            put16(&mut record, header + usize::from(offset), value);
            invalid.push(record);
        }
        let mut trailing = base;
        trailing.push(0);
        let size = trailing.len() as u32;
        put32(&mut trailing, 4, size);
        invalid.push(trailing);
        for record in invalid {
            assert!(
                inspect(&emf(&[record], 96, 48)).is_err(),
                "bits_per_pixel={bits_per_pixel}"
            );
        }
    }
}

#[cfg(windows)]
#[test]
fn real_emf_pattern_brushes_render_monochrome_and_color_tiles_in_private_memory() {
    for image_size in [0u32, 32] {
        let brush = emf_pattern_brush_record(93, 1, 2, &mono_pattern_dib(image_size), 36);
        let pixels = super::decode(&pattern_brush_rectangle_emf(
            brush,
            [8, 8, 20, 20],
            Some(0x0000_00ff),
            None,
        ))
        .unwrap()
        .to_rgba8();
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
        for point in [(7u32, 8u32), (20, 8), (8, 7), (8, 20)] {
            assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
        }
    }

    for top_down in [false, true] {
        for image_size in [0u32, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            let brush = emf_pattern_brush_record(94, 1, 0, &dib, if top_down { 32 } else { 36 });
            let pixels = super::decode(&pattern_brush_rectangle_emf(
                brush,
                [8, 8, 20, 20],
                None,
                None,
            ))
            .unwrap()
            .to_rgba8();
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
    let default = super::decode(&pattern_brush_rectangle_emf(
        brush.clone(),
        [8, 8, 20, 20],
        None,
        None,
    ))
    .unwrap()
    .to_rgba8();
    let shifted = super::decode(&pattern_brush_rectangle_emf(
        brush,
        [8, 8, 20, 20],
        None,
        Some([3, 5]),
    ))
    .unwrap()
    .to_rgba8();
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
                    let pixels = super::decode(&pattern_brush_rectangle_emf(
                        brush,
                        [8, 8, 20, 20],
                        None,
                        None,
                    ))
                    .unwrap()
                    .to_rgba8();
                    for y in 0usize..12 {
                        for x in 0usize..12 {
                            assert_eq!(
                                pixels.get_pixel(8 + x as u32, 8 + y as u32).0,
                                direct_pattern_color(x % 4, y % 4),
                                "bits={bits_per_pixel} top_down={top_down} reserved={reserved:#x} image_size={image_size} at ({x}, {y})"
                            );
                        }
                    }
                    for point in [(7u32, 8u32), (20, 8), (8, 7), (8, 20)] {
                        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
                    }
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
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&emf_brush), 96, 48))
                .unwrap()
                .primitive_work,
            expected
        );
        let emf_draw = [
            emf_brush.clone(),
            emf_record(37, &[1]),
            emf_record(43, &[8, 8, 20, 20]),
        ];
        assert_eq!(
            inspect(&emf(&emf_draw, 96, 48)).unwrap().primitive_work,
            expected + 4
        );
        let wmf_brush = wmf_pattern_brush_record(5, &dib);
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&wmf_brush), 96, 48))
                .unwrap()
                .primitive_work,
            expected
        );
        let wmf_draw = [
            wmf_brush.clone(),
            wmf_record(0x012d, &[0]),
            wmf_patblt_record(0x00f0_0021, 8, 8, 16, 16),
        ];
        assert_eq!(
            inspect(&wmf(&wmf_draw, 96, 48)).unwrap().primitive_work,
            expected + 4
        );
        if bits_per_pixel == 1 {
            assert!(inspect(&emf(
                &[
                    emf_brush,
                    emf_palette_create(2, 4, 0),
                    emf_palette_select(2),
                ],
                96,
                48
            ))
            .is_ok());
            assert!(inspect(&wmf(
                &[wmf_brush, wmf_palette_create(4, 0), wmf_palette_select(1)],
                96,
                48
            ))
            .is_ok());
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
    for record in emf_invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }

    let wmf_missing_palette =
        wmf_pattern_brush_record(5, &indexed_pattern_dib(4, 4, 4, &[], 16, 0));
    let wmf_invalid = [
        with16(&wmf_base, wmf_header + 14, 16),
        with32(&wmf_base, wmf_header + 32, 1),
        with32(&wmf_base, wmf_header + 40, 0x0100_0000),
        wmf_missing_palette,
        wmf_pattern_brush_record(5, &extra_palette),
    ];
    for record in wmf_invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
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
        let pixels = super::decode(&emf_encoded).unwrap().to_rgba8();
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
        let pixels = super::decode(&wmf_encoded).unwrap().to_rgba8();
        assert_eq!(pixels.dimensions(), (96, 48));
        assert_indexed_pattern_rectangle(&pixels, bits_per_pixel, size, &palette);
    }
}

fn wmf_pattern_brush_record(style: u32, dib: &[u8]) -> Vec<u8> {
    assert!(matches!(style, 3 | 5));
    assert!(dib.len() >= 40);
    let mut record = Vec::with_capacity(10 + dib.len());
    record.extend_from_slice(&0u32.to_le_bytes());
    record.extend_from_slice(&0x0142u16.to_le_bytes());
    record.extend_from_slice(&style.to_le_bytes());
    record.extend_from_slice(dib);
    assert_eq!(record.len() % 2, 0);
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

fn wmf_mono_pattern_dib(image_size: u32, palette: [u32; 2]) -> Vec<u8> {
    let mut source = pattern_dib(8, 8, 1, image_size);
    for row in 0..8 {
        source[40 + row * 4] = 0xaa;
    }
    let mut dib = Vec::with_capacity(source.len() + 8);
    dib.extend_from_slice(&source[..40]);
    for color in palette {
        dib.extend_from_slice(&color.to_le_bytes());
    }
    dib.extend_from_slice(&source[40..]);
    dib
}

fn wmf_pattern_patblt(brush: Vec<u8>, rectangle: [i16; 4]) -> Vec<u8> {
    const PATCOPY: u32 = 0x00f0_0021;
    let [x, y, width, height] = rectangle;
    wmf(
        &[
            wmf_record(0x0103, &[8]),
            wmf_record(0x020c, &[48, 96]),
            wmf_record(0x020e, &[48, 96]),
            brush,
            wmf_record(0x012d, &[0]),
            wmf_patblt_record(PATCOPY, x, y, width, height),
        ],
        96,
        48,
    )
}

#[test]
fn wmf_pattern_brushes_admit_windows_layouts_and_charge_tile_pixels() {
    for image_size in [0u32, 32] {
        let dib = wmf_mono_pattern_dib(image_size, [0x0000_0000, 0x00ff_ffff]);
        let record = wmf_pattern_brush_record(3, &dib);
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            64
        );
        let draw = [
            record,
            wmf_record(0x012d, &[0]),
            wmf_patblt_record(0x00f0_0021, 8, 8, 16, 16),
        ];
        assert_eq!(inspect(&wmf(&draw, 96, 48)).unwrap().primitive_work, 68);
    }
    for (top_down, image_size) in [(false, 0u32), (true, 48)] {
        let dib = dib_crop_pattern(top_down, image_size);
        let record = wmf_pattern_brush_record(5, &dib);
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            16
        );
        let draw = [
            record,
            wmf_record(0x012d, &[0]),
            wmf_patblt_record(0x00f0_0021, 8, 8, 16, 16),
        ];
        assert_eq!(inspect(&wmf(&draw, 96, 48)).unwrap().primitive_work, 20);
    }
}

#[test]
fn wmf_pattern_brushes_reject_invalid_layouts_types_and_lifecycles() {
    let dib = dib_crop_pattern(false, 48);
    let base = wmf_pattern_brush_record(5, &dib);
    let dib_offset = 10usize;
    let mut invalid = Vec::new();

    for style in [0u32, 1, 2, 4, 6, 0x0100_0005] {
        let mut record = base.clone();
        put32(&mut record, 6, style);
        invalid.push(record);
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
        let mut record = base.clone();
        put32(&mut record, dib_offset + offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(12usize, 2u16), (14, 1)] {
        let mut record = base.clone();
        put16(&mut record, dib_offset + offset, value);
        invalid.push(record);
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
        let mut record = mono.clone();
        put32(&mut record, dib_offset + offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(12usize, 2u16), (14, 24)] {
        let mut record = mono.clone();
        put16(&mut record, dib_offset + offset, value);
        invalid.push(record);
    }
    let mut reserved_palette = mono.clone();
    put32(&mut reserved_palette, dib_offset + 44, 0x0100_0000);
    invalid.push(reserved_palette);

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
    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }

    let brush = wmf_pattern_brush_record(5, &dib_crop_pattern(false, 0));
    assert!(inspect(&wmf(
        &[
            brush.clone(),
            wmf_record(0x012d, &[0]),
            wmf_record(0x01f0, &[0]),
        ],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&wmf(
        &[
            brush.clone(),
            wmf_record(0x012d, &[0]),
            wmf_record(0x001e, &[]),
            wmf_record(0x012d, &[0x8000]),
            wmf_record(0x01f0, &[0]),
        ],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&wmf(
        &[
            brush.clone(),
            wmf_record(0x012d, &[0]),
            wmf_record(0x012d, &[0x8000]),
            wmf_record(0x01f0, &[0]),
        ],
        96,
        48
    ))
    .is_ok());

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
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    let over = wmf_pattern_brush_record(5, &pattern_dib(257, 128, 24, 0));
    assert!(inspect(&wmf(&[over], 1, 1)).is_err());
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = wmf_pattern_brush_record(5, &pattern_dib(width, height, 24, 0));
        assert!(inspect(&wmf(&[oversized], 1, 1)).is_err());
    }

    let repeated_dib = pattern_dib(200, 100, 24, 0);
    let first = wmf_pattern_brush_record(5, &repeated_dib);
    let second = wmf_pattern_brush_record(5, &repeated_dib);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&first), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&wmf(&[first, second], 1, 1)).is_err());

    let dib = wmf_mono_pattern_dib(0, [0x0000_0000, 0x00ff_ffff]);
    let balanced = wmf_pattern_brush_record(3, &dib);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&balanced), 1024, 1024))
            .unwrap()
            .primitive_work,
        64
    );
    assert!(inspect(&wmf(&[balanced], 1025, 1024)).is_err());
}

#[cfg(windows)]
#[test]
fn real_wmf_pattern_brushes_render_monochrome_and_color_tiles_in_private_memory() {
    for image_size in [0u32, 32] {
        let dib = wmf_mono_pattern_dib(image_size, [0x0000_0000, 0x00ff_ffff]);
        let brush = wmf_pattern_brush_record(3, &dib);
        let pixels = super::decode(&wmf_pattern_patblt(brush, [8, 8, 16, 16]))
            .unwrap()
            .to_rgba8();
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
        for point in [(7u32, 8u32), (24, 8), (8, 7), (8, 24)] {
            assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
        }
    }

    let swapped = wmf_mono_pattern_dib(0, [0x00ff_ffff, 0x0000_0000]);
    let brush = wmf_pattern_brush_record(3, &swapped);
    let pixels = super::decode(&wmf_pattern_patblt(brush, [8, 8, 16, 16]))
        .unwrap()
        .to_rgba8();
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
            let pixels = super::decode(&wmf_pattern_patblt(brush, [8, 8, 16, 16]))
                .unwrap()
                .to_rgba8();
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

fn wmf_create_pattern_brush_record(
    bitmap_type: i16,
    width: i16,
    height: i16,
    width_bytes: i16,
    planes: u8,
    bits_pixel: u8,
    pattern: &[u8],
) -> Vec<u8> {
    let mut record = vec![0u8; 42];
    put16(&mut record, 4, 0x01f9);
    record[16..42].fill(0xa5);
    put16(&mut record, 6, bitmap_type as u16);
    put16(&mut record, 8, width as u16);
    put16(&mut record, 10, height as u16);
    put16(&mut record, 12, width_bytes as u16);
    record[14] = planes;
    record[15] = bits_pixel;
    record.extend_from_slice(pattern);
    assert_eq!(record.len() % 2, 0);
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

fn wmf_create_pattern_brush(width: i16, height: i16, width_bytes: i16, pattern: &[u8]) -> Vec<u8> {
    wmf_create_pattern_brush_record(0, width, height, width_bytes, 1, 1, pattern)
}

fn wmf_create_pattern_patblt(brush: Vec<u8>, rectangle: [i16; 4], with_palette: bool) -> Vec<u8> {
    const PATCOPY: u32 = 0x00f0_0021;
    let [x, y, width, height] = rectangle;
    let mut records = vec![
        wmf_record(0x0103, &[8]),
        wmf_record(0x020c, &[48, 96]),
        wmf_record(0x020e, &[48, 96]),
        wmf_record(0x0201, &[0x00ff, 0]),
        wmf_record(0x0209, &[0, 0x00ff]),
        brush,
    ];
    if with_palette {
        records.push(wmf_palette_create(2, 0));
        records.push(wmf_palette_select(1));
    }
    records.push(wmf_record(0x012d, &[0]));
    records.push(wmf_patblt_record(PATCOPY, x, y, width, height));
    wmf(&records, 96, 48)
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
    assert!(inspect(&wmf(
        &[
            brush.clone(),
            wmf_record(0x012d, &[0]),
            wmf_record(0x01f0, &[0]),
        ],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&wmf(
        &[
            brush.clone(),
            wmf_record(0x012d, &[0]),
            wmf_record(0x001e, &[]),
            wmf_record(0x012d, &[0x8000]),
            wmf_record(0x01f0, &[0]),
        ],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&wmf(
        &[
            brush.clone(),
            wmf_record(0x012d, &[0]),
            wmf_record(0x012d, &[0x8000]),
            wmf_record(0x01f0, &[0]),
        ],
        96,
        48
    ))
    .is_ok());
    assert!(inspect(&wmf(
        &[
            brush,
            wmf_palette_create(2, 0),
            wmf_palette_select(1),
            wmf_record(0x012d, &[0]),
        ],
        96,
        48
    ))
    .is_ok());
}

#[test]
fn wmf_create_pattern_brush_rejects_noncanonical_layouts_fields_and_limits() {
    let base = wmf_create_pattern_brush(8, 8, 2, &[0; 16]);
    let mut invalid = Vec::new();
    for (offset, value) in [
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
    ] {
        let mut record = base.clone();
        put16(&mut record, offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(14usize, 0u8), (14, 2), (15, 0), (15, 4), (15, 8), (15, 24)] {
        let mut record = base.clone();
        record[offset] = value;
        invalid.push(record);
    }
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
    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }

    let maximum = wmf_create_pattern_brush(256, 128, 32, &[0; 32 * 128]);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    assert!(inspect(&wmf(&[maximum.clone(), maximum], 1, 1)).is_err());
    let over = wmf_create_pattern_brush(257, 128, 34, &[0; 34 * 128]);
    assert!(inspect(&wmf(&[over], 1, 1)).is_err());
    for (width, height, width_bytes) in [(4097i16, 1i16, 514i16), (1, 4097, 2)] {
        let oversized = wmf_create_pattern_brush(
            width,
            height,
            width_bytes,
            &vec![0; width_bytes as usize * height as usize],
        );
        assert!(inspect(&wmf(&[oversized], 1, 1)).is_err());
    }

    let balanced = wmf_create_pattern_brush(8, 8, 2, &[0; 16]);
    assert!(inspect(&wmf(std::slice::from_ref(&balanced), 1024, 1024)).is_ok());
    assert!(inspect(&wmf(&[balanced], 1025, 1024)).is_err());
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
            let pixels = super::decode(&wmf_create_pattern_patblt(
                brush,
                [8, 8, 16, 16],
                with_palette,
            ))
            .unwrap()
            .to_rgba8();
            assert_eq!(pixels.dimensions(), (96, 48));
            for y in 8u32..24 {
                for x in 8u32..24 {
                    assert_eq!(pixels.get_pixel(x, y).0, expected);
                }
            }
            for point in [(7u32, 8u32), (24, 8), (8, 7), (8, 24)] {
                assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
            }
        }

        let brush = wmf_create_pattern_brush(8, 8, 2, &[0xaa; 16]);
        let pixels = super::decode(&wmf_create_pattern_patblt(
            brush,
            [8, 8, 16, 16],
            with_palette,
        ))
        .unwrap()
        .to_rgba8();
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
        let pixels = super::decode(&wmf_create_pattern_patblt(
            brush,
            [8, 8, 16, 4],
            with_palette,
        ))
        .unwrap()
        .to_rgba8();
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
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&record), 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
    assert!(inspect(&recorded_frame_wmf(&[record], [0, 0, 96, 48])).is_ok());
    for payload in [&[0, 0][..], &[0, 0, 0, 0][..]] {
        let invalid = wmf_byte_record(0x0105, payload);
        assert!(inspect(&wmf(&[invalid], 96, 48)).is_err());
    }
}

#[cfg(windows)]
#[test]
fn real_wmf_setrelabs_leaves_private_memory_pixels_unchanged() {
    let baseline = super::decode(&red_wmf()).unwrap().to_rgba8();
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
    let pixels = super::decode(&wmf(&placeable_records, 96, 48))
        .unwrap()
        .to_rgba8();
    assert_eq!(pixels.as_raw(), baseline.as_raw());

    let bounds = [0, 0, 96, 48];
    let ordinary = recorded_frame_wmf(&drawing_records, bounds);
    let ordinary_pixels = super::decode(&ordinary).unwrap().to_rgba8();
    assert_eq!(ordinary_pixels.as_raw(), baseline.as_raw());
}

fn wmf_font_record(face: &[u8]) -> Vec<u8> {
    assert!(face.len() < 32);
    let mut record = Vec::with_capacity(56);
    record.extend_from_slice(&0u32.to_le_bytes());
    record.extend_from_slice(&0x02fbu16.to_le_bytes());
    for value in [-24i16, 0, 0, 0, 400] {
        record.extend_from_slice(&value.to_le_bytes());
    }
    record.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0]);
    record.extend_from_slice(face);
    record.resize(56, 0);
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

fn wmf_text_out_record(x: i16, y: i16, text: &[u8]) -> Vec<u8> {
    assert!(u16::try_from(text.len()).is_ok());
    let mut record = Vec::with_capacity(12 + text.len() + text.len() % 2);
    record.extend_from_slice(&0u32.to_le_bytes());
    record.extend_from_slice(&0x0521u16.to_le_bytes());
    record.extend_from_slice(&(text.len() as u16).to_le_bytes());
    record.extend_from_slice(text);
    if !text.len().is_multiple_of(2) {
        record.push(0);
    }
    record.extend_from_slice(&y.to_le_bytes());
    record.extend_from_slice(&x.to_le_bytes());
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

fn wmf_ext_text_out_record(
    x: i16,
    y: i16,
    options: u16,
    rectangle: Option<[i16; 4]>,
    text: &[u8],
) -> Vec<u8> {
    assert!(u16::try_from(text.len()).is_ok());
    let mut record = Vec::with_capacity(14 + 8 + text.len() + text.len() % 2);
    record.extend_from_slice(&0u32.to_le_bytes());
    record.extend_from_slice(&0x0a32u16.to_le_bytes());
    record.extend_from_slice(&y.to_le_bytes());
    record.extend_from_slice(&x.to_le_bytes());
    record.extend_from_slice(&(text.len() as u16).to_le_bytes());
    record.extend_from_slice(&options.to_le_bytes());
    if let Some(rectangle) = rectangle {
        for value in rectangle {
            record.extend_from_slice(&value.to_le_bytes());
        }
    }
    record.extend_from_slice(text);
    if !text.len().is_multiple_of(2) {
        record.push(0);
    }
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

fn wmf_ext_text_out_dx_record(
    x: i16,
    y: i16,
    options: u16,
    rectangle: Option<[i16; 4]>,
    text: &[u8],
    dx: &[i16],
) -> Vec<u8> {
    assert_eq!(dx.len(), text.len());
    let mut record = wmf_ext_text_out_record(x, y, options, rectangle, text);
    for value in dx {
        record.extend_from_slice(&value.to_le_bytes());
    }
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

fn wmf_with_text_font(
    font: Vec<u8>,
    background_mode: u16,
    background: u32,
    text: Vec<u8>,
) -> Vec<u8> {
    wmf_with_text_font_and_spacing(font, background_mode, background, &[], text)
}

fn wmf_with_text_font_and_spacing(
    font: Vec<u8>,
    background_mode: u16,
    background: u32,
    spacing: &[Vec<u8>],
    text: Vec<u8>,
) -> Vec<u8> {
    let mut records = vec![
        wmf_record(0x0103, &[8]),
        wmf_record(0x020c, &[48, 96]),
        wmf_record(0x020e, &[48, 96]),
        font,
        wmf_record(0x012d, &[0]),
        wmf_record(0x0209, &[0x00ff, 0]),
        wmf_record(0x0201, &[background as u16, (background >> 16) as u16]),
        wmf_record(0x0102, &[background_mode]),
    ];
    records.extend(spacing.iter().cloned());
    records.push(text);
    wmf(&records, 96, 48)
}

#[test]
fn wmf_text_records_admit_bounded_fonts_strings_and_work() {
    let font = wmf_font_record(b"Arial");
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&font), 96, 48))
            .unwrap()
            .primitive_work,
        8
    );
    for stock_font in 0x800a..=0x8011 {
        assert!(inspect(&wmf(&[wmf_record(0x012d, &[stock_font])], 96, 48)).is_ok());
    }
    let mut charset_and_pitch = font.clone();
    charset_and_pitch[19] = 0xff;
    charset_and_pitch[23] = 0xff;
    assert!(inspect(&wmf(&[charset_and_pitch], 96, 48)).is_ok());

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
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&rotating), 96, 48))
                .unwrap()
                .primitive_work,
            8
        );
    }

    let text = wmf_text_out_record(i16::MIN, i16::MAX, b"Ab9");
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&text), 96, 48))
            .unwrap()
            .primitive_work,
        20
    );
    assert_eq!(
        inspect(&wmf(
            &[font.clone(), wmf_record(0x012d, &[0]), text.clone()],
            96,
            48
        ))
        .unwrap()
        .primitive_work,
        28
    );

    for (options, rectangle) in [
        (0u16, None),
        (2, Some([8, 8, 80, 40])),
        (4, Some([i16::MIN, i16::MIN, i16::MAX, i16::MAX])),
        (6, Some([8, 8, 80, 40])),
    ] {
        let record = wmf_ext_text_out_record(10, 12, options, rectangle, b"Ab9");
        assert_eq!(inspect(&wmf(&[record], 96, 48)).unwrap().primitive_work, 20);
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
            assert_eq!(
                inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .primitive_work,
                8 + 4 * text.len()
            );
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
    let mut bad_text = valid.clone();
    bad_text[15] = 0x01;
    invalid.push(bad_text);
    let mut del_text = valid;
    del_text[16] = 0x7f;
    invalid.push(del_text);

    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
}

#[test]
fn wmf_text_records_reject_invalid_fonts_layouts_and_lifecycles() {
    let font = wmf_font_record(b"Arial");
    let mut invalid = Vec::new();
    for (offset, value) in [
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
    ] {
        let mut record = font.clone();
        put16(&mut record, offset, value as u16);
        invalid.push(record);
    }
    for (offset, value) in [
        (16usize, 2u8),
        (17, 2),
        (18, 2),
        (20, 10),
        (21, 0x04),
        (21, 0xc0),
        (22, 6),
        (24, 1),
    ] {
        let mut record = font.clone();
        record[offset] = value;
        invalid.push(record);
    }
    let mut unterminated = font.clone();
    unterminated[24..56].fill(b'X');
    invalid.push(unterminated);
    let mut after_terminator = font.clone();
    after_terminator[30] = b'X';
    invalid.push(after_terminator);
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
    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }

    assert!(inspect(&wmf(
        &[
            font.clone(),
            wmf_record(0x012d, &[0]),
            wmf_record(0x01f0, &[0]),
        ],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&wmf(
        &[
            font.clone(),
            wmf_record(0x012d, &[0]),
            wmf_record(0x001e, &[]),
            wmf_record(0x012d, &[0x800d]),
            wmf_record(0x01f0, &[0]),
        ],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&wmf(
        &[
            font.clone(),
            wmf_record(0x012d, &[0]),
            wmf_record(0x012d, &[0x800d]),
            wmf_record(0x01f0, &[0]),
        ],
        96,
        48
    ))
    .is_ok());
    assert!(inspect(&wmf(&[wmf_record(0x012d, &[0x8009])], 96, 48)).is_err());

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
        let mut record = ext.clone();
        put16(&mut record, 12, options);
        invalid_text.push(record);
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
    for record in invalid_text {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
}

#[test]
fn wmf_text_records_enforce_aggregate_and_joint_work_limits() {
    let long = wmf_text_out_record(0, 0, &vec![b'A'; 4096]);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&long), 64, 48))
            .unwrap()
            .primitive_work,
        16392
    );
    assert!(inspect(&wmf(&[long.clone(), long], 64, 48)).is_err());
    let long_text = vec![b'A'; 4096];
    let long_dx = vec![1i16; 4096];
    let long_dx_record = wmf_ext_text_out_dx_record(0, 0, 0, None, &long_text, &long_dx);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&long_dx_record), 64, 48))
            .unwrap()
            .primitive_work,
        16392
    );
    assert!(inspect(&wmf(&[long_dx_record.clone(), long_dx_record], 64, 48)).is_err());

    let medium = wmf_text_out_record(0, 0, &vec![b'A'; 2048]);
    assert_eq!(
        inspect(&wmf(
            &[medium.clone(), medium.clone(), medium.clone()],
            48,
            48
        ))
        .unwrap()
        .primitive_work,
        24600
    );
    assert!(inspect(&wmf(
        &[medium.clone(), medium.clone(), medium.clone(), medium],
        48,
        48
    ))
    .is_err());

    let wide = wmf_text_out_record(0, 0, &vec![b'A'; 1024]);
    assert!(inspect(&wmf(&[wide], 1024, 16)).is_err());
}

#[cfg(windows)]
#[test]
fn real_wmf_text_records_render_in_private_memory() {
    let font = wmf_font_record(b"Arial");
    let plain = wmf_with_text_font(font.clone(), 2, 0, wmf_text_out_record(10, 12, b"ABCD"));
    let pixels = super::decode(&plain).unwrap().to_rgba8();
    assert_eq!(pixels.dimensions(), (96, 48));
    assert!(
        pixels
            .pixels()
            .filter(|pixel| pixel.0[3] != 0 && pixel.0[0] > pixel.0[1])
            .count()
            >= 8
    );

    let opaque = wmf_with_text_font(
        font,
        1,
        0x0000_ff00,
        wmf_ext_text_out_record(10, 12, 2, Some([8, 8, 80, 40]), b"Hg"),
    );
    let pixels = super::decode(&opaque).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(78, 38).0, [0, 255, 0, 255]);
    assert_eq!(pixels.get_pixel(7, 8).0, [0, 0, 0, 0]);
    assert!(
        pixels
            .enumerate_pixels()
            .filter(|(x, y, pixel)| {
                (8..80).contains(x)
                    && (8..40).contains(y)
                    && pixel.0[3] != 0
                    && pixel.0[0] > pixel.0[1]
                    && pixel.0[0] > pixel.0[2]
            })
            .count()
            >= 5
    );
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
        let pixels = super::decode(&wmf_with_text_font(font, 1, 0, text))
            .unwrap()
            .to_rgba8();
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
    let plain = super::decode(&wmf_with_text_font(
        font.clone(),
        1,
        0,
        wmf_ext_text_out_record(10, 12, 0, None, b"Ab9"),
    ))
    .unwrap()
    .to_rgba8();
    let dx = super::decode(&wmf_with_text_font(
        font.clone(),
        1,
        0,
        wmf_ext_text_out_dx_record(10, 12, 0, None, b"Ab9", &[10, 14, 12]),
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(dx.dimensions(), (96, 48));
    assert_ne!(dx.as_raw(), plain.as_raw());
    assert!(
        dx.pixels()
            .filter(|pixel| {
                pixel.0[3] != 0 && pixel.0[0] > pixel.0[1] && pixel.0[0] > pixel.0[2]
            })
            .count()
            >= 8
    );
    let zeros = super::decode(&wmf_with_text_font(
        font.clone(),
        1,
        0,
        wmf_ext_text_out_dx_record(10, 12, 0, None, b"Ab9", &[0, 0, 0]),
    ))
    .unwrap()
    .to_rgba8();
    assert_ne!(zeros.as_raw(), plain.as_raw());
    assert_ne!(zeros.as_raw(), dx.as_raw());

    let opaque = super::decode(&wmf_with_text_font(
        font.clone(),
        1,
        0x0000_ff00,
        wmf_ext_text_out_dx_record(10, 12, 2, Some([8, 8, 80, 40]), b"Ab9", &[10, 14, 12]),
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(opaque.get_pixel(78, 38).0, [0, 255, 0, 255]);
    assert_eq!(opaque.get_pixel(7, 8).0, [0, 0, 0, 0]);
    assert!(
        opaque
            .enumerate_pixels()
            .filter(|(x, y, pixel)| {
                (8..80).contains(x)
                    && (8..40).contains(y)
                    && pixel.0[3] != 0
                    && pixel.0[0] > pixel.0[1]
                    && pixel.0[0] > pixel.0[2]
            })
            .count()
            >= 5
    );

    let clipped = super::decode(&wmf_with_text_font(
        font.clone(),
        1,
        0,
        wmf_ext_text_out_dx_record(10, 12, 4, Some([20, 8, 60, 40]), b"Ab9", &[10, 14, 12]),
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(
        clipped
            .enumerate_pixels()
            .filter(|(x, y, pixel)| *x < 20 && (8..40).contains(y) && pixel.0[3] != 0)
            .count(),
        0
    );
    assert!(
        clipped
            .enumerate_pixels()
            .filter(|(x, y, pixel)| {
                (20..60).contains(x)
                    && (8..40).contains(y)
                    && pixel.0[3] != 0
                    && pixel.0[0] > pixel.0[1]
                    && pixel.0[0] > pixel.0[2]
            })
            .count()
            >= 5
    );

    let ordinary = super::decode(&recorded_frame_wmf(
        &[
            font,
            wmf_record(0x012d, &[0]),
            wmf_record(0x0209, &[0x00ff, 0]),
            wmf_record(0x0201, &[0, 0]),
            wmf_record(0x0102, &[1]),
            wmf_ext_text_out_dx_record(10, 12, 0, None, b"Ab9", &[10, 14, 12]),
        ],
        [0, 0, 96, 48],
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(ordinary, dx);
}

#[cfg(windows)]
#[test]
fn real_wmf_text_spacing_changes_text_and_preserves_ext_text_out_state() {
    let font = wmf_font_record(b"Arial");
    let text = b"A B C D";
    let character_extra = || wmf_record(0x0108, &[5]);
    let justification = || wmf_record(0x020a, &[3, 12]);
    let baseline = super::decode(&wmf_with_text_font_and_spacing(
        font.clone(),
        1,
        0,
        &[],
        wmf_text_out_record(10, 12, text),
    ))
    .unwrap()
    .to_rgba8();
    let extra = super::decode(&wmf_with_text_font_and_spacing(
        font.clone(),
        1,
        0,
        &[character_extra()],
        wmf_text_out_record(10, 12, text),
    ))
    .unwrap()
    .to_rgba8();
    let justified = super::decode(&wmf_with_text_font_and_spacing(
        font.clone(),
        1,
        0,
        &[justification()],
        wmf_text_out_record(10, 12, text),
    ))
    .unwrap()
    .to_rgba8();
    let combined = super::decode(&wmf_with_text_font_and_spacing(
        font.clone(),
        1,
        0,
        &[character_extra(), justification()],
        wmf_text_out_record(10, 12, text),
    ))
    .unwrap()
    .to_rgba8();
    for pixels in [&baseline, &extra, &justified, &combined] {
        assert_eq!(pixels.dimensions(), (96, 48));
        assert!(
            pixels
                .pixels()
                .filter(|pixel| pixel.0[3] != 0
                    && pixel.0[0] > pixel.0[1]
                    && pixel.0[0] > pixel.0[2])
                .count()
                >= 8
        );
    }
    assert_ne!(extra.as_raw(), baseline.as_raw());
    assert_ne!(justified.as_raw(), baseline.as_raw());
    assert_ne!(combined.as_raw(), baseline.as_raw());
    assert_ne!(combined.as_raw(), extra.as_raw());
    assert_ne!(combined.as_raw(), justified.as_raw());

    let ext_text = || wmf_ext_text_out_dx_record(10, 12, 2, Some([8, 8, 80, 40]), text, &[14; 7]);
    let ext = super::decode(&wmf_with_text_font_and_spacing(
        font.clone(),
        1,
        0x0000_ff00,
        &[],
        ext_text(),
    ))
    .unwrap()
    .to_rgba8();
    let ext_extra = super::decode(&wmf_with_text_font_and_spacing(
        font,
        1,
        0x0000_ff00,
        &[character_extra()],
        ext_text(),
    ))
    .unwrap()
    .to_rgba8();
    let ext_combined = super::decode(&wmf_with_text_font_and_spacing(
        wmf_font_record(b"Arial"),
        1,
        0x0000_ff00,
        &[character_extra(), justification()],
        ext_text(),
    ))
    .unwrap()
    .to_rgba8();
    assert_ne!(ext_extra.as_raw(), ext.as_raw());
    assert_ne!(ext_combined.as_raw(), ext.as_raw());
    for pixels in [&ext, &ext_extra, &ext_combined] {
        assert_eq!(pixels.dimensions(), (96, 48));
        assert_eq!(pixels.get_pixel(78, 38).0, [0, 255, 0, 255]);
        assert_eq!(pixels.get_pixel(7, 8).0, [0, 0, 0, 0]);
        assert!(
            pixels
                .enumerate_pixels()
                .filter(|(x, y, pixel)| {
                    (8..80).contains(x)
                        && (8..40).contains(y)
                        && pixel.0[3] != 0
                        && pixel.0[0] > pixel.0[1]
                        && pixel.0[0] > pixel.0[2]
                })
                .count()
                >= 5
        );
    }
}

#[derive(Clone, Copy, Debug)]
enum EmfFontLayout {
    Short,
    Panose,
    ExDv(usize),
}

fn emf_font_variant_record(face: &str, layout: EmfFontLayout) -> Vec<u8> {
    let length = match layout {
        EmfFontLayout::Short => 104,
        EmfFontLayout::Panose => 332,
        EmfFontLayout::ExDv(axes) => {
            assert!(axes <= 16, "EMF design vector exceeds 16 axes");
            368 + axes * 4
        }
    };
    let mut record = vec![0; length];
    put32(&mut record, 0, 82);
    put32(&mut record, 4, length as u32);
    put32(&mut record, 8, 1);
    put32(&mut record, 12, (-24i32) as u32);
    put32(&mut record, 16, 0);
    put32(&mut record, 20, 0);
    put32(&mut record, 24, 0);
    put32(&mut record, 28, 400);
    let fields: &[(usize, usize, &str)] = match layout {
        EmfFontLayout::Short => &[(40, 32, face)],
        EmfFontLayout::Panose => &[(40, 32, face), (104, 64, "Arial"), (232, 32, "Regular")],
        EmfFontLayout::ExDv(_) => &[
            (40, 32, face),
            (104, 64, "Arial"),
            (232, 32, "Regular"),
            (296, 32, "Latin"),
        ],
    };
    for &(offset, units, text) in fields {
        let mut count = 0usize;
        for unit in text.encode_utf16() {
            assert!(count < units, "EMF font field exceeds fixed capacity");
            put16(&mut record, offset + count * 2, unit);
            count += 1;
        }
        assert!(count < units, "EMF font field needs a NUL terminator");
    }
    match layout {
        EmfFontLayout::Short => {}
        EmfFontLayout::Panose => {
            put32(&mut record, 296, 0x0001_0000);
            put32(&mut record, 300, 400);
            record[312..316].copy_from_slice(b"ABCD");
            put32(&mut record, 316, 0x0409);
            record[320..330].copy_from_slice(&[2, 11, 6, 3, 2, 2, 4, 2, 2, 4]);
            record[330..332].copy_from_slice(&[0xa5, 0x5a]);
        }
        EmfFontLayout::ExDv(axes) => {
            put32(&mut record, 360, 0x0800_7664);
            put32(&mut record, 364, axes as u32);
            for index in 0..axes {
                put32(&mut record, 368 + index * 4, (100 + index as i32) as u32);
            }
        }
    }
    record
}

fn emf_font_record(face: &str) -> Vec<u8> {
    emf_font_variant_record(face, EmfFontLayout::ExDv(0))
}

fn emf_color_space_record(handle: u32, wide: bool, color_space: u32, intent: u32) -> Vec<u8> {
    let metadata_size = if wide { 588 } else { 328 };
    let mut record = vec![
        0;
        if wide {
            12 + metadata_size + 8
        } else {
            12 + metadata_size
        }
    ];
    put32(&mut record, 0, if wide { 122 } else { 99 });
    let record_size = record.len() as u32;
    put32(&mut record, 4, record_size);
    put32(&mut record, 8, handle);
    put32(&mut record, 12, 0x5053_4f43);
    put32(&mut record, 16, 0x0000_0400);
    put32(&mut record, 20, metadata_size as u32);
    put32(&mut record, 24, color_space);
    put32(&mut record, 28, intent);
    record
}

fn emf_ext_text_out_record_bytes(
    kind: u32,
    x: i32,
    y: i32,
    text: &[u8],
    options: u32,
    rectangle: Option<[i32; 4]>,
    advances: &[i32],
) -> Vec<u8> {
    let unit = match kind {
        83 => 1,
        84 => 2,
        _ => panic!("ext-text fixture kind"),
    };
    assert_eq!(text.len() % unit, 0);
    let count = text.len() / unit;
    assert_eq!(
        advances.len(),
        count * if options & 0x2000 != 0 { 2 } else { 1 }
    );
    let string_end = 76 + text.len();
    let dx_offset = (string_end + 3) & !3;
    let mut record = vec![0; dx_offset + advances.len() * 4];
    put32(&mut record, 0, kind);
    let size = record.len() as u32;
    put32(&mut record, 4, size);
    for (index, value) in [8, 8, 80, 40].into_iter().enumerate() {
        put32(&mut record, 8 + index * 4, value as u32);
    }
    put32(&mut record, 24, 1);
    put32(&mut record, 28, 23.325f32.to_bits());
    put32(&mut record, 32, 23.325f32.to_bits());
    put32(&mut record, 36, x as u32);
    put32(&mut record, 40, y as u32);
    put32(&mut record, 44, count as u32);
    put32(&mut record, 48, 76);
    put32(&mut record, 52, options);
    for (index, value) in rectangle.unwrap_or([-1; 4]).into_iter().enumerate() {
        put32(&mut record, 56 + index * 4, value as u32);
    }
    put32(&mut record, 72, dx_offset as u32);
    record[76..string_end].copy_from_slice(text);
    for (index, advance) in advances.iter().enumerate() {
        put32(&mut record, dx_offset + index * 4, *advance as u32);
    }
    record
}

fn emf_ext_text_out_record(
    x: i32,
    y: i32,
    options: u32,
    rectangle: Option<[i32; 4]>,
    text: &str,
) -> Vec<u8> {
    let units = text
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    let advances = (0..text.encode_utf16().count())
        .map(|index| 15 - (index % 3) as i32)
        .collect::<Vec<_>>();
    emf_ext_text_out_record_bytes(84, x, y, &units, options, rectangle, &advances)
}

fn emf_ext_text_out_ansi_record(
    x: i32,
    y: i32,
    options: u32,
    rectangle: Option<[i32; 4]>,
    text: &[u8],
) -> Vec<u8> {
    let advances = (0..text.len())
        .map(|index| 15 - (index % 3) as i32)
        .collect::<Vec<_>>();
    emf_ext_text_out_record_bytes(83, x, y, text, options, rectangle, &advances)
}

type EmfPolyTextOwnedEntry = (i32, i32, u32, Option<[i32; 4]>, Vec<u8>);
type EmfPolyTextAdvanceEntry = (i32, i32, u32, Option<[i32; 4]>, Vec<u8>, Vec<i32>);
type EmfPolyTextUnicodeEntry<'a> = (i32, i32, u32, Option<[i32; 4]>, &'a str);
type EmfPolyTextAnsiEntry<'a> = (i32, i32, u32, Option<[i32; 4]>, &'a [u8]);

fn emf_poly_text_out_record_with_advances(
    kind: u32,
    entries: &[EmfPolyTextAdvanceEntry],
) -> Vec<u8> {
    let unit = match kind {
        96 => 1,
        97 => 2,
        _ => panic!("poly-text fixture kind"),
    };
    let entries_end = 40 + entries.len() * 40;
    let mut string_offsets = Vec::with_capacity(entries.len());
    let mut string_cursor = entries_end;
    for (_, _, _, _, text, _) in entries {
        assert!(!text.is_empty());
        assert_eq!(text.len() % unit, 0);
        string_cursor = (string_cursor + unit - 1) & !(unit - 1);
        string_offsets.push(string_cursor);
        string_cursor += text.len();
    }
    let mut dx_offsets = Vec::with_capacity(entries.len());
    let mut dx_cursor = (string_cursor + 3) & !3;
    for (_, _, options, _, text, advances) in entries {
        let count = text.len() / unit;
        assert_eq!(
            advances.len(),
            count * if options & 0x2000 != 0 { 2 } else { 1 }
        );
        dx_offsets.push(dx_cursor);
        dx_cursor += advances.len() * 4;
    }

    let mut record = vec![0; dx_cursor];
    put32(&mut record, 0, kind);
    let size = record.len() as u32;
    put32(&mut record, 4, size);
    for (index, value) in [8, 8, 80, 40].into_iter().enumerate() {
        put32(&mut record, 8 + index * 4, value as u32);
    }
    put32(&mut record, 24, 1);
    put32(&mut record, 28, 23.325f32.to_bits());
    put32(&mut record, 32, 23.325f32.to_bits());
    put32(&mut record, 36, entries.len() as u32);

    for (index, (x, y, options, rectangle, text, advances)) in entries.iter().enumerate() {
        let offset = 40 + index * 40;
        put32(&mut record, offset, *x as u32);
        put32(&mut record, offset + 4, *y as u32);
        put32(&mut record, offset + 8, (text.len() / unit) as u32);
        put32(&mut record, offset + 12, string_offsets[index] as u32);
        put32(&mut record, offset + 16, *options);
        for (rect_index, value) in rectangle.unwrap_or([-1; 4]).into_iter().enumerate() {
            put32(&mut record, offset + 20 + rect_index * 4, value as u32);
        }
        put32(&mut record, offset + 36, dx_offsets[index] as u32);
        record[string_offsets[index]..string_offsets[index] + text.len()].copy_from_slice(text);
        for (advance_index, advance) in advances.iter().enumerate() {
            put32(
                &mut record,
                dx_offsets[index] + advance_index * 4,
                *advance as u32,
            );
        }
    }
    record
}

fn emf_poly_text_out_record_bytes(kind: u32, entries: &[EmfPolyTextOwnedEntry]) -> Vec<u8> {
    let unit = match kind {
        96 => 1,
        97 => 2,
        _ => panic!("poly-text fixture kind"),
    };
    let encoded = entries
        .iter()
        .enumerate()
        .map(|(index, (x, y, options, rectangle, text))| {
            let advances = (0..text.len() / unit)
                .map(|character| 12 + ((index + character) % 3) as i32)
                .collect();
            (*x, *y, *options, *rectangle, text.clone(), advances)
        })
        .collect::<Vec<_>>();
    emf_poly_text_out_record_with_advances(kind, &encoded)
}

fn emf_poly_text_out_record(entries: &[EmfPolyTextUnicodeEntry<'_>]) -> Vec<u8> {
    let encoded: Vec<EmfPolyTextOwnedEntry> = entries
        .iter()
        .map(|(x, y, options, rectangle, text)| {
            let bytes = text
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>();
            (*x, *y, *options, *rectangle, bytes)
        })
        .collect();
    emf_poly_text_out_record_bytes(97, &encoded)
}

fn emf_poly_text_out_ansi_record(entries: &[EmfPolyTextAnsiEntry<'_>]) -> Vec<u8> {
    let encoded: Vec<EmfPolyTextOwnedEntry> = entries
        .iter()
        .map(|(x, y, options, rectangle, text)| (*x, *y, *options, *rectangle, text.to_vec()))
        .collect();
    emf_poly_text_out_record_bytes(96, &encoded)
}

fn emf_small_text_out_record_bytes(options: u32, text: &[u8], count: usize) -> Vec<u8> {
    let no_rectangle = options & 0x0100 != 0;
    let header = if no_rectangle { 36 } else { 52 };
    let padded = (header + text.len() + 3) & !3;
    let mut record = vec![0; padded];
    put32(&mut record, 0, 108);
    let size = record.len() as u32;
    put32(&mut record, 4, size);
    put32(&mut record, 8, 10);
    put32(&mut record, 12, 12);
    put32(&mut record, 16, count as u32);
    put32(&mut record, 20, options);
    put32(&mut record, 24, 1);
    put32(&mut record, 28, 23.325f32.to_bits());
    put32(&mut record, 32, 23.325f32.to_bits());
    if !no_rectangle {
        for (index, value) in [8, 8, 80, 40].into_iter().enumerate() {
            put32(&mut record, 36 + index * 4, value as u32);
        }
    }
    record[header..header + text.len()].copy_from_slice(text);
    record
}

fn emf_small_text_out_record(options: u32, text: &str) -> Vec<u8> {
    let bytes = text
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    emf_small_text_out_record_bytes(options, &bytes, text.encode_utf16().count())
}

fn emf_small_text_out_small_record(options: u32, text: &[u8]) -> Vec<u8> {
    emf_small_text_out_record_bytes(options, text, text.len())
}

fn emf_with_text_font_records(
    font: Vec<u8>,
    background_mode: i32,
    background: u32,
    text_records: &[Vec<u8>],
    width: u32,
    height: u32,
) -> Vec<u8> {
    let mut records = vec![
        font,
        emf_record(37, &[1]),
        emf_record(24, &[0x0000_00ff]),
        emf_record(18, &[background_mode]),
        emf_record(25, &[background as i32]),
    ];
    records.extend(text_records.iter().cloned());
    emf(&records, width, height)
}

fn emf_with_text_font(
    font: Vec<u8>,
    background_mode: i32,
    background: u32,
    text: Vec<u8>,
) -> Vec<u8> {
    emf_with_text_font_records(font, background_mode, background, &[text], 96, 48)
}

#[test]
fn emf_text_records_admit_bounded_fonts_strings_and_work() {
    let font = emf_font_record("Arial");
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&font), 96, 48))
            .unwrap()
            .primitive_work,
        8
    );
    let empty_face = emf_font_record("");
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&empty_face), 96, 48))
            .unwrap()
            .primitive_work,
        8
    );
    for stock_font in 0x8000_000au32..=0x8000_0011 {
        assert!(inspect(&emf(&[emf_record(37, &[stock_font as i32])], 96, 48)).is_ok());
    }
    let mut charset_and_pitch = font.clone();
    charset_and_pitch[35] = 0xff;
    charset_and_pitch[39] = 0xff;
    assert!(inspect(&emf(&[charset_and_pitch], 96, 48)).is_ok());
    let mut named = font.clone();
    put16(&mut named, 104, 0x0046);
    put16(&mut named, 232, 0x0053);
    put16(&mut named, 296, 0x0052);
    assert!(inspect(&emf(&[named], 96, 48)).is_ok());
    assert!(inspect(&emf(&[emf_font_record(&"A".repeat(31))], 96, 48)).is_ok());

    let text = emf_ext_text_out_record(-1_000_000, 1_000_000, 0, None, "Ab9");
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&text), 96, 48))
            .unwrap()
            .primitive_work,
        20
    );
    assert_eq!(
        inspect(&emf(
            &[font.clone(), emf_record(37, &[1]), text.clone()],
            96,
            48
        ))
        .unwrap()
        .primitive_work,
        28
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
        assert_eq!(inspect(&emf(&[record], 96, 48)).unwrap().primitive_work, 20);
    }

    let unicode = emf_ext_text_out_record(10, 12, 0, None, "A\u{1f600}");
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&unicode), 96, 48))
            .unwrap()
            .primitive_work,
        20
    );
    let mut padded = text.clone();
    padded[82] = 0xaa;
    padded[83] = 0x55;
    assert!(inspect(&emf(&[padded], 96, 48)).is_ok());
    let mut extremes = text.clone();
    let dx_offset = extremes.len() - 12;
    put32(&mut extremes, dx_offset, (-4096i32) as u32);
    put32(&mut extremes, dx_offset + 8, 4096);
    assert!(inspect(&emf(&[extremes], 96, 48)).is_ok());

    assert!(inspect(&emf(
        &[font.clone(), emf_record(37, &[1]), emf_record(40, &[1]),],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(
        &[
            font.clone(),
            emf_record(37, &[1]),
            emf_record(37, &[0x8000_000au32 as i32]),
            emf_record(40, &[1]),
        ],
        96,
        48
    ))
    .is_ok());
    assert!(inspect(&emf(
        &[
            font.clone(),
            emf_record(37, &[1]),
            emf_record(33, &[]),
            emf_record(37, &[0x8000_000au32 as i32]),
            emf_record(40, &[1]),
        ],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(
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
        48
    ))
    .is_ok());
    assert!(inspect(&emf(
        &[path_record(59), font.clone(), path_record(60)],
        96,
        48
    ))
    .is_err());

    let mut full = Vec::new();
    for index in 1..=255u32 {
        let mut record = font.clone();
        put32(&mut record, 8, index);
        full.push(record);
    }
    let mut encoded = emf(&full, 1, 1);
    put16(&mut encoded, 56, 256);
    assert_eq!(inspect(&encoded).unwrap().primitive_work, 2040);
    let mut over = font.clone();
    put32(&mut over, 8, 256);
    full.push(over);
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
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&font), 96, 48))
                .unwrap()
                .primitive_work,
            8
        );
        assert!(inspect(&emf(
            &[font.clone(), emf_record(37, &[1]), emf_record(40, &[1]),],
            96,
            48
        ))
        .is_err());
        assert!(inspect(&emf(
            &[
                font.clone(),
                emf_record(37, &[1]),
                emf_record(37, &[0x8000_000au32 as i32]),
                emf_record(40, &[1]),
            ],
            96,
            48
        ))
        .is_ok());
        let mut batch_font = font;
        put32(&mut batch_font, 8, index as u32 + 1);
        batch.push(batch_font);
    }
    assert_eq!(inspect(&emf(&batch, 96, 48)).unwrap().primitive_work, 40);

    for layout in [
        EmfFontLayout::Short,
        EmfFontLayout::Panose,
        EmfFontLayout::ExDv(0),
        EmfFontLayout::ExDv(16),
    ] {
        let empty_face = emf_font_variant_record("", layout);
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&empty_face), 96, 48))
                .unwrap()
                .primitive_work,
            8
        );
    }

    let mut opaque_panose = emf_font_variant_record("Arial", EmfFontLayout::Panose);
    for (index, byte) in opaque_panose[296..332].iter_mut().enumerate() {
        *byte = (index as u8).wrapping_mul(37).wrapping_add(0x5a);
    }
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&opaque_panose), 96, 48))
            .unwrap()
            .primitive_work,
        8
    );

    for layout in layouts.map(|(layout, _)| layout) {
        let font = emf_font_variant_record("Arial", layout);
        assert!(inspect(&emf(&[font.clone(), font.clone()], 96, 48)).is_err());
        assert!(inspect(&emf(&[path_record(59), font, path_record(60)], 96, 48)).is_err());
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
        assert_eq!(
            inspect(&emf(std::slice::from_ref(&font), 96, 48))
                .unwrap()
                .primitive_work,
            8
        );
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
        for (offset, value) in [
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
        ] {
            let mut record = font.clone();
            put32(&mut record, offset, value);
            invalid.push(record);
        }
        for (offset, value) in [
            (32usize, 2u8),
            (33, 2),
            (34, 2),
            (36, 10),
            (37, 4),
            (37, 0xc0),
            (38, 6),
        ] {
            let mut record = font.clone();
            record[offset] = value;
            invalid.push(record);
        }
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
        let mut after = font.clone();
        put16(&mut after, offset + (units - 1) * 2, 0x0058);
        invalid.push(after);
        for unit in [1u16, 0x7f, 0x85, 0xd800, 0xdc00] {
            let mut record = font.clone();
            put16(&mut record, offset, unit);
            invalid.push(record);
        }
    }

    for axes in [0usize, 1, 16] {
        let font = emf_font_variant_record("Arial", EmfFontLayout::ExDv(axes));
        let mut wrong = font.clone();
        put32(&mut wrong, 364, (axes + 1) as u32);
        invalid.push(wrong);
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

    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
}

#[test]
fn emf_text_records_reject_invalid_fonts_layouts_and_lifecycles() {
    let font = emf_font_record("Arial");
    let mut invalid = Vec::new();
    for (offset, value) in [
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
    ] {
        let mut record = font.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }
    for (offset, value) in [
        (32usize, 2u8),
        (33, 2),
        (34, 2),
        (36, 10),
        (37, 4),
        (37, 0xc0),
        (38, 6),
    ] {
        let mut record = font.clone();
        record[offset] = value;
        invalid.push(record);
    }
    let mut unterminated_face = font.clone();
    for index in 0..32 {
        put16(&mut unterminated_face, 40 + index * 2, 0x0041);
    }
    invalid.push(unterminated_face);
    let mut after_face = font.clone();
    put16(&mut after_face, 52, 0x0041);
    invalid.push(after_face);
    for unit in [1u16, 0x7f, 0x85, 0xd800, 0xdc00] {
        let mut record = font.clone();
        put16(&mut record, 40, unit);
        invalid.push(record);
    }
    for (offset, units) in [(104usize, 64usize), (232, 32), (296, 32)] {
        let mut unterminated = font.clone();
        for index in 0..units {
            put16(&mut unterminated, offset + index * 2, 0x0041);
        }
        invalid.push(unterminated);
        let mut after = font.clone();
        put16(&mut after, offset + (units - 1) * 2, 0x0058);
        invalid.push(after);
        let mut control = font.clone();
        put16(&mut control, offset, 0x0001);
        invalid.push(control);
    }
    let mut signature = font.clone();
    put32(&mut signature, 360, 0);
    invalid.push(signature);
    let mut axes = font.clone();
    put32(&mut axes, 364, 1);
    invalid.push(axes);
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
    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
    let duplicate = font.clone();
    assert!(inspect(&emf(&[font.clone(), duplicate], 96, 48)).is_err());
    for stock in [0x8000_0009u32, 0x8000_0012] {
        assert!(inspect(&emf(&[emf_record(37, &[stock as i32])], 96, 48)).is_err());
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
        let mut record = text.clone();
        put32(&mut record, 24, mode);
        invalid_text.push(record);
    }
    for bits in [0.0f32, -1.0, f32::NAN, f32::INFINITY, 64.1] {
        for offset in [28usize, 32] {
            let mut record = text.clone();
            put32(&mut record, offset, bits.to_bits());
            invalid_text.push(record);
        }
    }
    for (offset, value) in [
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
    ] {
        let mut record = text.clone();
        put32(&mut record, offset, value as u32);
        invalid_text.push(record);
    }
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
        let mut record = text.clone();
        put32(&mut record, 72, offset as u32);
        invalid_text.push(record);
    }
    for advance in [-4097i32, 4097, i32::MIN, i32::MAX] {
        let mut record = text.clone();
        put32(&mut record, dx_offset, advance as u32);
        invalid_text.push(record);
    }
    for unit in [0u16, 1, 0x7f, 0x85, 0xd800, 0xdc00] {
        let mut record = text.clone();
        put16(&mut record, 76, unit);
        invalid_text.push(record);
    }
    let mut trailing = text.clone();
    trailing.extend_from_slice(&[0; 4]);
    let size = trailing.len() as u32;
    put32(&mut trailing, 4, size);
    invalid_text.push(trailing);
    let mut truncated = text;
    truncated.truncate(truncated.len() - 4);
    let size = truncated.len() as u32;
    put32(&mut truncated, 4, size);
    invalid_text.push(truncated);
    for record in invalid_text {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
}

#[test]
fn emf_text_records_enforce_aggregate_and_joint_work_limits() {
    let long = emf_ext_text_out_record(0, 0, 0, None, &"A".repeat(4096));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&long), 64, 48))
            .unwrap()
            .primitive_work,
        16392
    );
    assert!(inspect(&emf(&[long.clone(), long], 64, 48)).is_err());

    let medium = emf_ext_text_out_record(0, 0, 0, None, &"A".repeat(2048));
    assert_eq!(
        inspect(&emf(
            &[medium.clone(), medium.clone(), medium.clone()],
            48,
            48
        ))
        .unwrap()
        .primitive_work,
        24600
    );
    assert!(inspect(&emf(
        &[medium.clone(), medium.clone(), medium.clone(), medium],
        48,
        48
    ))
    .is_err());

    let wide = emf_ext_text_out_record(0, 0, 0, None, &"A".repeat(1024));
    assert!(inspect(&emf(&[wide], 1024, 16)).is_err());
}

#[test]
fn emf_ansi_text_records_admit_bounded_strings_and_work() {
    let single = emf_ext_text_out_ansi_record(10, 12, 0, None, b"A");
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&single), 96, 48))
            .unwrap()
            .primitive_work,
        12
    );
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
        assert_eq!(inspect(&emf(&[record], 96, 48)).unwrap().primitive_work, 20);
    }

    let high_bytes = emf_ext_text_out_ansi_record(10, 12, 0, None, &[b'A', 0x80, 0xff]);
    assert_eq!(
        inspect(&emf(&[high_bytes], 96, 48)).unwrap().primitive_work,
        20
    );
    let mut padded = emf_ext_text_out_ansi_record(10, 12, 0, None, b"Ab9");
    padded[79] = 0xaa;
    assert!(inspect(&emf(std::slice::from_ref(&padded), 96, 48)).is_ok());
    let mut extremes = padded;
    let dx_offset = extremes.len() - 12;
    put32(&mut extremes, dx_offset, (-4096i32) as u32);
    put32(&mut extremes, dx_offset + 8, 4096);
    assert!(inspect(&emf(&[extremes], 96, 48)).is_ok());

    let long = emf_ext_text_out_ansi_record(0, 0, 0, None, &vec![b'A'; 4096]);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&long), 64, 48))
            .unwrap()
            .primitive_work,
        16392
    );
    assert!(inspect(&emf(&[long.clone(), long], 64, 48)).is_err());
    let wide = emf_ext_text_out_ansi_record(0, 0, 0, None, &vec![b'A'; 1024]);
    assert!(inspect(&emf(&[wide], 1024, 16)).is_err());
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
    for (offset, value) in [
        (24usize, 2u32),
        (44, 4),
        (48, 77),
        (52, 8),
        (72, 79),
        (72, 84),
    ] {
        let mut record = text.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }
    for advance in [-4097i32, 4097, i32::MIN, i32::MAX] {
        let mut record = text.clone();
        put32(&mut record, 80, advance as u32);
        invalid.push(record);
    }
    let mut trailing = text.clone();
    trailing.extend_from_slice(&[0; 4]);
    let size = trailing.len() as u32;
    put32(&mut trailing, 4, size);
    invalid.push(trailing);
    let mut truncated = text;
    truncated.truncate(truncated.len() - 4);
    let size = truncated.len() as u32;
    put32(&mut truncated, 4, size);
    invalid.push(truncated);

    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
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
            assert_eq!(inspect(&emf(&[record], 96, 48)).unwrap().primitive_work, 16);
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
            assert!(inspect(&emf(&[record], 96, 48)).is_ok());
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
        assert!(inspect(&emf(&[extremes], 96, 48)).is_ok());

        let single_text = if kind == 84 {
            b"A\0".as_slice()
        } else {
            b"A".as_slice()
        };
        let single =
            emf_ext_text_out_record_bytes(kind, 10, 12, single_text, 0x2000, None, &[4096, -4096]);
        assert_eq!(inspect(&emf(&[single], 96, 48)).unwrap().primitive_work, 12);

        let base =
            emf_ext_text_out_record_bytes(kind, 10, 12, text, 0x2000, None, &[18, -22, 123, 456]);
        let mut invalid = Vec::new();
        for slot in 0..4 {
            for value in [-4097i32, 4097, i32::MIN, i32::MAX] {
                let mut record = base.clone();
                put32(&mut record, 80 + slot * 4, value as u32);
                invalid.push(record);
            }
        }
        for offset in [72u32, 76, 84, 92] {
            let mut record = base.clone();
            put32(&mut record, 72, offset);
            invalid.push(record);
        }
        for keep in [92usize, 88] {
            let mut record = base.clone();
            record.truncate(keep);
            put32(&mut record, 4, keep as u32);
            invalid.push(record);
        }
        let mut trailing = base.clone();
        trailing.extend_from_slice(&[0; 4]);
        let size = trailing.len() as u32;
        put32(&mut trailing, 4, size);
        invalid.push(trailing);
        let mut opaque_without_rectangle = base.clone();
        put32(&mut opaque_without_rectangle, 52, 0x2002);
        invalid.push(opaque_without_rectangle);
        for record in invalid {
            assert!(inspect(&emf(&[record], 96, 48)).is_err());
        }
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
    assert_eq!(inspect(&emf(&[padded], 96, 48)).unwrap().primitive_work, 20);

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
    assert_eq!(
        inspect(&emf(&[unicode], 96, 48)).unwrap().primitive_work,
        20
    );

    let max_text = "A".repeat(4096);
    let max_unicode = max_text
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    let maximum = emf_poly_text_out_record_with_advances(
        97,
        &[(0, 0, 0x2000, None, max_unicode, vec![0; 8192])],
    );
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&maximum), 64, 48))
            .unwrap()
            .primitive_work,
        16392
    );
    assert!(inspect(&emf(&[maximum.clone(), maximum], 64, 48)).is_err());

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
            let mut record = base.clone();
            put32(&mut record, 84 + slot * 4, value as u32);
            invalid.push(record);
        }
    }
    for offset in [80u32, 88, 92] {
        let mut record = base.clone();
        put32(&mut record, 76, offset);
        invalid.push(record);
    }
    let mut truncated = base.clone();
    truncated.truncate(96);
    put32(&mut truncated, 4, 96);
    invalid.push(truncated);
    let mut trailing = base.clone();
    trailing.extend_from_slice(&[0; 4]);
    let size = trailing.len() as u32;
    put32(&mut trailing, 4, size);
    invalid.push(trailing);
    let mut opaque_without_rectangle = base;
    put32(&mut opaque_without_rectangle, 56, 0x2002);
    invalid.push(opaque_without_rectangle);

    let mut short_unicode = emf_poly_text_out_record(&[(10, 12, 0, None, "AB")]);
    put32(&mut short_unicode, 56, 0x2000);
    invalid.push(short_unicode);
    let mut short_ansi = emf_poly_text_out_ansi_record(&[(10, 12, 0, None, b"AB")]);
    put32(&mut short_ansi, 56, 0x2000);
    invalid.push(short_ansi);

    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
}

#[test]
fn emf_small_text_records_admit_bounded_layouts_and_work() {
    let unicode = emf_small_text_out_record(0, "ABCD");
    assert_eq!(unicode.len(), 60);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&unicode), 96, 48))
            .unwrap()
            .primitive_work,
        24
    );
    let no_rectangle = emf_small_text_out_record(0x0100, "ABCD");
    assert_eq!(no_rectangle.len(), 44);
    assert_eq!(
        inspect(&emf(&[no_rectangle], 96, 48))
            .unwrap()
            .primitive_work,
        24
    );
    let small = emf_small_text_out_small_record(0x0200, b"ABCD");
    assert_eq!(small.len(), 56);
    assert_eq!(inspect(&emf(&[small], 96, 48)).unwrap().primitive_work, 24);
    let small_no_rectangle = emf_small_text_out_small_record(0x0300, b"ABCD");
    assert_eq!(small_no_rectangle.len(), 40);
    assert_eq!(
        inspect(&emf(&[small_no_rectangle], 96, 48))
            .unwrap()
            .primitive_work,
        24
    );

    for extra in [0u32, 2, 4, 6] {
        for option in [extra, extra | 0x0200] {
            let text = if option & 0x0200 != 0 {
                emf_small_text_out_small_record(option, b"Ab9")
            } else {
                emf_small_text_out_record(option, "Ab9")
            };
            assert_eq!(inspect(&emf(&[text], 96, 48)).unwrap().primitive_work, 20);
        }
    }
    for option in [0x0100u32, 0x0300] {
        let text = if option & 0x0200 != 0 {
            emf_small_text_out_small_record(option, b"Ab9")
        } else {
            emf_small_text_out_record(option, "Ab9")
        };
        assert_eq!(inspect(&emf(&[text], 96, 48)).unwrap().primitive_work, 20);
    }

    let emoji = emf_small_text_out_record(0, "A\u{1f600}");
    assert_eq!(emoji.len(), 60);
    assert_eq!(inspect(&emf(&[emoji], 96, 48)).unwrap().primitive_work, 20);
    let high = emf_small_text_out_small_record(0x0200, &[b'A', 0xa0, 0xff]);
    assert_eq!(inspect(&emf(&[high], 96, 48)).unwrap().primitive_work, 20);

    let mut padded = emf_small_text_out_record(0, "A");
    assert_eq!(padded.len(), 56);
    padded[54] = 0xaa;
    padded[55] = 0x55;
    assert!(inspect(&emf(&[padded], 96, 48)).is_ok());

    let mut extremes = emf_small_text_out_record(0x0100, "A");
    put32(&mut extremes, 8, (-1_000_000i32) as u32);
    put32(&mut extremes, 12, 1_000_000);
    assert!(inspect(&emf(&[extremes], 96, 48)).is_ok());
}

#[test]
fn emf_small_text_records_reject_invalid_options_bounds_strings_and_padding() {
    let base = emf_small_text_out_record(0, "AB");
    let mut invalid = vec![emf_record(108, &[0; 6])];
    for (offset, value) in [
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
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value as u32);
        invalid.push(record);
    }
    for bits in [0.0f32, -1.0, f32::NAN, f32::INFINITY, 64.1] {
        for offset in [28usize, 32] {
            let mut record = base.clone();
            put32(&mut record, offset, bits.to_bits());
            invalid.push(record);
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
        let mut record = base.clone();
        put16(&mut record, 52, unit);
        invalid.push(record);
    }
    let ansi = emf_small_text_out_small_record(0x0200, b"AB");
    for byte in [0u8, 1, 0x1f, 0x7f, 0x80, 0x9f] {
        let mut record = ansi.clone();
        record[52] = byte;
        invalid.push(record);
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

    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
}

#[test]
fn emf_small_text_records_enforce_aggregate_and_joint_work_limits() {
    let long_text = "A".repeat(4096);
    let long = emf_small_text_out_record(0, long_text.as_str());
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&long), 64, 48))
            .unwrap()
            .primitive_work,
        16392
    );
    assert!(inspect(&emf(&[long.clone(), long], 64, 48)).is_err());

    let wide_text = "A".repeat(1024);
    let wide = emf_small_text_out_record(0, wide_text.as_str());
    assert!(inspect(&emf(&[wide], 1024, 16)).is_err());
}

#[test]
fn emf_poly_text_records_admit_bounded_batches_and_work() {
    let unicode = emf_poly_text_out_record(&[
        (10, 10, 0, None, "AB"),
        (12, 28, 2, Some([8, 24, 80, 44]), "CD"),
    ]);
    assert_eq!(unicode.len(), 144);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&unicode), 96, 48))
            .unwrap()
            .primitive_work,
        24
    );

    let ansi = emf_poly_text_out_ansi_record(&[
        (10, 10, 0, None, b"AB"),
        (12, 28, 2, Some([8, 24, 80, 44]), b"CD"),
    ]);
    assert_eq!(ansi.len(), 140);
    assert_eq!(inspect(&emf(&[ansi], 96, 48)).unwrap().primitive_work, 24);

    let odd_ansi =
        emf_poly_text_out_ansi_record(&[(10, 10, 0, None, b"A"), (12, 28, 0, None, b"BC")]);
    assert_eq!(odd_ansi.len(), 136);
    assert_eq!(
        inspect(&emf(&[odd_ansi], 96, 48)).unwrap().primitive_work,
        20
    );
    let high_ansi = emf_poly_text_out_ansi_record(&[
        (10, 10, 0, None, &[b'A', 0x80, 0xff]),
        (12, 28, 0, None, b"Hg"),
    ]);
    assert_eq!(
        inspect(&emf(&[high_ansi], 96, 48)).unwrap().primitive_work,
        28
    );
    let emoji = emf_poly_text_out_record(&[(10, 10, 0, None, "A\u{1f600}")]);
    assert_eq!(inspect(&emf(&[emoji], 96, 48)).unwrap().primitive_work, 20);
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
        assert_eq!(inspect(&emf(&[record], 96, 48)).unwrap().primitive_work, 20);
    }

    let mut extremes = emf_poly_text_out_record(&[(-1_000_000, 1_000_000, 0, None, "AB")]);
    let dx_offset = (80 + 4 + 3) & !3;
    put32(&mut extremes, dx_offset, (-4096i32) as u32);
    put32(&mut extremes, dx_offset + 4, 4096);
    assert!(inspect(&emf(&[extremes], 96, 48)).is_ok());

    let mut padded = emf_poly_text_out_ansi_record(&[(10, 12, 0, None, b"A")]);
    padded[81] = 0xaa;
    padded[82] = 0x55;
    assert!(inspect(&emf(&[padded], 96, 48)).is_ok());

    let many: Vec<EmfPolyTextOwnedEntry> = (0..64)
        .map(|index| (index, 0, 0u32, None, b"A".to_vec()))
        .collect();
    let many = emf_poly_text_out_record_bytes(96, &many);
    assert_eq!(many.len(), 2920);
    assert_eq!(inspect(&emf(&[many], 96, 48)).unwrap().primitive_work, 264);
}

#[test]
fn emf_poly_text_records_reject_invalid_metadata_entries_and_layouts() {
    let base = emf_poly_text_out_record(&[(10, 12, 0, None, "AB"), (10, 28, 0, None, "CD")]);
    let mut invalid = vec![emf_record(96, &[0; 6])];
    for (offset, value) in [
        (8usize, -1_000_001i32),
        (8, 80),
        (12, 40),
        (8, 1_000_001),
        (24, 0),
        (24, 2),
        (36, 0),
        (36, 1),
        (36, 3),
        (36, 65),
        (36, u32::MAX as i32),
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value as u32);
        invalid.push(record);
    }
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
            let mut record = base.clone();
            put32(&mut record, offset, bits.to_bits());
            invalid.push(record);
        }
    }
    for (offset, value) in [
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
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value as u32);
        invalid.push(record);
    }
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
    for (offset, value) in [
        (128usize, -4097i32),
        (132, 4097),
        (136, i32::MIN),
        (140, i32::MAX),
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value as u32);
        invalid.push(record);
    }
    for unit in [0u16, 1, 0x7f, 0x85, 0xd800, 0xdc00] {
        let mut record = base.clone();
        put16(&mut record, 120, unit);
        invalid.push(record);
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

    let ansi = emf_poly_text_out_ansi_record(&[(10, 12, 0, None, b"AB"), (10, 28, 0, None, b"CD")]);
    for byte in [0u8, 1, 0x7f] {
        let mut record = ansi.clone();
        record[120] = byte;
        invalid.push(record);
    }

    let long_left = "A".repeat(4096);
    let over_total =
        emf_poly_text_out_record(&[(0, 0, 0, None, long_left.as_str()), (0, 0, 0, None, "B")]);
    invalid.push(over_total);
    let too_many: Vec<_> = (0..65)
        .map(|index| (index, 0, 0u32, None, b"A".to_vec()))
        .collect();
    invalid.push(emf_poly_text_out_record_bytes(96, &too_many));

    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
}

#[test]
fn emf_poly_text_records_enforce_aggregate_and_joint_work_limits() {
    let left = "A".repeat(2048);
    let right = "B".repeat(2048);
    let batch = emf_poly_text_out_record(&[
        (0, 0, 0, None, left.as_str()),
        (0, 0, 0, None, right.as_str()),
    ]);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&batch), 64, 48))
            .unwrap()
            .primitive_work,
        16392
    );
    assert!(inspect(&emf(&[batch.clone(), batch], 64, 48)).is_err());

    let wide_text = "A".repeat(1024);
    let wide = emf_poly_text_out_record(&[(0, 0, 0, None, wide_text.as_str())]);
    assert!(inspect(&emf(&[wide], 1024, 16)).is_err());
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
        let encoded = emf_with_text_font(emf_font_record("Arial"), 2, 0, record);
        let pixels = super::decode(&encoded).unwrap().to_rgba8();
        assert_eq!(pixels.dimensions(), (97, 49));
        let left = pixels
            .enumerate_pixels()
            .filter(|(x, _, pixel)| {
                *x < 42 && pixel.0[3] != 0 && pixel.0[0] > pixel.0[1] && pixel.0[0] > pixel.0[2]
            })
            .count();
        let right = pixels
            .enumerate_pixels()
            .filter(|(x, _, pixel)| {
                *x >= 42 && pixel.0[3] != 0 && pixel.0[0] > pixel.0[1] && pixel.0[0] > pixel.0[2]
            })
            .count();
        assert!(left >= 5, "first poly-text entry did not render: {left}");
        assert!(right >= 5, "second poly-text entry did not render: {right}");
    }

    let opaque = emf_poly_text_out_ansi_record(&[
        (10, 12, 0, None, b"A"),
        (46, 12, 2, Some([40, 8, 80, 40]), b"Hg"),
    ]);
    let encoded = emf_with_text_font(emf_font_record("Arial"), 1, 0x0000_ff00, opaque);
    let pixels = super::decode(&encoded).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(78, 38).0, [0, 255, 0, 255]);
    assert_eq!(pixels.get_pixel(7, 8).0, [0, 0, 0, 0]);
    assert!(
        pixels
            .enumerate_pixels()
            .filter(|(x, y, pixel)| {
                (40..80).contains(x)
                    && (8..40).contains(y)
                    && pixel.0[3] != 0
                    && pixel.0[0] > pixel.0[1]
                    && pixel.0[0] > pixel.0[2]
            })
            .count()
            >= 5
    );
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
        let encoded = emf_with_text_font(emf_font_record("Arial"), 2, 0, record);
        let pixels = super::decode(&encoded).unwrap().to_rgba8();
        assert_eq!(pixels.dimensions(), (97, 49));
        assert!(
            pixels
                .pixels()
                .filter(|pixel| pixel.0[3] != 0 && pixel.0[0] > pixel.0[1])
                .count()
                >= 8,
            "small-text option {options:#x} did not render"
        );
    }

    let opaque = emf_small_text_out_small_record(0x0202, b"Hg");
    let encoded = emf_with_text_font(emf_font_record("Arial"), 1, 0x0000_ff00, opaque);
    let pixels = super::decode(&encoded).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(78, 38).0, [0, 255, 0, 255]);
    assert_eq!(pixels.get_pixel(7, 8).0, [0, 0, 0, 0]);
    assert!(
        pixels
            .enumerate_pixels()
            .filter(|(x, y, pixel)| {
                (8..80).contains(x)
                    && (8..40).contains(y)
                    && pixel.0[3] != 0
                    && pixel.0[0] > pixel.0[1]
                    && pixel.0[0] > pixel.0[2]
            })
            .count()
            >= 5
    );
}

#[cfg(windows)]
#[test]
fn real_emf_font_rotation_renders_cardinal_geometry_in_private_memory() {
    fn render(escapement: i32, orientation: i32) -> (Vec<u8>, u32, u32) {
        let mut font = emf_font_record("Arial");
        put32(&mut font, 20, escapement as u32);
        put32(&mut font, 24, orientation as u32);
        let pixels = super::decode(&emf_with_text_font(
            font,
            1,
            0,
            emf_small_text_out_record(0x0100, "A B"),
        ))
        .unwrap()
        .to_rgba8();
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
    let pixels = super::decode(&plain).unwrap().to_rgba8();
    assert_eq!(pixels.dimensions(), (97, 49));
    assert!(
        pixels
            .pixels()
            .filter(|pixel| pixel.0[3] != 0 && pixel.0[0] > pixel.0[1])
            .count()
            >= 8
    );

    let opaque = emf_with_text_font(
        font,
        1,
        0x0000_ff00,
        emf_ext_text_out_record(10, 12, 2, Some([8, 8, 80, 40]), "Hg"),
    );
    let pixels = super::decode(&opaque).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(78, 38).0, [0, 255, 0, 255]);
    assert_eq!(pixels.get_pixel(7, 8).0, [0, 0, 0, 0]);
    assert!(
        pixels
            .enumerate_pixels()
            .filter(|(x, y, pixel)| {
                (8..80).contains(x)
                    && (8..40).contains(y)
                    && pixel.0[3] != 0
                    && pixel.0[0] > pixel.0[1]
                    && pixel.0[0] > pixel.0[2]
            })
            .count()
            >= 5
    );
}

#[cfg(windows)]
#[test]
fn real_emf_font_variants_match_extended_baseline_in_private_memory() {
    let baseline = super::decode(&emf_with_text_font(
        emf_font_record("Arial"),
        1,
        0,
        emf_ext_text_out_record(10, 12, 0, None, "ABCD"),
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(baseline.dimensions(), (97, 49));
    assert!(
        baseline
            .pixels()
            .filter(|pixel| pixel.0[3] != 0 && pixel.0[0] > pixel.0[1])
            .count()
            >= 8
    );

    for layout in [
        EmfFontLayout::Short,
        EmfFontLayout::Panose,
        EmfFontLayout::ExDv(0),
        EmfFontLayout::ExDv(1),
        EmfFontLayout::ExDv(16),
    ] {
        let pixels = super::decode(&emf_with_text_font(
            emf_font_variant_record("Arial", layout),
            1,
            0,
            emf_ext_text_out_record(10, 12, 0, None, "ABCD"),
        ))
        .unwrap()
        .to_rgba8();
        assert_eq!(pixels.dimensions(), baseline.dimensions());
        assert!(
            pixels
                .pixels()
                .filter(|pixel| pixel.0[3] != 0 && pixel.0[0] > pixel.0[1])
                .count()
                >= 8
        );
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
    let pixels = super::decode(&encoded).unwrap().to_rgba8();
    assert_eq!(pixels.dimensions(), (97, 49));
    assert!(
        pixels
            .pixels()
            .filter(|pixel| pixel.0[3] != 0 && pixel.0[0] > pixel.0[1])
            .count()
            >= 8
    );
}

#[cfg(windows)]
#[test]
fn real_emf_ext_text_pdy_matches_explicit_positions_in_private_memory() {
    let font = emf_font_record("Arial");
    let compare = |pdy: Vec<u8>, baseline: Vec<Vec<u8>>| {
        let actual = super::decode(&emf_with_text_font_records(
            font.clone(),
            1,
            0,
            &[pdy],
            97,
            73,
        ))
        .unwrap()
        .to_rgba8();
        let expected = super::decode(&emf_with_text_font_records(
            font.clone(),
            1,
            0,
            &baseline,
            97,
            73,
        ))
        .unwrap()
        .to_rgba8();
        assert!(
            actual
                .pixels()
                .filter(|pixel| pixel.0[3] != 0 && pixel.0[0] > pixel.0[1])
                .count()
                >= 16
        );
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
        let single = if kind == 97 {
            b"A\0".as_slice()
        } else {
            b"A".as_slice()
        };
        let normal_single = if kind == 97 {
            b"B\0".as_slice()
        } else {
            b"B".as_slice()
        };
        let ext_kind = match kind {
            97 => 84,
            96 => 83,
            _ => panic!("poly-text fixture kind"),
        };
        let actual = super::decode(&emf_with_text_font_records(
            font.clone(),
            1,
            0,
            &[poly],
            97,
            73,
        ))
        .unwrap()
        .to_rgba8();
        let expected = super::decode(&emf_with_text_font_records(
            font.clone(),
            1,
            0,
            &[
                emf_ext_text_out_record_bytes(ext_kind, 10, 10, single, 0, None, &[0]),
                emf_ext_text_out_record_bytes(ext_kind, 28, 32, single, 0, None, &[0]),
                emf_ext_text_out_record_bytes(ext_kind, 58, 10, normal_single, 0, None, &[0]),
            ],
            97,
            73,
        ))
        .unwrap()
        .to_rgba8();
        assert!(
            actual
                .pixels()
                .filter(|pixel| pixel.0[3] != 0 && pixel.0[0] > pixel.0[1])
                .count()
                >= 24
        );
        assert_eq!(actual, expected, "poly kind {kind}");
    }
}

fn alpha_blend_color(x: usize, y: usize) -> [u8; 4] {
    match (x % 3, y % 2) {
        (0, 0) => [255, 0, 0, 255],
        (1, 0) => [0, 255, 0, 255],
        (2, 0) => [0, 0, 255, 255],
        (0, 1) => [255, 255, 0, 255],
        (1, 1) => [0, 0, 0, 0],
        _ => [255, 0, 255, 255],
    }
}

fn alpha_blend_dib(width: i32, height: i32, image_size: u32) -> Vec<u8> {
    alpha_blend_dib_options(width, height, image_size, false, true, false)
}

fn alpha_blend_dib_options(
    width: i32,
    height: i32,
    image_size: u32,
    top_down: bool,
    bitfields: bool,
    arbitrary_alpha: bool,
) -> Vec<u8> {
    assert!(width > 0 && height > 0);
    let width = width as usize;
    let height = height as usize;
    let stride = width * 4;
    let header_bytes = if bitfields { 52 } else { 40 };
    let mut dib = vec![0; header_bytes + stride * height];
    put32(&mut dib, 0, 40);
    put32(&mut dib, 4, width as u32);
    put32(
        &mut dib,
        8,
        if top_down {
            (-(height as i32)) as u32
        } else {
            height as u32
        },
    );
    put16(&mut dib, 12, 1);
    put16(&mut dib, 14, 32);
    put32(&mut dib, 16, if bitfields { 3 } else { 0 });
    put32(&mut dib, 20, image_size);
    if bitfields {
        put32(&mut dib, 40, 0x00ff_0000);
        put32(&mut dib, 44, 0x0000_ff00);
        put32(&mut dib, 48, 0x0000_00ff);
    }
    for row in 0..height {
        let y = if top_down { row } else { height - 1 - row };
        for x in 0..width {
            let [red, green, blue, binary_alpha] = alpha_blend_color(x, y);
            let alpha = if arbitrary_alpha {
                [0u8, 1, 64, 127, 128, 192, 254, 255][(x + y * 3) % 8]
            } else {
                binary_alpha
            };
            let offset = header_bytes + row * stride + x * 4;
            dib[offset] = blue;
            dib[offset + 1] = green;
            dib[offset + 2] = red;
            dib[offset + 3] = alpha;
        }
    }
    dib
}

fn emf_alpha_blend_record_config(
    dib: &[u8],
    x_dest: i32,
    y_dest: i32,
    destination: (i32, i32),
    alpha_format: u8,
    source: (i32, i32),
) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    assert!(width > 0);
    let (destination_width, destination_height) = destination;
    let header_bytes = if u32::from_le_bytes(dib[16..20].try_into().unwrap()) == 3 {
        52
    } else {
        40
    };
    let mut record = vec![0; 108];
    put32(&mut record, 0, 114);
    let size = (108 + dib.len()) as u32;
    put32(&mut record, 4, size);
    for (index, value) in [
        x_dest,
        y_dest,
        x_dest.checked_add(destination_width - 1).unwrap(),
        y_dest.checked_add(destination_height - 1).unwrap(),
    ]
    .into_iter()
    .enumerate()
    {
        put32(&mut record, 8 + index * 4, value as u32);
    }
    put32(&mut record, 24, x_dest as u32);
    put32(&mut record, 28, y_dest as u32);
    put32(&mut record, 32, destination_width as u32);
    put32(&mut record, 36, destination_height as u32);
    record[40..44].copy_from_slice(&[0, 0, 0xff, alpha_format]);
    put32(&mut record, 52, 0x3f80_0000);
    put32(&mut record, 64, 0x3f80_0000);
    put32(&mut record, 76, 0x00ff_ffff);
    put32(&mut record, 84, 108);
    put32(&mut record, 88, header_bytes as u32);
    put32(&mut record, 92, (108 + header_bytes) as u32);
    put32(&mut record, 96, (dib.len() - header_bytes) as u32);
    put32(&mut record, 100, source.0 as u32);
    put32(&mut record, 104, source.1 as u32);
    record.extend_from_slice(dib);
    record
}

fn emf_alpha_blend_record_at(dib: &[u8], x_dest: i32, y_dest: i32) -> Vec<u8> {
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    emf_alpha_blend_record_config(dib, x_dest, y_dest, (width, height), 1, (width, height))
}

fn emf_alpha_blend_record(dib: &[u8]) -> Vec<u8> {
    emf_alpha_blend_record_at(dib, 8, 10)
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
    assert!(inspect(&emf(&[emf_alpha_blend_record(&metadata)], 97, 49)).is_ok());

    let extreme = emf_alpha_blend_record_at(&dib, -1_000_000, 999_999);
    assert!(inspect(&emf(&[extreme], 97, 49)).is_ok());
    for background in [0u32, 0x00ff_ffff] {
        let mut record = emf_alpha_blend_record(&dib);
        put32(&mut record, 76, background);
        assert!(inspect(&emf(&[record], 97, 49)).is_ok());
    }

    let mut opaque = emf_alpha_blend_record(&dib);
    opaque[164] = 1;
    opaque[165] = 2;
    opaque[166] = 3;
    opaque[167] = 255;
    assert!(inspect(&emf(&[opaque], 97, 49)).is_ok());
    let mut transparent = emf_alpha_blend_record(&dib);
    transparent[160..164].fill(0);
    assert!(inspect(&emf(&[transparent], 97, 49)).is_ok());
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
                assert_eq!(
                    inspect(&emf(std::slice::from_ref(&record), 97, 49))
                        .unwrap()
                        .primitive_work,
                    12
                );
            }
        }
    }

    let sized = alpha_blend_dib_options(3, 2, 24, true, false, false);
    let record = emf_alpha_blend_record_config(&sized, 8, 10, (6, 4), 1, (3, 2));
    assert!(inspect(&emf(&[record], 97, 49)).is_ok());

    let arbitrary = alpha_blend_dib_options(3, 2, 0, true, false, true);
    let opaque = emf_alpha_blend_record_config(&arbitrary, 8, 10, (6, 4), 0, (2, 2));
    assert_eq!(inspect(&emf(&[opaque], 97, 49)).unwrap().primitive_work, 6);
    let translucent = emf_alpha_blend_record_config(&arbitrary, 8, 10, (3, 2), 1, (3, 2));
    assert!(inspect(&emf(&[translucent], 97, 49)).is_err());
    let cropped_translucent = emf_alpha_blend_record_config(&arbitrary, 8, 10, (1, 1), 1, (1, 1));
    assert!(inspect(&emf(&[cropped_translucent], 97, 49)).is_err());
}

#[test]
fn emf_alpha_blend_rejects_blend_layouts_dib_pixels_and_paths() {
    let dib = alpha_blend_dib(3, 2, 0);
    let base = emf_alpha_blend_record(&dib);
    assert!(inspect(&emf(std::slice::from_ref(&base), 97, 49)).is_ok());
    let mut invalid = Vec::new();

    for (offset, value) in [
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
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(40usize, 1u8), (41, 1), (42, 0), (42, 128), (42, 254)] {
        let mut record = base.clone();
        record[offset] = value;
        invalid.push(record);
    }
    let mut invalid_alpha_format = base.clone();
    invalid_alpha_format[43] = 2;
    invalid.push(invalid_alpha_format);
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
        let mut record = base.clone();
        put32(&mut record, 108 + offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(12usize, 2u16), (14, 16)] {
        let mut record = base.clone();
        put16(&mut record, 108 + offset, value);
        invalid.push(record);
    }

    let mut translucent = base.clone();
    translucent[167] = 128;
    invalid.push(translucent);
    let mut unpremultiplied = base.clone();
    unpremultiplied[164] = 1;
    invalid.push(unpremultiplied);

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
    let mut transparent_record = base.clone();
    put32(&mut transparent_record, 0, 116);
    invalid.push(transparent_record);

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
    assert!(inspect(&emf(
        &[path_record(59), base.clone(), path_record(60)],
        97,
        49
    ))
    .is_err());
}

#[test]
fn emf_alpha_blend_rejects_invalid_source_crops_scales_and_header_pairs() {
    let dib = alpha_blend_dib_options(4, 3, 0, false, true, false);
    for source in [(0, 2), (-1, 2), (5, 2), (2, 0), (2, -1), (2, 4)] {
        let record = emf_alpha_blend_record_config(&dib, 8, 10, (4, 3), 1, source);
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
    for destination in [(0, 2), (-2, 2), (2, 0), (2, -2), (4097, 1), (1, 4097)] {
        let record = emf_alpha_blend_record_config(&dib, 8, 10, destination, 1, (2, 2));
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
    let overflow = emf_alpha_blend_record_config(&dib, 1_000_000, 0, (2, 1), 1, (2, 1));
    assert!(inspect(&emf(&[overflow], 97, 49)).is_err());

    let rgb = alpha_blend_dib_options(3, 2, 0, true, false, false);
    let rgb_record = emf_alpha_blend_record_config(&rgb, 8, 10, (3, 2), 1, (3, 2));
    assert!(inspect(&emf(std::slice::from_ref(&rgb_record), 97, 49)).is_ok());

    let mut rgb_with_bitfields_compression = rgb_record.clone();
    put32(&mut rgb_with_bitfields_compression, 108 + 16, 3);
    let mut bitfields_with_rgb_compression =
        emf_alpha_blend_record_config(&dib, 8, 10, (4, 3), 1, (4, 3));
    put32(&mut bitfields_with_rgb_compression, 108 + 16, 0);
    for record in [
        rgb_with_bitfields_compression,
        bitfields_with_rgb_compression,
    ] {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
}

#[test]
fn emf_alpha_blend_counts_pixels_against_aggregate_and_joint_limits() {
    let maximum = emf_alpha_blend_record(&alpha_blend_dib(256, 128, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    let over = emf_alpha_blend_record(&alpha_blend_dib(257, 128, 0));
    assert!(inspect(&emf(&[over], 1, 1)).is_err());
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = emf_alpha_blend_record(&alpha_blend_dib(width, height, 0));
        assert!(inspect(&emf(&[oversized], 1, 1)).is_err());
    }

    let repeated = emf_alpha_blend_record(&alpha_blend_dib(200, 100, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&repeated), 1, 1))
            .unwrap()
            .primitive_work,
        20000
    );
    assert!(inspect(&emf(&[repeated.clone(), repeated], 1, 1)).is_err());

    let balanced = emf_alpha_blend_record(&alpha_blend_dib(256, 8, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&balanced), 128, 256))
            .unwrap()
            .primitive_work,
        2048
    );
    assert!(inspect(&emf(&[balanced], 129, 256)).is_err());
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
        let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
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
    let pixels = super::decode(&clipped).unwrap().to_rgba8();
    assert_eq!(pixels.get_pixel(8, 10).0, [255, 0, 0, 255]);
    for point in [(9, 10), (10, 10), (8, 11), (10, 11)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }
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
            let pixels = super::decode(&emf(&[record], 97, 49)).unwrap().to_rgba8();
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
    let pixels = super::decode(&emf(&[cropped], 97, 49)).unwrap().to_rgba8();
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
    let pixels = super::decode(&emf(&[scaled], 97, 49)).unwrap().to_rgba8();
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
    let pixels = super::decode(&emf(&[opaque], 97, 49)).unwrap().to_rgba8();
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

fn mono_mask_dib(width: i32, height: i32, bits: &[u8], image_size: u32) -> Vec<u8> {
    assert!(width > 0 && height > 0);
    let stride = (width as usize).div_ceil(32) * 4;
    let expected = stride * height as usize;
    assert_eq!(bits.len(), expected);
    let mut dib = vec![0; 48 + expected];
    put32(&mut dib, 0, 40);
    put32(&mut dib, 4, width as u32);
    put32(&mut dib, 8, height as u32);
    put16(&mut dib, 12, 1);
    put16(&mut dib, 14, 1);
    put32(&mut dib, 16, 0);
    put32(&mut dib, 20, image_size);
    put32(&mut dib, 32, 2);
    put32(&mut dib, 36, 2);
    put32(&mut dib, 44, 0x00ff_ffff);
    dib[48..].copy_from_slice(bits);
    dib
}

fn mono_mask_4x4(row: u8, image_size: u32) -> Vec<u8> {
    let mut bits = vec![0; 16];
    for index in 0..4 {
        bits[index * 4] = row;
    }
    mono_mask_dib(4, 4, &bits, image_size)
}

fn emf_plgblt_record(source: &[u8], mask: &[u8]) -> Vec<u8> {
    assert!(source.len() >= 40 && mask.len() >= 48);
    let width = i32::from_le_bytes(source[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(source[8..12].try_into().unwrap()).unsigned_abs() as i32;
    assert!(width > 0 && height > 0);
    let source_bits = source.len() - 40;
    let mask_bits = mask.len() - 48;
    let off_bmi_mask = 140 + source.len();
    let off_bits_mask = off_bmi_mask + 48;
    let total = off_bits_mask + mask_bits;
    let mut record = vec![0; total];
    put32(&mut record, 0, 79);
    put32(&mut record, 4, total as u32);
    for (offset, value) in [
        (8, 0),
        (12, 0),
        (16, 97),
        (20, 49),
        (24, 8),
        (28, 10),
        (32, 8 + width),
        (36, 10),
        (40, 8),
        (44, 10 + height),
        (48, 0),
        (52, 0),
        (56, width),
        (60, height),
    ] {
        put32(&mut record, offset, value as u32);
    }
    put32(&mut record, 64, 0x3f80_0000);
    put32(&mut record, 76, 0x3f80_0000);
    put32(&mut record, 96, 140);
    put32(&mut record, 100, 40);
    put32(&mut record, 104, 180);
    put32(&mut record, 108, source_bits as u32);
    put32(&mut record, 124, off_bmi_mask as u32);
    put32(&mut record, 128, 48);
    put32(&mut record, 132, off_bits_mask as u32);
    put32(&mut record, 136, mask_bits as u32);
    record[140..140 + source.len()].copy_from_slice(source);
    record[off_bmi_mask..].copy_from_slice(mask);
    record
}

fn emf_pixel_format_record() -> Vec<u8> {
    let mut record = vec![0; 48];
    put32(&mut record, 0, 104);
    put32(&mut record, 4, 48);
    put16(&mut record, 8, 40);
    put16(&mut record, 10, 1);
    put32(&mut record, 12, 0x25);
    record[16] = 0;
    record[17] = 32;
    record[18] = 8;
    record[19] = 16;
    record[20] = 8;
    record[21] = 8;
    record[22] = 8;
    record[23] = 0;
    record[24] = 8;
    record[25] = 24;
    record[31] = 24;
    record[32] = 8;
    record
}

fn wmf_dib_stretch_blt_record(dib: &[u8]) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap());
    assert!(width > 0 && height != 0);
    let mut payload = Vec::with_capacity(20 + dib.len());
    payload.extend_from_slice(&0x00cc_0020u32.to_le_bytes());
    for value in [
        height.unsigned_abs() as i16,
        width as i16,
        0,
        0,
        height.unsigned_abs() as i16,
        width as i16,
        10,
        8,
    ] {
        payload.extend_from_slice(&value.to_le_bytes());
    }
    payload.extend_from_slice(dib);
    wmf_byte_record(0x0b41, &payload)
}

#[test]
fn emf_plgblt_is_refused_even_for_canonical_identity_pair() {
    // Windows GDI and GDI+ private-memory playback both leave this canonical
    // identity record unchanged, so admission would silently lose the image.
    let source = wmf_dib_24(4, 4, 0);
    let mask = mono_mask_4x4(0x0f, 0);
    let record = emf_plgblt_record(&source, &mask);
    assert!(inspect(&emf(&[record], 97, 49)).is_err());
}

#[test]
fn emf_pixel_format_admits_known_descriptors_and_rejects_invalid_layouts() {
    let base = emf_pixel_format_record();
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&base), 97, 49))
            .unwrap()
            .primitive_work,
        1
    );
    for flags in [0u32, 0x25, 0xe000_9fff] {
        let mut record = base.clone();
        put32(&mut record, 12, flags);
        assert!(inspect(&emf(&[record], 97, 49)).is_ok());
    }
    let mut wide_accum = base.clone();
    wide_accum[26] = 64;
    wide_accum[27..=30].fill(16);
    assert!(inspect(&emf(&[wide_accum], 97, 49)).is_ok());

    let mut invalid = Vec::new();
    for (offset, value) in [(8usize, 0u16), (8, 41), (10, 0), (10, 2)] {
        let mut record = base.clone();
        put16(&mut record, offset, value);
        invalid.push(record);
    }
    for flags in [0x0000_2000, 0x0000_4000, 0x0001_0000] {
        let mut record = base.clone();
        put32(&mut record, 12, flags);
        invalid.push(record);
    }
    for (offset, value) in [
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
    ] {
        let mut record = base.clone();
        record[offset] = value;
        invalid.push(record);
    }
    for offset in [36usize, 40, 44] {
        let mut record = base.clone();
        put32(&mut record, offset, 1);
        invalid.push(record);
    }
    let mut truncated = base.clone();
    truncated.truncate(44);
    put32(&mut truncated, 4, 44);
    invalid.push(truncated);
    let mut trailing = base.clone();
    trailing.extend_from_slice(&[0; 4]);
    put32(&mut trailing, 4, 52);
    invalid.push(trailing);

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
    assert!(inspect(&emf(
        &[path_record(59), base.clone(), path_record(60)],
        97,
        49
    ))
    .is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_pixel_format_is_pixel_neutral() {
    let draw = [
        emf_record(39, &[1, 0, 0x000000ff, 0]),
        emf_record(37, &[1]),
        emf_record(43, &[8, 10, 40, 30]),
    ];
    let baseline = super::decode(&emf(&draw, 97, 49)).unwrap().to_rgba8();
    let mut with_format = vec![emf_pixel_format_record()];
    with_format.extend_from_slice(&draw);
    let formatted = super::decode(&emf(&with_format, 97, 49))
        .unwrap()
        .to_rgba8();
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
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&crop), 96, 48))
                .unwrap()
                .primitive_work,
            16
        );

        let top_down = wmf_dib_stretch_blt_record(&wmf_dib_24(4, -4, image_size));
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&top_down), 96, 48))
                .unwrap()
                .primitive_work,
            16
        );
        for (width, height) in [(4i16, 4i16), (-4, 4), (4, -4), (-4, -4)] {
            let mut mirrored = top_down.clone();
            put16(&mut mirrored, 18, height as u16);
            put16(&mut mirrored, 20, width as u16);
            assert_eq!(
                inspect(&wmf(&[mirrored], 96, 48)).unwrap().primitive_work,
                16
            );
        }
        for (width, height) in [(2i16, 2i16), (2, -2), (-2, 2), (-2, -2)] {
            let mut mirrored_crop = crop.clone();
            put16(&mut mirrored_crop, 18, height as u16);
            put16(&mut mirrored_crop, 20, width as u16);
            assert_eq!(
                inspect(&wmf(&[mirrored_crop], 96, 48))
                    .unwrap()
                    .primitive_work,
                16
            );
        }
    }

    for coordinate in [i16::MIN, i16::MAX] {
        let mut record = wmf_dib_stretch_blt_record(&wmf_dib_24(4, 4, 0));
        put16(&mut record, 22, coordinate as u16);
        put16(&mut record, 24, coordinate as u16);
        assert!(inspect(&wmf(&[record], 96, 48)).is_ok());
    }
}

#[test]
fn wmf_dib_stretch_blt_rejects_scaling_orientation_operations_and_bad_dibs() {
    let dib = wmf_dib_24(4, 4, 0);
    let base = wmf_dib_stretch_blt_record(&dib);
    assert!(inspect(&wmf(std::slice::from_ref(&base), 96, 48)).is_ok());
    let mut invalid = Vec::new();

    let mut record = base.clone();
    put32(&mut record, 6, 0x0066_0046);
    invalid.push(record);
    for kind in [0x0840u16, 0x0940, 0x0a41, 0x0c41, 0x0f43] {
        let mut record = base.clone();
        put16(&mut record, 4, kind);
        invalid.push(record);
    }
    for (offset, value) in [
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
    ] {
        let mut record = base.clone();
        put16(&mut record, offset, value as u16);
        invalid.push(record);
    }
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
        let mut record = base.clone();
        put32(&mut record, dib_at + offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(12usize, 2u16), (14, 32)] {
        let mut record = base.clone();
        put16(&mut record, dib_at + offset, value);
        invalid.push(record);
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

    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }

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
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    let over = wmf_dib_stretch_blt_record(&wmf_dib_24(257, 128, 0));
    assert!(inspect(&wmf(&[over], 1, 1)).is_err());
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = wmf_dib_stretch_blt_record(&wmf_dib_24(width, height, 0));
        assert!(inspect(&wmf(&[oversized], 1, 1)).is_err());
    }

    let repeated = wmf_dib_stretch_blt_record(&wmf_dib_24(200, 100, 0));
    assert!(inspect(&wmf(&[repeated.clone(), repeated], 1, 1)).is_err());

    let balanced = wmf_dib_stretch_blt_record(&wmf_dib_24(256, 8, 0));
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&balanced), 128, 256))
            .unwrap()
            .primitive_work,
        2048
    );
    assert!(inspect(&wmf(&[balanced], 129, 256)).is_err());
}

#[cfg(windows)]
#[test]
fn real_wmf_dib_stretch_blt_renders_1_to_1_pixels_and_crops() {
    let dib = dib_crop_pattern(false, 0);
    let record = wmf_dib_stretch_blt_record(&dib);
    let pixels = super::decode(&wmf(std::slice::from_ref(&record), 96, 48))
        .unwrap()
        .to_rgba8();
    assert_eq!(pixels.dimensions(), (96, 48));
    for y in 0..4u32 {
        for x in 0..4u32 {
            assert_eq!(
                pixels.get_pixel(8 + x, 10 + y).0,
                dib_crop_color(x as usize, y as usize)
            );
        }
    }
    for point in [(7, 10), (12, 10), (8, 9), (8, 14)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }

    let mut crop = record.clone();
    for (offset, value) in [(10usize, 2i16), (12, 2), (14, 1), (16, 1), (18, 2), (20, 2)] {
        put16(&mut crop, offset, value as u16);
    }
    let pixels = super::decode(&wmf(&[crop], 96, 48)).unwrap().to_rgba8();
    for y in 0..2usize {
        for x in 0..2usize {
            assert_eq!(
                pixels.get_pixel(8 + x as u32, 10 + y as u32).0,
                dib_crop_color(x + 1, y + 1)
            );
        }
    }
    for point in [(7, 10), (10, 10), (8, 9), (8, 12)] {
        assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
    }

    let mut mirrored = record.clone();
    for (offset, value) in [(18usize, -4i16), (20, -4), (22, 10), (24, 10)] {
        put16(&mut mirrored, offset, value as u16);
    }
    let pixels = super::decode(&wmf(&[mirrored], 96, 48)).unwrap().to_rgba8();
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
    let pixels = super::decode(&wmf(&[clipped], 96, 48)).unwrap().to_rgba8();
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
    let pixels = super::decode(&wmf(&[positive], 96, 48)).unwrap().to_rgba8();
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
    let pixels = super::decode(&wmf(&[mirrored], 96, 48)).unwrap().to_rgba8();
    for y in 0..4usize {
        for x in 0..4usize {
            assert_eq!(
                pixels.get_pixel(10 - x as u32, 10 - y as u32).0,
                dib_crop_color(x, y)
            );
        }
    }
}

fn transparent_blt_dib(width: i32, height: i32, top_down: bool, image_size: u32) -> Vec<u8> {
    assert!(width > 0 && height > 0);
    let width = width as usize;
    let height = height as usize;
    let stride = (width * 3).div_ceil(4) * 4;
    let mut dib = vec![0; 40 + stride * height];
    put32(&mut dib, 0, 40);
    put32(&mut dib, 4, width as u32);
    put32(
        &mut dib,
        8,
        (if top_down {
            -(height as i32)
        } else {
            height as i32
        }) as u32,
    );
    put16(&mut dib, 12, 1);
    put16(&mut dib, 14, 24);
    put32(&mut dib, 16, 0);
    put32(&mut dib, 20, image_size);
    put32(&mut dib, 32, 0);
    put32(&mut dib, 36, 0);
    for row in 0..height {
        let y = if top_down { row } else { height - 1 - row };
        for x in 0..width {
            let [red, green, blue] = match (x % 3, y % 2) {
                (0, 0) => [255u8, 0, 0],
                (1, 0) => [30, 40, 200],
                (2, 0) => [0, 255, 0],
                (0, 1) => [0, 0, 255],
                (1, 1) => [255, 255, 255],
                _ => [30, 40, 200],
            };
            let offset = 40 + row * stride + x * 3;
            dib[offset] = blue;
            dib[offset + 1] = green;
            dib[offset + 2] = red;
        }
    }
    dib
}

fn transparent_blt_test_rgb(index: usize) -> [u8; 3] {
    match index {
        0 => [255, 0, 0],
        1 => [30, 40, 200],
        2 => [0, 255, 0],
        3 => [0, 0, 255],
        4 => [255, 255, 255],
        _ => [0, 0, 0],
    }
}

fn transparent_blt_test_image_size(bits_per_pixel: u16) -> u32 {
    let stride = (3 * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    (stride * 2) as u32
}

fn transparent_blt_test_dib(
    bits_per_pixel: u16,
    top_down: bool,
    image_size: u32,
    full_palette: bool,
    reserved: u8,
) -> Vec<u8> {
    let palette_entries = match bits_per_pixel {
        4 => 16usize,
        8 => 256,
        24 | 32 => 0,
        _ => unreachable!(),
    };
    let stride = (3 * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    let pixel_bytes = stride * 2;
    let pixel_base = 40 + palette_entries * 4;
    let mut dib = vec![0; pixel_base + pixel_bytes];
    put32(&mut dib, 0, 40);
    put32(&mut dib, 4, 3);
    put32(&mut dib, 8, (if top_down { -2i32 } else { 2i32 }) as u32);
    put16(&mut dib, 12, 1);
    put16(&mut dib, 14, bits_per_pixel);
    put32(&mut dib, 16, 0);
    put32(&mut dib, 20, image_size);
    put32(
        &mut dib,
        32,
        if full_palette {
            palette_entries as u32
        } else {
            0
        },
    );
    for (index, entry) in dib[40..pixel_base].chunks_exact_mut(4).enumerate() {
        let [red, green, blue] = transparent_blt_test_rgb(index);
        entry.copy_from_slice(&[blue, green, red, 0]);
    }
    for row in 0..2usize {
        for x in 0..3usize {
            let logical_y = if top_down { row } else { 1 - row };
            let index = if logical_y == 1 && x == 2 {
                1
            } else {
                logical_y * 3 + x
            };
            let offset = pixel_base + row * stride;
            let [red, green, blue] = transparent_blt_test_rgb(index);
            match bits_per_pixel {
                4 => {
                    let shift = if x % 2 == 0 { 4 } else { 0 };
                    dib[offset + x / 2] |= (index as u8) << shift;
                }
                8 => dib[offset + x] = index as u8,
                24 => dib[offset + x * 3..offset + x * 3 + 3].copy_from_slice(&[blue, green, red]),
                32 => {
                    dib[offset + x * 4..offset + x * 4 + 4]
                        .copy_from_slice(&[blue, green, red, reserved]);
                }
                _ => unreachable!(),
            }
        }
    }
    dib
}

const TRANSPARENT_BLT_TALL_RGB: [u8; 3] = [200, 100, 50];
const TRANSPARENT_BLT_TALL_COLOR: u32 = 0x0032_64c8;

fn transparent_blt_tall_palette_rgb(index: usize) -> [u8; 3] {
    if index == 1 {
        TRANSPARENT_BLT_TALL_RGB
    } else {
        [
            ((index * 73 + 19) & 255) as u8,
            ((index * 43 + 37) & 255) as u8,
            ((index * 29 + 53) & 255) as u8,
        ]
    }
}

fn transparent_blt_tall_palette_index(x: usize, y: usize, entries: usize) -> usize {
    if (x, y) == (1, 0) || (x, y) == (2, 1) {
        1
    } else {
        (x + y * 3) % entries
    }
}

fn transparent_blt_tall_direct_rgb(x: usize, y: usize) -> [u8; 3] {
    if (x, y) == (1, 0) || (x, y) == (2, 1) {
        TRANSPARENT_BLT_TALL_RGB
    } else {
        [
            ((x * 37 + y * 11 + 5) & 255) as u8,
            ((x * 17 + y * 53 + 7) & 255) as u8,
            ((x * 7 + y * 23 + 9) & 255) as u8,
        ]
    }
}

fn transparent_blt_tall_pixel_rgb(bits_per_pixel: u16, x: usize, y: usize) -> [u8; 3] {
    match bits_per_pixel {
        4 => transparent_blt_tall_palette_rgb(transparent_blt_tall_palette_index(x, y, 16)),
        8 => transparent_blt_tall_palette_rgb(transparent_blt_tall_palette_index(x, y, 256)),
        24 | 32 => transparent_blt_tall_direct_rgb(x, y),
        _ => unreachable!(),
    }
}

fn transparent_blt_tall_image_size(bits_per_pixel: u16, width: usize, height: usize) -> u32 {
    let stride = (width * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    (stride * height) as u32
}

fn transparent_blt_tall_dib(
    bits_per_pixel: u16,
    width: usize,
    height: usize,
    top_down: bool,
    image_size: u32,
    full_palette: bool,
    reserved: u8,
) -> Vec<u8> {
    let palette_entries = match bits_per_pixel {
        4 => 16usize,
        8 => 256,
        24 | 32 => 0,
        _ => unreachable!(),
    };
    let stride = (width * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    let pixel_bytes = stride * height;
    let pixel_base = 40 + palette_entries * 4;
    let mut dib = vec![0; pixel_base + pixel_bytes];
    put32(&mut dib, 0, 40);
    put32(&mut dib, 4, width as u32);
    let signed_height = i32::try_from(height).unwrap();
    put32(
        &mut dib,
        8,
        (if top_down {
            -signed_height
        } else {
            signed_height
        }) as u32,
    );
    put16(&mut dib, 12, 1);
    put16(&mut dib, 14, bits_per_pixel);
    put32(&mut dib, 16, 0);
    put32(&mut dib, 20, image_size);
    put32(
        &mut dib,
        32,
        if full_palette {
            palette_entries as u32
        } else {
            0
        },
    );
    for (index, entry) in dib[40..pixel_base].chunks_exact_mut(4).enumerate() {
        let [red, green, blue] = transparent_blt_tall_palette_rgb(index);
        entry.copy_from_slice(&[blue, green, red, 0]);
    }
    for row in 0..height {
        let y = if top_down { row } else { height - 1 - row };
        let offset = pixel_base + row * stride;
        for x in 0..width {
            match bits_per_pixel {
                4 => {
                    let index = transparent_blt_tall_palette_index(x, y, 16);
                    let shift = if x % 2 == 0 { 4 } else { 0 };
                    dib[offset + x / 2] |= (index as u8) << shift;
                }
                8 => {
                    let index = transparent_blt_tall_palette_index(x, y, 256);
                    dib[offset + x] = index as u8;
                }
                24 => {
                    let [red, green, blue] = transparent_blt_tall_direct_rgb(x, y);
                    dib[offset + x * 3..offset + x * 3 + 3].copy_from_slice(&[blue, green, red]);
                }
                32 => {
                    let [red, green, blue] = transparent_blt_tall_direct_rgb(x, y);
                    dib[offset + x * 4..offset + x * 4 + 4]
                        .copy_from_slice(&[blue, green, red, reserved]);
                }
                _ => unreachable!(),
            }
        }
    }
    dib
}

#[allow(clippy::too_many_arguments)]
fn emf_transparent_blt_region_record_at(
    dib: &[u8],
    x_dest: i32,
    y_dest: i32,
    destination_width: i32,
    destination_height: i32,
    source_width: i32,
    source_height: i32,
    transparent_color: u32,
    background_color: u32,
) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    let bits = u16::from_le_bytes(dib[14..16].try_into().unwrap());
    let palette_entries = match bits {
        4 => 16usize,
        8 => 256,
        _ => 0,
    };
    let bmi_size = 40 + palette_entries * 4;
    assert!(dib.len() >= bmi_size);
    let pixel_bytes = dib.len() - bmi_size;
    assert!(width > 0 && height > 0);
    assert!(destination_width > 0 && destination_height > 0);
    assert!(source_width > 0 && source_height > 0);
    assert!(source_width <= width && source_height <= height);
    let mut record = vec![0; 108];
    put32(&mut record, 0, 116);
    let size = (108 + dib.len()) as u32;
    put32(&mut record, 4, size);
    for (index, value) in [
        x_dest,
        y_dest,
        x_dest.checked_add(destination_width - 1).unwrap(),
        y_dest.checked_add(destination_height - 1).unwrap(),
    ]
    .into_iter()
    .enumerate()
    {
        put32(&mut record, 8 + index * 4, value as u32);
    }
    put32(&mut record, 24, x_dest as u32);
    put32(&mut record, 28, y_dest as u32);
    put32(&mut record, 32, destination_width as u32);
    put32(&mut record, 36, destination_height as u32);
    put32(&mut record, 40, transparent_color);
    put32(&mut record, 52, 0x3f80_0000);
    put32(&mut record, 64, 0x3f80_0000);
    put32(&mut record, 76, background_color);
    put32(&mut record, 84, 108);
    put32(&mut record, 88, bmi_size as u32);
    put32(&mut record, 92, (108 + bmi_size) as u32);
    put32(&mut record, 96, pixel_bytes as u32);
    put32(&mut record, 100, source_width as u32);
    put32(&mut record, 104, source_height as u32);
    record.extend_from_slice(dib);
    record
}

fn emf_transparent_blt_record_at(
    dib: &[u8],
    x_dest: i32,
    y_dest: i32,
    transparent_color: u32,
    background_color: u32,
) -> Vec<u8> {
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    emf_transparent_blt_region_record_at(
        dib,
        x_dest,
        y_dest,
        width,
        height,
        width,
        height,
        transparent_color,
        background_color,
    )
}

fn emf_transparent_blt_record(dib: &[u8]) -> Vec<u8> {
    emf_transparent_blt_record_at(dib, 8, 10, 0x00c8_281e, 0x00ff_ffff)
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
    assert!(inspect(&emf(&[extreme], 97, 49)).is_ok());
    for (transparent, background) in [(0u32, 0x00ff_ffff), (0x00ff_ffff, 0)] {
        let record = emf_transparent_blt_record_at(&dib, 8, 10, transparent, background);
        assert!(inspect(&emf(&[record], 97, 49)).is_ok());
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
    assert!(inspect(&emf(&[extreme], 97, 49)).is_ok());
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
    assert!(inspect(&emf(std::slice::from_ref(&base), 97, 49)).is_ok());
    let mut invalid = Vec::new();

    for (offset, value) in [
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
    ] {
        let mut record = base.clone();
        put32(&mut record, offset, value);
        invalid.push(record);
    }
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
        let mut record = base.clone();
        put32(&mut record, 108 + offset, value);
        invalid.push(record);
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

    for record in invalid {
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
    assert!(inspect(&emf(
        &[path_record(59), base.clone(), path_record(60)],
        97,
        49
    ))
    .is_err());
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
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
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
        assert!(inspect(&emf(std::slice::from_ref(&base), 97, 49)).is_ok());
        for value in [1u32, if bits_per_pixel == 4 { 15 } else { 255 }] {
            let mut record = base.clone();
            put32(&mut record, 108 + 32, value);
            assert!(inspect(&emf(&[record], 97, 49)).is_err());
        }
        let mut record = base.clone();
        put32(&mut record, 148, 0x0100_0000);
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
        let mut record = base.clone();
        put32(&mut record, 88, 40);
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
        let mut record = base;
        put32(&mut record, 92, 148);
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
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
        assert!(inspect(&emf(std::slice::from_ref(&record), 97, 49)).is_ok());
        put32(&mut record, 108 + 32, 1);
        assert!(inspect(&emf(&[record], 97, 49)).is_err());
    }
}

#[test]
fn emf_transparent_blt_counts_pixels_against_aggregate_and_joint_limits() {
    let maximum = emf_transparent_blt_record(&wmf_dib_24(4096, 2, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        8192
    );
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
    assert_eq!(
        inspect(&emf(&[cropped], 1, 1)).unwrap().primitive_work,
        8192
    );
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
    assert_eq!(inspect(&emf(&[scaled], 1, 1)).unwrap().primitive_work, 8192);
    let repeated = vec![maximum; 5];
    assert_eq!(
        inspect(&emf(&repeated[..4], 1, 1)).unwrap().primitive_work,
        32768
    );
    assert!(inspect(&emf(&repeated, 1, 1)).is_err());
    for (width, height) in [(4097, 1), (1, 4097)] {
        let oversized = emf_transparent_blt_record(&wmf_dib_24(width, height, 0));
        assert!(inspect(&emf(&[oversized], 1, 1)).is_err());
    }

    let balanced = emf_transparent_blt_record(&wmf_dib_24(1024, 2, 0));
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&balanced), 128, 256))
            .unwrap()
            .primitive_work,
        2048
    );
    assert!(inspect(&emf(&[balanced], 129, 256)).is_err());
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
                        let pixels = super::decode(&emf(&records, 97, 49)).unwrap().to_rgba8();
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
                let pixels = super::decode(&emf(&records, 97, 49)).unwrap().to_rgba8();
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
                for point in [(7, 10), (11, 10), (8, 9), (8, 12)] {
                    assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
                }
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
            for point in [
                (7, 10),
                (8 + destination_width as u32, 10),
                (8, 9),
                (8, 10 + destination_height as u32),
            ] {
                assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
            }
        }
    }
}

#[cfg(windows)]
fn emf_transparent_blt_tall_pixels(
    record: Vec<u8>,
    destination_width: usize,
    destination_height: usize,
    with_background: bool,
) -> image::RgbaImage {
    let mut records = Vec::new();
    if with_background {
        records.extend([
            emf_record(39, &[1, 0, 0x0000_ffff, 0]),
            emf_record(37, &[1]),
            emf_record(37, &[0x8000_0008u32 as i32]),
            emf_record(
                43,
                &[
                    8,
                    10,
                    8 + destination_width as i32,
                    10 + destination_height as i32,
                ],
            ),
            emf_record(37, &[0x8000_0000u32 as i32]),
            emf_record(40, &[1]),
        ]);
    }
    records.push(record);
    super::decode(&emf(&records, 97, 49)).unwrap().to_rgba8()
}

#[cfg(windows)]
fn assert_emf_transparent_blt_tall_pixels(
    pixels: &image::RgbaImage,
    bits_per_pixel: u16,
    top_down: bool,
    case: (usize, usize, usize, usize),
    background: [u8; 4],
) {
    let (dib_width, dib_height, destination_width, destination_height) = case;
    assert_eq!(pixels.dimensions(), (98, 50));
    for y in 9..=(10 + destination_height as u32) {
        for x in 7..=(8 + destination_width as u32) {
            let local_x = i64::from(x) - 8;
            let local_y = i64::from(y) - 10;
            let expected = if (0..destination_width as i64).contains(&local_x)
                && (0..destination_height as i64).contains(&local_y)
            {
                let rgb = transparent_blt_tall_pixel_rgb(
                    bits_per_pixel,
                    local_x as usize,
                    local_y as usize,
                );
                if rgb == TRANSPARENT_BLT_TALL_RGB {
                    background
                } else {
                    [rgb[0], rgb[1], rgb[2], 255]
                }
            } else {
                [0, 0, 0, 0]
            };
            assert_eq!(
                pixels.get_pixel(x, y).0,
                expected,
                "bits={bits_per_pixel} top_down={top_down} source={dib_width}x{dib_height} destination={destination_width}x{destination_height} at ({x}, {y})"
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

fn emf_palette_create_bytes(
    index: u32,
    version: u16,
    declared_entries: u16,
    payload: &[u8],
) -> Vec<u8> {
    let mut record = vec![0; 16];
    put32(&mut record, 0, 49);
    put32(&mut record, 4, (16 + payload.len()) as u32);
    put32(&mut record, 8, index);
    put16(&mut record, 12, version);
    put16(&mut record, 14, declared_entries);
    record.extend_from_slice(payload);
    record
}

fn emf_palette_create(index: u32, entries: u16, fill: u8) -> Vec<u8> {
    let payload = vec![fill; usize::from(entries) * 4];
    emf_palette_create_bytes(index, 0x0300, entries, &payload)
}

fn emf_palette_entries_bytes(index: u32, start: u32, count: u32, payload: &[u8]) -> Vec<u8> {
    let mut record = vec![0; 20];
    put32(&mut record, 0, 50);
    put32(&mut record, 4, (20 + payload.len()) as u32);
    put32(&mut record, 8, index);
    put32(&mut record, 12, start);
    put32(&mut record, 16, count);
    record.extend_from_slice(payload);
    record
}

fn emf_palette_entries(index: u32, start: u32, count: u32, fill: u8) -> Vec<u8> {
    let payload = vec![fill; count as usize * 4];
    emf_palette_entries_bytes(index, start, count, &payload)
}

fn emf_palette_select(index: u32) -> Vec<u8> {
    emf_record(48, &[index as i32])
}

fn emf_palette_resize(index: u32, entries: u32) -> Vec<u8> {
    emf_record(51, &[index as i32, entries as i32])
}

fn emf_palette_realize() -> Vec<u8> {
    emf_record(52, &[])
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
    assert_eq!(inspect(&emf(&records, 96, 48)).unwrap().primitive_work, 12);
    assert_eq!(
        inspect(&emf(&[emf_palette_realize()], 1, 1))
            .unwrap()
            .primitive_work,
        1
    );
    assert!(inspect(&emf(&[emf_palette_select(0x8000_000f)], 1, 1)).is_ok());
}

#[test]
fn emf_palette_records_reject_invalid_layouts_objects_and_paths() {
    let palette = emf_palette_create(1, 2, 0);
    let brush = emf_record(39, &[1, 0, 0x0000_00ff, 0]);
    assert!(inspect(&emf(std::slice::from_ref(&palette), 96, 48)).is_ok());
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

    for records in invalid {
        assert!(inspect(&emf(&records, 96, 48)).is_err());
    }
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
        assert!(inspect(&emf(&records, 96, 48)).is_err());
    }
    for record in [
        emf_palette_select(0x8000_000f),
        emf_palette_create(2, 1, 0),
        emf_palette_realize(),
        emf_record(37, &[0x8000_000fu32 as i32]),
    ] {
        assert!(inspect(&emf(&[mono.clone(), record], 96, 48)).is_err());
    }
    assert!(inspect(&emf(
        &[
            palette.clone(),
            emf_palette_select(2),
            emf_palette_select(0x8000_000f),
            emf_record(40, &[2]),
            mono,
        ],
        96,
        48
    ))
    .is_err());
    assert!(inspect(&emf(
        &[palette.clone(), emf_palette_select(2), color.clone(),],
        96,
        48
    ))
    .is_ok());
    assert!(inspect(&emf(&[color, palette], 96, 48)).is_ok());
}

#[test]
fn emf_palette_records_charge_entries_and_enforce_work_limits() {
    let full = emf_palette_create(1, 1024, 0);
    let set_full = emf_palette_entries(1, 0, 1024, 0);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&full), 1, 1))
            .unwrap()
            .primitive_work,
        1024
    );
    assert_eq!(
        inspect(&emf(
            &[
                full.clone(),
                emf_palette_select(1),
                set_full.clone(),
                emf_palette_realize()
            ],
            1,
            1
        ))
        .unwrap()
        .primitive_work,
        3072
    );
    assert_eq!(
        inspect(&emf(
            &[emf_palette_create(1, 1, 0), emf_palette_resize(1, 1024)],
            1,
            1
        ))
        .unwrap()
        .primitive_work,
        1025
    );

    let mut exact = vec![full.clone()];
    for _ in 0..31 {
        exact.push(set_full.clone());
    }
    assert_eq!(inspect(&emf(&exact, 1, 1)).unwrap().primitive_work, 32768);
    let mut over = exact;
    over.push(set_full);
    assert!(inspect(&emf(&over, 1, 1)).is_err());

    assert_eq!(
        inspect(&emf(&[emf_palette_realize()], 1, 1))
            .unwrap()
            .primitive_work,
        1
    );
    assert!(inspect(&emf(std::slice::from_ref(&full), 256, 256)).is_ok());
    assert!(inspect(&emf(&[full], 257, 256)).is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_palette_records_leave_private_memory_pixels_unchanged() {
    let baseline = super::decode(&red_emf(96, 48)).unwrap().to_rgba8();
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
        let pixels = super::decode(&emf(&records, 96, 48)).unwrap().to_rgba8();
        assert_eq!(pixels.dimensions(), baseline.dimensions());
        assert_eq!(
            pixels.as_raw(),
            baseline.as_raw(),
            "generic_selection={generic_selection}"
        );
    }
}

fn wmf_palette_create_bytes(version: u16, declared_entries: u16, payload: &[u8]) -> Vec<u8> {
    let mut record = vec![0; 10];
    put16(&mut record, 4, 0x00f7);
    put16(&mut record, 6, version);
    put16(&mut record, 8, declared_entries);
    record.extend_from_slice(payload);
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

fn wmf_palette_create(entries: u16, fill: u8) -> Vec<u8> {
    let payload = vec![fill; usize::from(entries) * 4];
    wmf_palette_create_bytes(0x0300, entries, &payload)
}

fn wmf_palette_entries_bytes(start: u16, count: u16, payload: &[u8]) -> Vec<u8> {
    let mut record = vec![0; 10];
    put16(&mut record, 4, 0x0037);
    put16(&mut record, 6, start);
    put16(&mut record, 8, count);
    record.extend_from_slice(payload);
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

fn wmf_palette_entries(start: u16, count: u16, fill: u8) -> Vec<u8> {
    let payload = vec![fill; usize::from(count) * 4];
    wmf_palette_entries_bytes(start, count, &payload)
}

fn wmf_palette_animate_bytes(start: u16, count: u16, payload: &[u8]) -> Vec<u8> {
    let mut record = vec![0; 10];
    put16(&mut record, 4, 0x0436);
    put16(&mut record, 6, start);
    put16(&mut record, 8, count);
    record.extend_from_slice(payload);
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

fn wmf_palette_animate(start: u16, count: u16, fill: u8) -> Vec<u8> {
    let payload = vec![fill; usize::from(count) * 4];
    wmf_palette_animate_bytes(start, count, &payload)
}

fn wmf_palette_select(index: u16) -> Vec<u8> {
    wmf_record(0x0234, &[index])
}

fn wmf_palette_resize(entries: u16) -> Vec<u8> {
    wmf_record(0x0139, &[entries])
}

fn wmf_palette_realize() -> Vec<u8> {
    wmf_record(0x0035, &[])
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
    assert_eq!(inspect(&wmf(&records, 96, 48)).unwrap().primitive_work, 14);
    assert_eq!(
        inspect(&recorded_frame_wmf(&records, [0, 0, 96, 48]))
            .unwrap()
            .primitive_work,
        14
    );
    assert_eq!(
        inspect(&wmf(&[wmf_palette_realize()], 1, 1))
            .unwrap()
            .primitive_work,
        1
    );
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
    assert_eq!(inspect(&wmf(&records, 96, 48)).unwrap().primitive_work, 11);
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
    for records in invalid {
        assert!(inspect(&wmf(&records, 96, 48)).is_err());
    }
}

#[test]
fn wmf_palette_records_reject_invalid_layouts_objects_and_selection() {
    let palette = wmf_palette_create(2, 0);
    let brush = wmf_record(0x02fc, &[0, 0xff, 0, 0]);
    assert!(inspect(&wmf(std::slice::from_ref(&palette), 96, 48)).is_ok());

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
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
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
    for records in invalid {
        assert!(inspect(&wmf(&records, 96, 48)).is_err());
    }

    let exhausted = vec![wmf_palette_create(1, 0); 9];
    assert!(inspect(&wmf(&exhausted, 96, 48)).is_err());

    assert!(inspect(&wmf(
        &[
            palette,
            wmf_palette_select(0),
            wmf_record(0x001e, &[]),
            wmf_palette_resize(3),
            wmf_record(0x0127, &[0xffff]),
            wmf_palette_entries(0, 3, 0),
        ],
        96,
        48
    ))
    .is_ok());
}

#[test]
fn wmf_palette_records_charge_entries_and_enforce_work_limits() {
    let full = wmf_palette_create(1024, 0);
    let set_full = wmf_palette_entries(0, 1024, 0);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&full), 1, 1))
            .unwrap()
            .primitive_work,
        1024
    );
    assert_eq!(
        inspect(&wmf(
            &[
                full.clone(),
                wmf_palette_select(0),
                set_full.clone(),
                wmf_palette_realize(),
            ],
            1,
            1
        ))
        .unwrap()
        .primitive_work,
        3072
    );
    assert_eq!(
        inspect(&wmf(
            &[
                wmf_palette_create(1, 0),
                wmf_palette_select(0),
                wmf_palette_resize(1024),
            ],
            1,
            1
        ))
        .unwrap()
        .primitive_work,
        1025
    );

    let mut exact = vec![full.clone(), wmf_palette_select(0)];
    for _ in 0..31 {
        exact.push(set_full.clone());
    }
    assert_eq!(inspect(&wmf(&exact, 1, 1)).unwrap().primitive_work, 32768);
    let mut over = exact;
    over.push(set_full);
    assert!(inspect(&wmf(&over, 1, 1)).is_err());

    assert!(inspect(&wmf(std::slice::from_ref(&full), 256, 256)).is_ok());
    assert!(inspect(&wmf(&[full], 257, 256)).is_err());
}

#[cfg(windows)]
#[test]
fn real_wmf_palette_records_leave_private_memory_pixels_unchanged() {
    let baseline = super::decode(&red_wmf()).unwrap().to_rgba8();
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
    let pixels = super::decode(&wmf(&records, 96, 48)).unwrap().to_rgba8();
    assert_eq!(pixels.dimensions(), baseline.dimensions());
    assert_eq!(pixels.as_raw(), baseline.as_raw());
}

fn wmf_set_dib_to_dev_bytes(dib: &[u8], header: [u16; 9]) -> Vec<u8> {
    let mut payload = Vec::with_capacity(18 + dib.len());
    for value in header {
        payload.extend_from_slice(&value.to_le_bytes());
    }
    payload.extend_from_slice(dib);
    wmf_byte_record(0x0d33, &payload)
}

fn wmf_set_dib_to_dev(dib: &[u8], x_dest: i16, y_dest: i16) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap());
    assert!(width > 0 && height != 0);
    let scan_count = height.unsigned_abs() as u16;
    wmf_set_dib_to_dev_bytes(
        dib,
        [
            0,
            scan_count,
            0,
            0,
            0,
            scan_count,
            width as u16,
            y_dest as u16,
            x_dest as u16,
        ],
    )
}

#[test]
fn wmf_set_dib_to_dev_admits_full_bottom_up_24_bit_copy() {
    for image_size in [0, 24] {
        let dib = wmf_dib_24(3, 2, image_size);
        let record = wmf_set_dib_to_dev(&dib, 8, 10);
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            6
        );
        let ordinary = recorded_frame_wmf(std::slice::from_ref(&record), [0, 0, 96, 48]);
        assert_eq!(inspect(&ordinary).unwrap().primitive_work, 6);

        let mut extremes = record;
        put16(&mut extremes, 20, i16::MIN as u16);
        put16(&mut extremes, 22, i16::MAX as u16);
        assert!(inspect(&wmf(&[extremes], 96, 48)).is_ok());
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
                assert_eq!(
                    inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                        .unwrap()
                        .primitive_work,
                    4
                );
                let ordinary = recorded_frame_wmf(std::slice::from_ref(&record), [0, 0, 96, 48]);
                assert_eq!(inspect(&ordinary).unwrap().primitive_work, 4);

                let mut extremes = record;
                put16(&mut extremes, 20, i16::MIN as u16);
                put16(&mut extremes, 22, i16::MAX as u16);
                assert!(inspect(&wmf(&[extremes], 96, 48)).is_ok());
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
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            16
        );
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
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .primitive_work,
            16
        );
    }

    let mut extremes = wmf_set_dib_to_dev_bytes(&dib, [0, 2, 0, 0, 1, 2, 2, 10, 8]);
    put16(&mut extremes, 20, i16::MIN as u16);
    put16(&mut extremes, 22, i16::MAX as u16);
    assert!(inspect(&wmf(&[extremes], 96, 48)).is_ok());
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
            let mut record = base.clone();
            put32(&mut record, dib_at + offset, value);
            invalid.push(record);
        }
        let mut bad_planes = base.clone();
        put16(&mut bad_planes, dib_at + 12, 2);
        invalid.push(bad_planes);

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

    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
}

#[test]
fn wmf_set_dib_to_dev_rejects_noncanonical_layouts_and_dib_variants() {
    let dib = wmf_dib_24(3, 2, 0);
    let base = wmf_set_dib_to_dev(&dib, 8, 10);
    let mut invalid = Vec::new();

    for (offset, value) in [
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
    ] {
        let mut record = base.clone();
        put16(&mut record, offset, value);
        invalid.push(record);
    }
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
        let mut record = base.clone();
        put32(&mut record, dib_at + offset, value);
        invalid.push(record);
    }
    for (offset, value) in [(12usize, 2u16), (14, 12)] {
        let mut record = base.clone();
        put16(&mut record, dib_at + offset, value);
        invalid.push(record);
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

    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }

    let unframed = wmf(&[wmf_set_dib_to_dev(&dib, 8, 10)], 96, 48)[22..].to_vec();
    assert!(inspect(&unframed).is_err());
}

#[test]
fn wmf_set_dib_to_dev_counts_pixels_against_aggregate_and_joint_limits() {
    let maximum = wmf_set_dib_to_dev(&wmf_dib_24(256, 128, 0), 0, 0);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&maximum), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    assert!(inspect(&wmf(&[maximum.clone(), maximum], 1, 1)).is_err());

    let oversized = wmf_set_dib_to_dev(&wmf_dib_24(257, 128, 0), 0, 0);
    assert!(inspect(&wmf(&[oversized], 1, 1)).is_err());

    let cropped = wmf_set_dib_to_dev_bytes(&wmf_dib_24(256, 128, 0), [0, 1, 0, 0, 255, 1, 1, 0, 0]);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&cropped), 1, 1))
            .unwrap()
            .primitive_work,
        32768
    );
    assert!(inspect(&wmf(&[cropped.clone(), cropped], 1, 1)).is_err());

    let balanced = wmf_set_dib_to_dev(&wmf_dib_24(256, 8, 0), 0, 0);
    assert!(inspect(&wmf(std::slice::from_ref(&balanced), 256, 128)).is_ok());
    assert!(inspect(&wmf(&[balanced], 257, 128)).is_err());

    for bits_per_pixel in [16u16, 32] {
        let maximum = wmf_set_dib_to_dev(&wmf_dib_direct(256, 128, bits_per_pixel, 0), 0, 0);
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&maximum), 1, 1))
                .unwrap()
                .primitive_work,
            32768
        );
        assert!(inspect(&wmf(&[maximum.clone(), maximum], 1, 1)).is_err());
        let cropped = wmf_set_dib_to_dev_bytes(
            &wmf_dib_direct(256, 128, bits_per_pixel, 0),
            [0, 1, 0, 0, 255, 1, 1, 0, 0],
        );
        assert_eq!(
            inspect(&wmf(std::slice::from_ref(&cropped), 1, 1))
                .unwrap()
                .primitive_work,
            32768
        );
        assert!(inspect(&wmf(&[cropped.clone(), cropped], 1, 1)).is_err());
        let oversized = wmf_set_dib_to_dev(&wmf_dib_direct(257, 128, bits_per_pixel, 0), 0, 0);
        assert!(inspect(&wmf(&[oversized], 1, 1)).is_err());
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
        let pixels = super::decode(&wmf(std::slice::from_ref(&record), 96, 48))
            .unwrap()
            .to_rgba8();
        assert_eq!(pixels.dimensions(), (96, 48));
        for (x, y, color) in expected {
            assert_eq!(
                pixels.get_pixel(x, y).0,
                color,
                "image_size={image_size} at ({x}, {y})"
            );
        }
        let ordinary = recorded_frame_wmf(&[record], [0, 0, 96, 48]);
        assert_eq!(super::decode(&ordinary).unwrap().to_rgba8(), pixels);
    }
}

#[cfg(windows)]
fn wmf_dib_direct_pattern(bits_per_pixel: u16, top_down: bool, image_size: u32) -> Vec<u8> {
    let signed_height = if top_down { -2 } else { 2 };
    let mut dib = wmf_dib_direct(2, signed_height, bits_per_pixel, image_size);
    let top = [[255u8, 0, 0], [0, 255, 0]];
    let bottom = [[0, 0, 255], [255, 255, 255]];
    let rows = if top_down {
        [top, bottom]
    } else {
        [bottom, top]
    };
    let stride = (2 * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    let pixel_bytes = usize::from(bits_per_pixel) / 8;
    for (row, colors) in rows.into_iter().enumerate() {
        for (column, rgb) in colors.into_iter().enumerate() {
            let offset = 40 + row * stride + column * pixel_bytes;
            if bits_per_pixel == 32 {
                dib[offset] = rgb[2];
                dib[offset + 1] = rgb[1];
                dib[offset + 2] = rgb[0];
                dib[offset + 3] = 0;
            } else {
                let color = match rgb {
                    [255, 0, 0] => 0x7c00u16,
                    [0, 255, 0] => 0x03e0,
                    [0, 0, 255] => 0x001f,
                    [255, 255, 255] => 0x7fff,
                    _ => unreachable!(),
                };
                dib[offset..offset + 2].copy_from_slice(&color.to_le_bytes());
            }
        }
    }
    dib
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
                let pixels = super::decode(&wmf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .to_rgba8();
                assert_eq!(pixels.dimensions(), (96, 48));
                for (x, y, color) in expected {
                    assert_eq!(
                        pixels.get_pixel(x, y).0,
                        color,
                        "bits={bits_per_pixel} top_down={top_down} image_size={image_size} at ({x}, {y})"
                    );
                }
                let ordinary = recorded_frame_wmf(&[record], [0, 0, 96, 48]);
                assert_eq!(super::decode(&ordinary).unwrap().to_rgba8(), pixels);
            }
        }
    }
}

#[cfg(windows)]
fn wmf_dib_direct_crop_pattern(bits_per_pixel: u16, top_down: bool, image_size: u32) -> Vec<u8> {
    let signed_height = if top_down { -4 } else { 4 };
    let mut dib = wmf_dib_direct(4, signed_height, bits_per_pixel, image_size);
    let stride = (4 * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    let pixel_bytes = usize::from(bits_per_pixel) / 8;
    for logical_y in 0..4usize {
        let row = if top_down { logical_y } else { 3 - logical_y };
        for x in 0..4usize {
            let color = dib_crop_color(x, logical_y);
            let offset = 40 + row * stride + x * pixel_bytes;
            if bits_per_pixel == 32 {
                dib[offset] = color[2];
                dib[offset + 1] = color[1];
                dib[offset + 2] = color[0];
                dib[offset + 3] = 0;
            } else {
                let red = u16::from(color[0]) >> 3;
                let green = u16::from(color[1]) >> 3;
                let blue = u16::from(color[2]) >> 3;
                let value = (red << 10) | (green << 5) | blue;
                dib[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
            }
        }
    }
    dib
}

#[cfg(windows)]
fn direct_color_16(color: [u8; 4]) -> [u8; 4] {
    let expand = |channel: u8| {
        let value = channel >> 3;
        (value << 3) | (value >> 2)
    };
    [expand(color[0]), expand(color[1]), expand(color[2]), 255]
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
                let pixels = super::decode(&wmf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .to_rgba8();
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
                for point in [
                    (7, 10),
                    (8 + u32::from(width), 10),
                    (8, 9),
                    (8, 10 + u32::from(height)),
                ] {
                    assert_eq!(
                        pixels.get_pixel(point.0, point.1).0,
                        [0, 0, 0, 0],
                        "top_down={top_down} height={height} x_dib={x_dib} width={width} at {point:?}"
                    );
                }
                if height == 2 && x_dib == 1 {
                    let ordinary = recorded_frame_wmf(&[record], [0, 0, 96, 48]);
                    assert_eq!(super::decode(&ordinary).unwrap().to_rgba8(), pixels);
                }
            }
        }
    }

    for bits_per_pixel in [1u16, 4, 8] {
        for top_down in [false, true] {
            let (palette, dib) = indexed_pattern_fixture(bits_per_pixel, 4, top_down, 0, false);
            let record = wmf_set_dib_to_dev_bytes(&dib, [0, 2, 0, 0, 1, 2, 2, 10, 8]);
            let pixels = super::decode(&wmf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .to_rgba8();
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
            for point in [(7, 10), (10, 10), (8, 9), (8, 12)] {
                assert_eq!(
                    pixels.get_pixel(point.0, point.1).0,
                    [0, 0, 0, 0],
                    "bits={bits_per_pixel} top_down={top_down} at {point:?}"
                );
            }
        }
    }

    for bits_per_pixel in [16u16, 32] {
        for top_down in [false, true] {
            let dib = wmf_dib_direct_crop_pattern(bits_per_pixel, top_down, 0);
            let record = wmf_set_dib_to_dev_bytes(&dib, [0, 2, 0, 0, 1, 2, 2, 10, 8]);
            let pixels = super::decode(&wmf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .to_rgba8();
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
            for point in [(7, 10), (10, 10), (8, 9), (8, 12)] {
                assert_eq!(
                    pixels.get_pixel(point.0, point.1).0,
                    [0, 0, 0, 0],
                    "bits={bits_per_pixel} top_down={top_down} at {point:?}"
                );
            }
        }
    }
}

fn wmf_escape_declared(function: u16, declared: u16, payload: &[u8]) -> Vec<u8> {
    assert_eq!(payload.len() % 2, 0);
    let mut body = Vec::with_capacity(4 + payload.len());
    body.extend_from_slice(&function.to_le_bytes());
    body.extend_from_slice(&declared.to_le_bytes());
    body.extend_from_slice(payload);
    wmf_byte_record(0x0626, &body)
}

fn wmf_escape_record(function: u16, payload: &[u8]) -> Vec<u8> {
    wmf_escape_declared(function, payload.len() as u16, payload)
}

fn wmf_neutral_escape_records() -> Vec<Vec<u8>> {
    vec![
        wmf_escape_record(8, &[25, 0]),
        wmf_escape_record(14, &[]),
        wmf_escape_record(15, &[]),
        wmf_escape_record(15, b"hello\0"),
        wmf_escape_record(17, &[2, 0]),
        wmf_escape_record(21, &[1, 0]),
        wmf_escape_record(22, &[2, 0]),
        wmf_escape_record(23, &[4, 0]),
        wmf_escape_record(32, &[1, 0]),
        wmf_escape_record(33, &[1, 0]),
        wmf_escape_record(38, &[1, 0]),
        wmf_escape_record(39, &[7, 0]),
    ]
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
    assert_eq!(
        inspect(&wmf(&with_escapes, 96, 48)).unwrap().primitive_work,
        baseline
    );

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
    assert_eq!(
        inspect(&wmf(&[max_comment], 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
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
    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
}

#[cfg(windows)]
#[test]
fn real_wmf_neutral_escapes_leave_private_memory_pixels_unchanged() {
    let baseline = super::decode(&red_wmf()).unwrap().to_rgba8();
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
    let pixels = super::decode(&wmf(&records, 96, 48)).unwrap().to_rgba8();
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
        super::decode(&wmf(&records, 96, 48)).unwrap().to_rgba8()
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

#[cfg(windows)]
#[allow(clippy::too_many_arguments)]
fn assert_wmf_indexed_dib_pixels(
    pixels: &image::RgbaImage,
    palette: &[u32],
    bits_per_pixel: u16,
    source_x: usize,
    source_y: usize,
    width: usize,
    height: usize,
    destination_x: u32,
    destination_y: u32,
) {
    for y in 0..height {
        for x in 0..width {
            let index = usize::from(indexed_pattern_index(
                bits_per_pixel,
                source_x + x,
                source_y + y,
            ));
            let color = palette[index];
            let expected = [(color >> 16) as u8, (color >> 8) as u8, color as u8, 255];
            assert_eq!(
                pixels
                    .get_pixel(destination_x + x as u32, destination_y + y as u32)
                    .0,
                expected,
                "bits={bits_per_pixel} source=({},{}) at ({x}, {y})",
                source_x + x,
                source_y + y
            );
        }
    }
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
                        assert_eq!(
                            inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                                .unwrap()
                                .primitive_work,
                            16
                        );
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
                assert_eq!(
                    inspect(&wmf(std::slice::from_ref(&record), 96, 48))
                        .unwrap()
                        .primitive_work,
                    64
                );
            }
        }
    }

    let palette = indexed_pattern_palette(4);
    let maximum = indexed_pattern_dib(256, 128, 4, &palette, 0, 0);
    let record = wmf_dib_record(false, &maximum);
    assert_eq!(
        inspect(&wmf(std::slice::from_ref(&record), 1, 1))
            .unwrap()
            .primitive_work,
        32_768
    );
    assert!(inspect(&wmf(&[record.clone(), record], 1, 1)).is_err());
}

#[test]
fn wmf_indexed_dib_transfers_reject_unsupported_depths_and_palette_layouts() {
    let (_, dib) = indexed_pattern_fixture(4, 4, false, 0, false);
    let base = wmf_dib_record(false, &dib);
    let dib_at = 22;
    let mut invalid = Vec::new();

    for bits in [0u16, 1, 2, 3, 16, 32] {
        let mut record = base.clone();
        put16(&mut record, dib_at + 14, bits);
        invalid.push(record);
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
        let mut record = base.clone();
        put32(&mut record, dib_at + offset, value);
        invalid.push(record);
    }
    let mut record = base.clone();
    put16(&mut record, dib_at + 12, 2);
    invalid.push(record);
    let mut record = base.clone();
    put32(&mut record, dib_at + 40, 0x0100_0000);
    invalid.push(record);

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
        let mut record = set_base.clone();
        put16(&mut record, 24 + 14, bits);
        invalid.push(record);
    }

    for record in invalid {
        assert!(inspect(&wmf(&[record], 96, 48)).is_err());
    }
}

#[cfg(windows)]
#[test]
fn real_wmf_indexed_dib_transfers_render_exact_palette_pixels() {
    for bits_per_pixel in [4u16, 8] {
        for top_down in [false, true] {
            let (palette, dib) = indexed_pattern_fixture(bits_per_pixel, 4, top_down, 0, false);
            for stretch in [false, true] {
                let record = wmf_dib_record(stretch, &dib);
                let pixels = super::decode(&wmf(std::slice::from_ref(&record), 96, 48))
                    .unwrap()
                    .to_rgba8();
                assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 0, 0, 4, 4, 8, 10);
                for point in [(7, 10), (12, 10), (8, 9), (8, 14)] {
                    assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
                }
            }
            let mut mirrored = wmf_dib_record(true, &dib);
            for (offset, value) in [(20usize, -4i16), (22, -4), (24, 10), (26, 10)] {
                put16(&mut mirrored, offset, value as u16);
            }
            let pixels = super::decode(&wmf(&[mirrored], 96, 48)).unwrap().to_rgba8();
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
            let pixels = super::decode(&wmf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .to_rgba8();
            assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 0, 0, 4, 4, 8, 10);
            let record = wmf_set_dib_to_dev(&dib, 8, 10);
            let pixels = super::decode(&wmf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .to_rgba8();
            assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 0, 0, 4, 4, 8, 10);
        }

        let (palette, dib) = indexed_pattern_fixture(bits_per_pixel, 4, false, 0, true);
        let pixels = super::decode(&wmf(
            std::slice::from_ref(&wmf_dib_record(false, &dib)),
            96,
            48,
        ))
        .unwrap()
        .to_rgba8();
        assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 0, 0, 4, 4, 8, 10);

        let records = [
            wmf_palette_create(2, 0xff),
            wmf_palette_select(0),
            wmf_palette_realize(),
            wmf_dib_record(false, &dib),
        ];
        let pixels = super::decode(&wmf(&records, 96, 48)).unwrap().to_rgba8();
        assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 0, 0, 4, 4, 8, 10);

        let (palette, dib) = indexed_pattern_fixture(bits_per_pixel, 4, false, 0, false);
        for stretch in [false, true] {
            let record = wmf_dib_crop_record(stretch, &dib, [1, 1, 2, 2], [8, 10, 2, 2]);
            let pixels = super::decode(&wmf(std::slice::from_ref(&record), 96, 48))
                .unwrap()
                .to_rgba8();
            assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 1, 1, 2, 2, 8, 10);
        }
        for top_down in [false, true] {
            let (palette, dib) = indexed_pattern_fixture(bits_per_pixel, 4, top_down, 0, false);
            let record = wmf_dib_crop_record(true, &dib, [1, 1, 2, 2], [10, 10, -2, -2]);
            let pixels = super::decode(&wmf(&[record], 96, 48)).unwrap().to_rgba8();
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
        let pixels = super::decode(&wmf(std::slice::from_ref(&crop), 96, 48))
            .unwrap()
            .to_rgba8();
        assert_wmf_indexed_dib_pixels(&pixels, &palette, bits_per_pixel, 1, 1, 2, 2, 8, 10);
    }

    for top_down in [false, true] {
        let (palette, mono) = indexed_pattern_fixture(1, 8, top_down, 0, false);
        let record = wmf_set_dib_to_dev(&mono, 8, 10);
        let pixels = super::decode(&wmf(std::slice::from_ref(&record), 96, 48))
            .unwrap()
            .to_rgba8();
        assert_wmf_indexed_dib_pixels(&pixels, &palette, 1, 0, 0, 8, 8, 8, 10);
        for point in [(7, 10), (16, 10), (8, 9), (8, 18)] {
            assert_eq!(pixels.get_pixel(point.0, point.1).0, [0, 0, 0, 0]);
        }
    }
}

#[cfg(windows)]
#[test]
fn real_emf_and_wmf_nested_restore_dc_restore_saved_brushes() {
    let emf_pixels = super::decode(&emf(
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
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(emf_pixels.get_pixel(48, 24).0, [255, 0, 0, 255]);

    let wmf_pixels = super::decode(&wmf(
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
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(wmf_pixels.get_pixel(48, 24).0, [0, 255, 0, 255]);
}

fn emf_escape_declared(kind: u32, function: u32, declared: u32, data: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(8 + data.len() + 3);
    body.extend_from_slice(&function.to_le_bytes());
    body.extend_from_slice(&declared.to_le_bytes());
    body.extend_from_slice(data);
    body.resize((body.len() + 3) & !3, 0);
    let mut record = Vec::with_capacity(8 + body.len());
    record.extend_from_slice(&kind.to_le_bytes());
    record.extend_from_slice(&((8 + body.len()) as u32).to_le_bytes());
    record.extend_from_slice(&body);
    record
}

fn emf_escape_record(kind: u32, function: u32, data: &[u8]) -> Vec<u8> {
    emf_escape_declared(kind, function, data.len() as u32, data)
}

fn emf_driver_name(name: &str) -> Vec<u8> {
    let mut driver: Vec<u8> = name
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    driver.extend_from_slice(&[0, 0]);
    driver
}

fn emf_named_escape_declared(
    function: u32,
    driver: &[u8],
    declared_driver: u32,
    data: &[u8],
    declared_data: u32,
) -> Vec<u8> {
    let mut body = Vec::with_capacity(12 + driver.len() + data.len() + 3);
    body.extend_from_slice(&function.to_le_bytes());
    body.extend_from_slice(&declared_driver.to_le_bytes());
    body.extend_from_slice(&declared_data.to_le_bytes());
    body.extend_from_slice(driver);
    body.extend_from_slice(data);
    body.resize((body.len() + 3) & !3, 0);
    let mut record = Vec::with_capacity(8 + body.len());
    record.extend_from_slice(&110u32.to_le_bytes());
    record.extend_from_slice(&((8 + body.len()) as u32).to_le_bytes());
    record.extend_from_slice(&body);
    record
}

fn emf_named_escape_record(function: u32, driver: &[u8], data: &[u8]) -> Vec<u8> {
    emf_named_escape_declared(
        function,
        driver,
        driver.len() as u32,
        data,
        data.len() as u32,
    )
}

fn emf_color_correct_palette(index: u32, first: u32, count: u32, reserved: u32) -> Vec<u8> {
    emf_record(
        111,
        &[index as i32, first as i32, count as i32, reserved as i32],
    )
}

fn emf_neutral_escape_records() -> Vec<Vec<u8>> {
    let mut records = Vec::new();
    for kind in [105u32, 106] {
        records.push(emf_escape_record(kind, 8, &[25, 0]));
        records.push(emf_escape_record(kind, 14, &[]));
        records.push(emf_escape_record(kind, 15, &[]));
        records.push(emf_escape_record(kind, 15, b"hello"));
        records.push(emf_escape_record(kind, 15, &[1, 2, 3]));
        records.push(emf_escape_record(kind, 17, &[2, 0]));
        records.push(emf_escape_record(kind, 21, &[1, 0]));
        records.push(emf_escape_record(kind, 22, &[2, 0]));
        records.push(emf_escape_record(kind, 23, &[4, 0]));
        records.push(emf_escape_record(kind, 32, &[1, 0]));
        records.push(emf_escape_record(kind, 33, &[1, 0]));
        records.push(emf_escape_record(kind, 38, &[1, 0]));
        records.push(emf_escape_record(kind, 39, &[7, 0]));
        records.push(emf_escape_record(kind, 39, &[0x55; 31]));
    }
    for driver in [
        emf_driver_name("WINSPOOL"),
        emf_driver_name("PSCRIPT5.DLL"),
        emf_driver_name("Unknown Driver"),
    ] {
        for function in [8u32, 14, 15, 17, 21, 22, 23, 32, 33, 38, 39] {
            records.push(emf_named_escape_record(function, &driver, &[7, 0]));
        }
        records.push(emf_named_escape_record(15, &driver, &[]));
        records.push(emf_named_escape_record(15, &driver, &[1, 2, 3]));
    }
    records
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
        assert!(inspect(&emf(std::slice::from_ref(record), 96, 48)).is_ok());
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
    assert_eq!(
        inspect(&emf(&interleaved, 96, 48)).unwrap().primitive_work,
        baseline.primitive_work
    );

    let mut padded_escape = emf_escape_record(105, 15, &[0x42]);
    let padding = padded_escape.len() - 3;
    padded_escape[padding..].fill(0x7f);
    assert!(inspect(&emf(std::slice::from_ref(&padded_escape), 96, 48)).is_ok());

    let short_driver = emf_driver_name("W");
    let mut padded_named = emf_named_escape_record(15, &short_driver, &[0x42]);
    let padding_start = 20 + short_driver.len() + 1;
    assert_eq!(padded_named.len(), (padding_start + 3) & !3);
    padded_named[padding_start..].fill(0x5a);
    assert!(inspect(&emf(std::slice::from_ref(&padded_named), 96, 48)).is_ok());

    let unicode_driver = emf_named_escape_record(15, &emf_driver_name("Wïnspool — драйвер"), &[1]);
    assert!(inspect(&emf(&[unicode_driver], 96, 48)).is_ok());

    let max_comment = emf_escape_record(106, 15, &vec![0x5a; 65_535]);
    assert_eq!(
        inspect(&emf(&[max_comment], 96, 48))
            .unwrap()
            .primitive_work,
        1
    );
    let max_named =
        emf_named_escape_record(15, &emf_driver_name(&"D".repeat(255)), &vec![0x5a; 65_535]);
    assert!(inspect(&emf(&[max_named], 96, 48)).is_ok());

    let bracket = [
        emf_escape_record(105, 15, b"inside"),
        emf_escape_record(106, 15, b"inside"),
        emf_named_escape_record(15, &emf_driver_name("WINSPOOL"), &[1, 2]),
    ];
    for record in bracket {
        assert!(inspect(&emf(std::slice::from_ref(&record), 96, 48)).is_ok());
        assert!(inspect(&emf(&[path_record(59), record, path_record(60)], 96, 48)).is_err());
    }
    assert!(inspect(&emf(&[path_record(59), path_record(60)], 96, 48)).is_ok());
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
    for record in invalid {
        assert!(inspect(&emf(&[record], 96, 48)).is_err());
    }
}

#[test]
fn emf_color_correct_palette_requires_existing_palette_ranges_and_work() {
    let palette = emf_palette_create(2, 4, 0xa5);
    assert_eq!(
        inspect(&emf(std::slice::from_ref(&palette), 96, 48))
            .unwrap()
            .primitive_work,
        4
    );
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
    assert_eq!(
        inspect(&emf(
            &[
                palette.clone(),
                emf_palette_select(2),
                emf_color_correct_palette(2, 0, 4, 0),
            ],
            96,
            48
        ))
        .unwrap()
        .primitive_work,
        8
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
    for records in invalid {
        assert!(inspect(&emf(&records, 96, 48)).is_err());
    }
    assert!(inspect(&emf(
        &[
            palette.clone(),
            emf_color_correct_palette(2, 0, 1, 0),
            color.clone(),
        ],
        96,
        48
    ))
    .is_ok());
    assert!(inspect(&emf(&[color, palette], 96, 48)).is_ok());

    let full = emf_palette_create(2, 1024, 0);
    let correct_full = emf_color_correct_palette(2, 0, 1024, 0);
    let mut records = vec![full.clone()];
    for _ in 0..31 {
        records.push(correct_full.clone());
    }
    assert_eq!(
        inspect(&emf(&records, 1, 1)).unwrap().primitive_work,
        32_768
    );
    records.push(correct_full);
    assert!(inspect(&emf(&records, 1, 1)).is_err());
}

#[cfg(windows)]
#[test]
fn real_emf_neutral_escapes_leave_private_memory_pixels_unchanged() {
    let baseline = super::decode(&red_emf(97, 49)).unwrap().to_rgba8();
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
    let pixels = super::decode(&emf(&records, 97, 49)).unwrap().to_rgba8();
    assert_eq!(pixels.dimensions(), baseline.dimensions());
    assert_eq!(pixels.as_raw(), baseline.as_raw());
}

#[cfg(windows)]
#[test]
fn real_emf_color_correct_palette_leaves_private_memory_pixels_unchanged() {
    let baseline = super::decode(&red_emf(96, 48)).unwrap().to_rgba8();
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
        let pixels = super::decode(&emf(&records, 96, 48)).unwrap().to_rgba8();
        assert_eq!(pixels.dimensions(), baseline.dimensions());
        assert_eq!(
            pixels.as_raw(),
            baseline.as_raw(),
            "generic_selection={generic_selection}"
        );
    }
}
