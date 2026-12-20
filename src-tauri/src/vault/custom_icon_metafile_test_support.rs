//! Fixtures and assertion helpers for custom icon metafile tests.
#![cfg_attr(not(windows), allow(dead_code))]

use super::super::admission::{inspect, Kind};

pub(super) fn put16(bytes: &mut [u8], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

pub(super) fn put32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

pub(super) fn emf_record(kind: u32, values: &[i32]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&kind.to_le_bytes());
    bytes.extend_from_slice(&(8 + values.len() as u32 * 4).to_le_bytes());
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

pub(super) fn emf_comment_record(data: &[u8]) -> Vec<u8> {
    let padded = (12 + data.len() + 3) & !3;
    let mut bytes = Vec::with_capacity(padded);
    bytes.extend_from_slice(&70u32.to_le_bytes());
    bytes.extend_from_slice(&(padded as u32).to_le_bytes());
    bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
    bytes.extend_from_slice(data);
    bytes.resize(padded, 0);
    bytes
}

pub(super) fn emf<T: AsRef<[u8]>>(records: &[T], width: u32, height: u32) -> Vec<u8> {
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
        bytes.extend_from_slice(record.as_ref());
    }
    bytes.extend_from_slice(&emf_record(14, &[0, 0, 20]));
    let length = bytes.len() as u32;
    put32(&mut bytes, 48, length);
    bytes
}

pub(super) fn red_emf(width: u32, height: u32) -> Vec<u8> {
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

pub(super) fn wmf_record(kind: u16, words: &[u16]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(3 + words.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&kind.to_le_bytes());
    for value in words {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

pub(super) fn checksum(bytes: &mut [u8]) {
    let mut value = 0;
    for offset in (0..20).step_by(2) {
        value ^= u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
    }
    put16(bytes, 20, value);
}

pub(super) fn wmf<T: AsRef<[u8]>>(records: &[T], width: u16, height: u16) -> Vec<u8> {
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
        .map(|r| r.as_ref().len() / 2)
        .max()
        .unwrap_or(3)
        .max(3) as u32;
    put32(&mut bytes, 34, max);
    for record in records {
        bytes.extend_from_slice(record.as_ref());
    }
    bytes.extend_from_slice(&wmf_record(0, &[]));
    let words = (bytes.len() as u32 - 22) / 2;
    put32(&mut bytes, 28, words);
    bytes
}

pub(super) fn red_wmf() -> Vec<u8> {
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

pub(super) fn assert_emf_work<T: AsRef<[u8]>>(records: &[T], work: usize) {
    assert_emf_work_at(records, 97, 49, work);
}

pub(super) fn assert_emf_work_at<T: AsRef<[u8]>>(
    records: &[T],
    width: u32,
    height: u32,
    work: usize,
) {
    assert_eq!(
        inspect(&emf(records, width, height))
            .unwrap()
            .primitive_work,
        work
    );
}

pub(super) fn assert_emf_admitted<T: AsRef<[u8]>>(records: &[T], work: usize) {
    let admitted = inspect(&emf(records, 97, 49)).unwrap();
    assert_eq!(admitted.kind, Kind::Emf);
    assert_eq!(admitted.primitive_work, work);
}

pub(super) fn assert_emf_rejected<T: AsRef<[u8]>>(records: &[T]) {
    assert!(inspect(&emf(records, 97, 49)).is_err());
}

pub(super) fn assert_emf_rejected_at<T: AsRef<[u8]>>(records: &[T], width: u32, height: u32) {
    assert!(inspect(&emf(records, width, height)).is_err());
}

pub(super) fn assert_emf_ok<T: AsRef<[u8]>>(records: &[T]) {
    assert!(inspect(&emf(records, 97, 49)).is_ok());
}

pub(super) fn assert_emf_ok_at<T: AsRef<[u8]>>(records: &[T], width: u32, height: u32) {
    assert!(inspect(&emf(records, width, height)).is_ok());
}

pub(super) fn assert_wmf_work<T: AsRef<[u8]>>(records: &[T], work: usize) {
    assert_wmf_work_at(records, 96, 48, work);
}

pub(super) fn assert_wmf_work_at<T: AsRef<[u8]>>(
    records: &[T],
    width: u16,
    height: u16,
    work: usize,
) {
    assert_eq!(
        inspect(&wmf(records, width, height))
            .unwrap()
            .primitive_work,
        work
    );
}

pub(super) fn assert_wmf_rejected_at<T: AsRef<[u8]>>(records: &[T], width: u16, height: u16) {
    assert!(inspect(&wmf(records, width, height)).is_err());
}

pub(super) fn assert_wmf_ok<T: AsRef<[u8]>>(records: &[T]) {
    assert!(inspect(&wmf(records, 96, 48)).is_ok());
}

pub(super) fn assert_wmf_ok_at<T: AsRef<[u8]>>(records: &[T], width: u16, height: u16) {
    assert!(inspect(&wmf(records, width, height)).is_ok());
}

pub(super) fn assert_wmf_placeable<T: AsRef<[u8]>>(records: &[T], work: usize) {
    let admitted = inspect(&wmf(records, 96, 48)).unwrap();
    assert_eq!(
        admitted.kind,
        Kind::Wmf {
            bounds: [0, 0, 96, 48],
            inch: 96
        }
    );
    assert_eq!(admitted.primitive_work, work);
}

pub(super) fn assert_wmf_framed<T: AsRef<[u8]>>(records: &[T], work: usize) {
    let admitted = inspect(&recorded_frame_wmf(records, [0, 0, 96, 48])).unwrap();
    assert_eq!(
        admitted.kind,
        Kind::WmfRecordFrame {
            bounds: [0, 0, 96, 48]
        }
    );
    assert_eq!(admitted.primitive_work, work);
}

pub(super) fn assert_wmf_rejected<T: AsRef<[u8]>>(records: &[T]) {
    assert!(inspect(&wmf(records, 96, 48)).is_err());
}

pub(super) fn assert_emf_invalid(invalid: &[Vec<u8>], width: u32, height: u32) {
    for record in invalid {
        assert!(inspect(&emf(std::slice::from_ref(record), width, height)).is_err());
    }
}

pub(super) fn assert_emf_invalid_in(invalid: &[Vec<u8>], width: u32, height: u32, context: &str) {
    for record in invalid {
        assert!(
            inspect(&emf(std::slice::from_ref(record), width, height)).is_err(),
            "{context}"
        );
    }
}

pub(super) fn assert_emf_sequences_invalid(invalid: &[Vec<Vec<u8>>], width: u32, height: u32) {
    for records in invalid {
        assert!(inspect(&emf(records, width, height)).is_err());
    }
}

pub(super) fn assert_wmf_invalid(invalid: &[Vec<u8>], width: u16, height: u16) {
    for record in invalid {
        assert!(inspect(&wmf(std::slice::from_ref(record), width, height)).is_err());
    }
}

pub(super) fn assert_wmf_invalid_in(invalid: &[Vec<u8>], width: u16, height: u16, context: &str) {
    for record in invalid {
        assert!(
            inspect(&wmf(std::slice::from_ref(record), width, height)).is_err(),
            "{context}"
        );
    }
}

pub(super) fn assert_wmf_sequences_invalid(invalid: &[Vec<Vec<u8>>], width: u16, height: u16) {
    for records in invalid {
        assert!(inspect(&wmf(records, width, height)).is_err());
    }
}

pub(super) fn extend32_i32(out: &mut Vec<Vec<u8>>, base: &[u8], mutations: &[(usize, i32)]) {
    out.extend(
        mutations
            .iter()
            .map(|&(offset, value)| mutated32(base, offset, value as u32)),
    );
}

pub(super) fn extend16_i32(out: &mut Vec<Vec<u8>>, base: &[u8], mutations: &[(usize, i16)]) {
    out.extend(
        mutations
            .iter()
            .map(|&(offset, value)| mutated16(base, offset, value as u16)),
    );
}

pub(super) fn extend8(out: &mut Vec<Vec<u8>>, base: &[u8], mutations: &[(usize, u8)]) {
    out.extend(
        mutations
            .iter()
            .map(|&(offset, value)| mutated8(base, offset, value)),
    );
}

pub(super) fn extend32_grid_i32(
    out: &mut Vec<Vec<u8>>,
    base: &[u8],
    offsets: &[usize],
    values: &[i32],
) {
    for &offset in offsets {
        out.extend(
            values
                .iter()
                .map(|&value| mutated32(base, offset, value as u32)),
        );
    }
}

pub(super) fn mutated32_matrix(base: &[u8], offsets: &[usize], values: &[u32]) -> Vec<Vec<u8>> {
    offsets
        .iter()
        .flat_map(|&offset| {
            values
                .iter()
                .map(move |&value| mutated32(base, offset, value))
        })
        .collect()
}

#[cfg(windows)]
pub(super) fn decode_rgba(bytes: &[u8]) -> image::RgbaImage {
    super::super::decode(bytes).unwrap().to_rgba8()
}

#[cfg(windows)]
pub(super) fn decode_emf_rgba<T: AsRef<[u8]>>(
    records: &[T],
    width: u32,
    height: u32,
) -> image::RgbaImage {
    decode_rgba(&emf(records, width, height))
}

#[cfg(windows)]
pub(super) fn decode_wmf_rgba<T: AsRef<[u8]>>(
    records: &[T],
    width: u16,
    height: u16,
) -> image::RgbaImage {
    decode_rgba(&wmf(records, width, height))
}

#[cfg(windows)]
pub(super) fn assert_transparent_pixels(pixels: &image::RgbaImage, points: &[(u32, u32)]) {
    assert_transparent_pixels_in(pixels, points, "expected transparent pixel");
}

#[cfg(windows)]
pub(super) fn assert_transparent_pixels_in(
    pixels: &image::RgbaImage,
    points: &[(u32, u32)],
    context: &str,
) {
    for &(x, y) in points {
        assert_eq!(
            pixels.get_pixel(x, y).0,
            [0, 0, 0, 0],
            "{context} at ({x}, {y})"
        );
    }
}

#[cfg(windows)]
pub(super) fn assert_pixel_color(pixels: &image::RgbaImage, points: &[(u32, u32)], color: [u8; 4]) {
    for &(x, y) in points {
        assert_eq!(
            pixels.get_pixel(x, y).0,
            color,
            "expected {color:?} at ({x}, {y})"
        );
    }
}

#[cfg(windows)]
pub(super) fn assert_clear_alpha(pixels: &image::RgbaImage, points: &[(u32, u32)]) {
    for &(x, y) in points {
        assert_eq!(
            pixels.get_pixel(x, y).0[3],
            0,
            "expected zero alpha at ({x}, {y})"
        );
    }
}

#[cfg(windows)]
pub(super) fn count_red_text_pixels(pixels: &image::RgbaImage) -> usize {
    pixels
        .pixels()
        .filter(|pixel| pixel.0[3] != 0 && pixel.0[0] > pixel.0[1] && pixel.0[0] > pixel.0[2])
        .count()
}

#[cfg(windows)]
pub(super) fn count_red_text_pixels_in(
    pixels: &image::RgbaImage,
    x: std::ops::Range<u32>,
    y: std::ops::Range<u32>,
) -> usize {
    pixels
        .enumerate_pixels()
        .filter(|(px, py, pixel)| {
            x.contains(px)
                && y.contains(py)
                && pixel.0[3] != 0
                && pixel.0[0] > pixel.0[1]
                && pixel.0[0] > pixel.0[2]
        })
        .count()
}

#[cfg(windows)]
pub(super) fn count_visible_pixels_in(
    pixels: &image::RgbaImage,
    x: std::ops::Range<u32>,
    y: std::ops::Range<u32>,
) -> usize {
    pixels
        .enumerate_pixels()
        .filter(|(px, py, pixel)| x.contains(px) && y.contains(py) && pixel.0[3] != 0)
        .count()
}

#[cfg(windows)]
pub(super) fn assert_red_text_pixels(pixels: &image::RgbaImage, minimum: usize) {
    assert!(count_red_text_pixels(pixels) >= minimum);
}

#[cfg(windows)]
pub(super) fn assert_text_rendered(pixels: &image::RgbaImage, minimum: usize) {
    let count = pixels
        .pixels()
        .filter(|pixel| pixel.0[3] != 0 && pixel.0[0] > pixel.0[1])
        .count();
    assert!(
        count >= minimum,
        "expected at least {minimum} text pixels, got {count}"
    );
}

#[cfg(windows)]
pub(super) fn assert_opaque_text_box(
    pixels: &image::RgbaImage,
    x: std::ops::Range<u32>,
    y: std::ops::Range<u32>,
) {
    assert_eq!(pixels.get_pixel(78, 38).0, [0, 255, 0, 255]);
    assert_eq!(pixels.get_pixel(7, 8).0, [0, 0, 0, 0]);
    assert!(count_red_text_pixels_in(pixels, x, y) >= 5);
}

#[cfg(windows)]
pub(super) fn assert_crop_pixels(
    pixels: &image::RgbaImage,
    origin: (u32, u32),
    width: usize,
    height: usize,
    color: impl Fn(usize, usize) -> [u8; 4],
    context: &str,
) {
    for y in 0..height {
        for x in 0..width {
            assert_eq!(
                pixels.get_pixel(origin.0 + x as u32, origin.1 + y as u32).0,
                color(x, y),
                "{context} at ({x}, {y})"
            );
        }
    }
}

pub(super) fn mutated8(base: &[u8], offset: usize, value: u8) -> Vec<u8> {
    let mut record = base.to_vec();
    record[offset] = value;
    record
}

pub(super) fn mutated16(base: &[u8], offset: usize, value: u16) -> Vec<u8> {
    let mut record = base.to_vec();
    put16(&mut record, offset, value);
    record
}

pub(super) fn mutated32(base: &[u8], offset: usize, value: u32) -> Vec<u8> {
    let mut record = base.to_vec();
    put32(&mut record, offset, value);
    record
}

pub(super) fn extend16(out: &mut Vec<Vec<u8>>, base: &[u8], mutations: &[(usize, u16)]) {
    out.extend(
        mutations
            .iter()
            .map(|&(offset, value)| mutated16(base, offset, value)),
    );
}

pub(super) fn extend32(out: &mut Vec<Vec<u8>>, base: &[u8], mutations: &[(usize, u32)]) {
    out.extend(
        mutations
            .iter()
            .map(|&(offset, value)| mutated32(base, offset, value)),
    );
}

pub(super) fn mutated_many32(base: &[u8], mutations: &[(usize, u32)]) -> Vec<u8> {
    let mut record = base.to_vec();
    for &(offset, value) in mutations {
        put32(&mut record, offset, value);
    }
    record
}

#[cfg(windows)]
pub(super) const DIB_TEST_PIXELS: [(u32, u32, [u8; 4]); 10] = [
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

#[cfg(windows)]
pub(super) fn assert_dib_test_pixels(pixels: &image::RgbaImage, context: &str) {
    for &(x, y, color) in &DIB_TEST_PIXELS {
        assert_eq!(pixels.get_pixel(x, y).0, color, "{context} at ({x}, {y})");
    }
}

pub(super) fn curve_record(kind: u32, points: &[[i32; 2]]) -> Vec<u8> {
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

pub(super) fn red_curve_emf(kind: u32) -> Vec<u8> {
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

pub(super) fn red_round_rect_emf() -> Vec<u8> {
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

pub(super) fn recorded_frame_wmf<T: AsRef<[u8]>>(records: &[T], bounds: [i16; 4]) -> Vec<u8> {
    let mut framed: Vec<Vec<u8>> = vec![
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
    framed.extend(records.iter().map(|record| record.as_ref().to_vec()));
    wmf(&framed, 96, 48)[22..].to_vec()
}

pub(super) fn red_record_frame_wmf(bounds: [i16; 4]) -> Vec<u8> {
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

pub(super) fn red_round_rect_recorded_wmf(bounds: [i16; 4]) -> Vec<u8> {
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

pub(super) fn explicit_placeable_recorded_wmf(source: &[u8], bounds: [i16; 4]) -> Vec<u8> {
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

pub(super) fn red_path_fill_emf() -> Vec<u8> {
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

pub(super) fn red_clipped_emf() -> Vec<u8> {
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

pub(super) fn path_record(kind: u32) -> Vec<u8> {
    emf_record(kind, &[])
}

pub(super) fn path_rectangle_emf(trailer: Vec<Vec<u8>>) -> Vec<u8> {
    let mut records = vec![
        path_record(59),
        emf_record(42, &[8, 8, 88, 40]),
        path_record(60),
    ];
    records.extend(trailer);
    emf(&records, 96, 48)
}

pub(super) fn path_polyline_emf(count: usize, fill: bool) -> Vec<u8> {
    let points = vec![[0, 0]; count];
    let mut records = vec![path_record(59), curve_record(4, &points), path_record(60)];
    if fill {
        records.push(emf_record(62, &[0, 0, 96, 48]));
    }
    emf(&records, 1, 1)
}

pub(super) fn arc_record(
    kind: u32,
    box_values: [i32; 4],
    start: [i32; 2],
    end: [i32; 2],
) -> Vec<u8> {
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

pub(super) fn red_elliptical_arc_emf(kind: u32) -> Vec<u8> {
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

pub(super) fn red_polyline_to_emf(kind: u32) -> Vec<u8> {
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

pub(super) fn polydraw_record(kind: u32, points: &[[i32; 2]], types: &[u8]) -> Vec<u8> {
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

pub(super) fn red_polydraw_path_emf(kind: u32) -> Vec<u8> {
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

pub(super) fn red_polydraw_curve_emf(kind: u32) -> Vec<u8> {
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

pub(super) fn polypoly_record(kind: u32, groups: &[Vec<[i32; 2]>]) -> Vec<u8> {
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

pub(super) fn angle_arc_record(center: [i32; 2], radius: i32, start: f32, sweep: f32) -> Vec<u8> {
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

pub(super) fn red_polypolygon_emf(kind: u32) -> Vec<u8> {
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

pub(super) fn red_polypolyline_emf(kind: u32) -> Vec<u8> {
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

pub(super) fn red_angle_arc_emf() -> Vec<u8> {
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

pub(super) fn red_filled_canvas(clips: &[Vec<u8>]) -> Vec<u8> {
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

pub(super) fn xform_record(kind: u32, values: [f32; 6], mode: Option<u32>) -> Vec<u8> {
    let mut fields = values
        .iter()
        .map(|value| value.to_bits() as i32)
        .collect::<Vec<_>>();
    if let Some(mode) = mode {
        fields.push(mode as i32);
    }
    emf_record(kind, &fields)
}

pub(super) fn red_rectangle_after_records(
    records_to_apply: Vec<Vec<u8>>,
    bounds: [i32; 4],
) -> Vec<u8> {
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

pub(super) fn red_rectangle_with_transform(transform: Vec<u8>, bounds: [i32; 4]) -> Vec<u8> {
    red_rectangle_after_records(vec![transform], bounds)
}

pub(super) fn hatched_rectangle_emf(origin: Option<[i32; 2]>) -> Vec<u8> {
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

pub(super) fn miter_limit_record(limit: u32) -> Vec<u8> {
    emf_record(58, &[limit as i32])
}

pub(super) fn emf_geometric_miter_curve(limits: &[u32]) -> Vec<u8> {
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

pub(super) fn scaled_mapping_rectangle_emf(scale: Option<(u32, [i32; 4])>) -> Vec<u8> {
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

pub(super) fn region_data(rectangles: &[[i32; 4]]) -> Vec<u8> {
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

pub(super) fn region_record(mode: u32, rectangles: &[[i32; 4]]) -> Vec<u8> {
    let data = region_data(rectangles);
    let mut record = Vec::new();
    record.extend_from_slice(&75u32.to_le_bytes());
    record.extend_from_slice(&((16 + data.len()) as u32).to_le_bytes());
    record.extend_from_slice(&(data.len() as u32).to_le_bytes());
    record.extend_from_slice(&mode.to_le_bytes());
    record.extend_from_slice(&data);
    record
}

pub(super) fn wmf_region_record(bounds: [i16; 4], bands: &[(i16, i16, Vec<i16>)]) -> Vec<u8> {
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

pub(super) fn wmf_polypolygon_record(groups: &[Vec<[i16; 2]>]) -> Vec<u8> {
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

pub(super) fn wmf_scale_extent_record(kind: u16, operands: [i16; 4]) -> Vec<u8> {
    let words = operands.map(|value| value as u16);
    wmf_record(kind, &words)
}

pub(super) fn wmf_offset_origin_record(kind: u16, offsets: [i16; 2]) -> Vec<u8> {
    let words = offsets.map(|value| value as u16);
    wmf_record(kind, &words)
}

pub(super) fn wmf_with_red_brush(extra: Vec<Vec<u8>>) -> Vec<u8> {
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

pub(super) fn color_adjustment_record(fields: [i32; 12]) -> Vec<u8> {
    let mut record = vec![0u8; 32];
    put32(&mut record, 0, 23);
    put32(&mut record, 4, 32);
    for (index, value) in fields.iter().enumerate() {
        put16(&mut record, 8 + index * 2, *value as u16);
    }
    record
}

pub(super) fn gradient_fill_record(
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

pub(super) fn emf_ext_create_pen_record(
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

#[allow(clippy::too_many_arguments)]
pub(super) fn emf_ext_create_pen_dib_record(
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

pub(super) fn emf_ext_flood_fill_record(start: [i32; 2], color: u32, mode: u32) -> Vec<u8> {
    emf_record(53, &[start[0], start[1], color as i32, mode as i32])
}

pub(super) fn wmf_ext_flood_fill_record(start: [i16; 2], color: u32, mode: u16) -> Vec<u8> {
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

pub(super) fn wmf_flood_fill_record(start: [i16; 2], color: u32) -> Vec<u8> {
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

pub(super) fn wmf_patblt_record(rop: u32, x: i16, y: i16, width: i16, height: i16) -> Vec<u8> {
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

pub(super) fn wmf_bitblt_no_bitmap_record(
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

pub(super) fn wmf_stretchblt_no_bitmap_record(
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

pub(super) fn wmf_dib_bitblt_no_bitmap_record(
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

pub(super) fn wmf_dib_stretchblt_no_bitmap_record(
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

pub(super) fn emf_region_record(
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

pub(super) fn emf_force_ufi_mapping_record(ufi: [u32; 2]) -> Vec<u8> {
    emf_record(109, &[ufi[0] as i32, ufi[1] as i32])
}

pub(super) fn emf_set_linked_ufis_record(ufis: &[[u32; 2]], reserved: [u32; 2]) -> Vec<u8> {
    let mut values = Vec::with_capacity(3 + ufis.len() * 2);
    values.push(ufis.len() as i32);
    for ufi in ufis {
        values.extend([ufi[0] as i32, ufi[1] as i32]);
    }
    values.extend([reserved[0] as i32, reserved[1] as i32]);
    emf_record(119, &values)
}

pub(super) fn wmf_red_outline_with_rop2(mode: u16) -> Vec<u8> {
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

pub(super) fn emf_red_outline_with_rop2(mode: u32) -> Vec<u8> {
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

pub(super) fn wmf_byte_record(kind: u16, payload: &[u8]) -> Vec<u8> {
    assert_eq!(payload.len() % 2, 0);
    let words = 3 + payload.len() / 2;
    let mut record = Vec::with_capacity(6 + payload.len());
    record.extend_from_slice(&(words as u32).to_le_bytes());
    record.extend_from_slice(&kind.to_le_bytes());
    record.extend_from_slice(payload);
    record
}

pub(super) fn wmf_dib_24(width: i32, height: i32, image_size: u32) -> Vec<u8> {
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

pub(super) fn wmf_dib_direct(
    width: i32,
    height: i32,
    bits_per_pixel: u16,
    image_size: u32,
) -> Vec<u8> {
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

pub(super) fn wmf_dib_record(stretch: bool, dib: &[u8]) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap());
    assert!(width > 0 && height != 0);
    let source = [0, 0, width as i16, height.unsigned_abs() as i16];
    wmf_dib_crop_record(stretch, dib, source, [8, 10, source[2], source[3]])
}

pub(super) fn wmf_dib_crop_record(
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

#[cfg(windows)]
pub(super) fn wmf_dib_test_pattern(top_down: bool, image_size: u32) -> Vec<u8> {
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

pub(super) fn emf_dib_bmi_len(dib: &[u8]) -> usize {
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

pub(super) fn emf_destination_axis(origin: i32, extent: i32) -> (i32, i32) {
    if extent < 0 {
        (origin + extent + 1, origin)
    } else {
        (origin, origin + extent - 1)
    }
}

pub(super) fn emf_destination_bounds(
    destination_x: i32,
    destination_y: i32,
    destination_width: i32,
    destination_height: i32,
) -> [i32; 4] {
    let (left, right) = emf_destination_axis(destination_x, destination_width);
    let (top, bottom) = emf_destination_axis(destination_y, destination_height);
    [left, top, right, bottom]
}

pub(super) fn emf_bitmap_dib_invalid_records(
    dib: &[u8],
    header_offset: usize,
    base: Vec<u8>,
) -> Vec<Vec<u8>> {
    let cb_bmi = emf_dib_bmi_len(dib);
    let palette_bytes = cb_bmi - 40;
    let pixel_bytes = dib.len() - cb_bmi;
    let mut invalid = Vec::new();
    extend32(
        &mut invalid,
        &base,
        &[
            (80, 1),
            (88, cb_bmi as u32 - 1),
            (88, cb_bmi as u32 + 4),
            (92, (header_offset + cb_bmi - 4) as u32),
            (92, (header_offset + cb_bmi + 4) as u32),
            (96, pixel_bytes as u32 - 1),
            (96, pixel_bytes as u32 + 1),
        ],
    );

    let insert_at = header_offset + cb_bmi;
    let mut extra_palette = base[..insert_at].to_vec();
    extra_palette.extend_from_slice(&[0, 0, 0, 0]);
    extra_palette.extend_from_slice(&base[insert_at..]);
    let length = extra_palette.len() as u32;
    put32(&mut extra_palette, 4, length);
    put32(&mut extra_palette, 88, cb_bmi as u32 + 4);
    put32(&mut extra_palette, 92, (header_offset + cb_bmi + 4) as u32);
    invalid.push(extra_palette);

    extend32(
        &mut invalid,
        &base,
        &[
            (header_offset + 20, 1),
            (header_offset + 32, 1),
            (header_offset + 36, 1),
        ],
    );
    extend16(
        &mut invalid,
        &base,
        &[(header_offset + 12, 2), (header_offset + 16, 1)],
    );

    if palette_bytes > 0 {
        invalid.push(mutated32(&base, header_offset + 40, 0x0100_0000));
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

pub(super) fn emf_stretchdibits_record(dib: &[u8]) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    assert!(width > 0 && height > 0);
    emf_stretchdibits_crop_record(dib, 0, 0, width, height, 8, 10, width, height)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emf_stretchdibits_crop_record(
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

pub(super) fn assert_emf_dib_common_work_limits(encode: impl Fn(&[u8]) -> Vec<u8>) {
    let maximum = encode(&wmf_dib_24(256, 128, 0));
    assert_emf_work_at(std::slice::from_ref(&maximum), 1, 1, 32768);
    assert_emf_rejected_at(
        std::slice::from_ref(&encode(&wmf_dib_24(183, 180, 0))),
        1,
        1,
    );
    for (width, height) in [(4097, 1), (1, 4097)] {
        assert_emf_rejected_at(
            std::slice::from_ref(&encode(&wmf_dib_24(width, height, 0))),
            1,
            1,
        );
    }

    let repeated = encode(&wmf_dib_24(200, 100, 0));
    assert_emf_work_at(std::slice::from_ref(&repeated), 1, 1, 20000);
    assert_emf_rejected_at(&[repeated.clone(), repeated], 1, 1);

    let balanced = encode(&wmf_dib_24(256, 8, 0));
    assert_emf_work_at(std::slice::from_ref(&balanced), 128, 256, 2048);
    assert_emf_rejected_at(std::slice::from_ref(&balanced), 129, 256);
}

pub(super) fn emf_setdibits_record(dib: &[u8]) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    assert!(width > 0 && height > 0);
    emf_setdibits_crop_record(dib, 0, width, height, 8, 10)
}

pub(super) fn emf_setdibits_crop_record(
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

pub(super) fn emf_bitblt_record(dib: &[u8]) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    assert!(width > 0 && height > 0);
    emf_bitblt_crop_record(dib, 0, 0, width, height, 8, 10)
}

pub(super) fn emf_bitblt_crop_record(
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

pub(super) fn assert_bitblt_pair_work(dib: &[u8], work: usize) {
    let bitblt = emf_bitblt_crop_record(dib, 1, 0, 2, 4, 8, 10);
    assert_emf_work(std::slice::from_ref(&bitblt), work);
    let stretchblt = emf_stretchblt_crop_record(dib, 1, 1, 2, 2, 8, 10, 2, 2);
    assert_emf_work(std::slice::from_ref(&stretchblt), work);
}

pub(super) fn assert_bitblt_pair_rejected(dib: &[u8]) {
    let bitblt = emf_bitblt_crop_record(dib, 1, 0, 2, 4, 8, 10);
    assert_emf_rejected(std::slice::from_ref(&bitblt));
    let stretchblt = emf_stretchblt_crop_record(dib, 1, 1, 2, 2, 8, 10, 2, 2);
    assert_emf_rejected(std::slice::from_ref(&stretchblt));
}

pub(super) fn packed_24_bit_two_row_dib(dib: &[u8]) -> Vec<u8> {
    let mut packed = dib[..40].to_vec();
    for row in 0..2 {
        let start = 40 + row * 12;
        packed.extend_from_slice(&dib[start..start + 9]);
    }
    packed.extend_from_slice(&[0, 0]);
    packed
}

pub(super) fn dib_crop_pattern(top_down: bool, image_size: u32) -> Vec<u8> {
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

pub(super) fn dib_crop_color(x: usize, y: usize) -> [u8; 4] {
    [
        (30 + y * 50) as u8,
        (40 + x * 40) as u8,
        (200 - (x + y) * 10) as u8,
        255,
    ]
}

#[cfg(windows)]
pub(super) fn assert_emf_mirrored_pixels(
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

#[derive(Clone, Copy, Debug)]
pub(super) enum EmfDibCropKind {
    StretchDibits,
    StretchBlt,
}

impl EmfDibCropKind {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn crop(
        self,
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
        match self {
            Self::StretchDibits => emf_stretchdibits_crop_record(
                dib,
                source_x,
                source_y,
                source_width,
                source_height,
                destination_x,
                destination_y,
                destination_width,
                destination_height,
            ),
            Self::StretchBlt => emf_stretchblt_crop_record(
                dib,
                source_x,
                source_y,
                source_width,
                source_height,
                destination_x,
                destination_y,
                destination_width,
                destination_height,
            ),
        }
    }
}

#[cfg(windows)]
pub(super) fn assert_real_emf_mirrors(kind: EmfDibCropKind) {
    let mirrors = [[false, false], [true, false], [false, true], [true, true]];
    for top_down in [false, true] {
        for image_size in [0, 48] {
            let dib = dib_crop_pattern(top_down, image_size);
            for source in [[0usize, 0, 4, 4], [1, 1, 2, 2]] {
                let [_, _, width, height] = source;
                for mirror in mirrors {
                    let record = kind.crop(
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
                    let pixels = decode_emf_rgba(std::slice::from_ref(&record), 97, 49);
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
                    let record = kind.crop(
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
                    let pixels = decode_emf_rgba(std::slice::from_ref(&record), 97, 49);
                    assert_emf_mirrored_pixels(&pixels, source, [10, 10], mirror, |x, y| {
                        let color = palette[usize::from(indexed_pattern_index(bits, x, y))];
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
            let record = kind.crop(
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
            let pixels = decode_emf_rgba(std::slice::from_ref(&record), 97, 49);
            assert_emf_mirrored_pixels(&pixels, source, [10, 10], [true, true], dib_crop_color);
        }
    }
}

pub(super) fn emf_stretchblt_record(dib: &[u8]) -> Vec<u8> {
    assert!(dib.len() >= 40);
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    assert!(width > 0 && height > 0);
    emf_stretchblt_crop_record(dib, 0, 0, width, height, 8, 10, width, height)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emf_stretchblt_crop_record(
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

pub(super) fn pattern_dib(
    width: i32,
    height: i32,
    bits_per_pixel: u16,
    image_size: u32,
) -> Vec<u8> {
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

pub(super) const DIRECT_PATTERN_COLORS: [[u8; 4]; 4] = [
    [255, 0, 0, 255],
    [0, 255, 0, 255],
    [0, 0, 255, 255],
    [255, 255, 255, 255],
];

pub(super) fn direct_pattern_color(x: usize, y: usize) -> [u8; 4] {
    DIRECT_PATTERN_COLORS[(x + 2 * y) % DIRECT_PATTERN_COLORS.len()]
}

pub(super) fn direct_pattern_dib(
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

pub(super) fn mono_pattern_dib(image_size: u32) -> Vec<u8> {
    let mut dib = pattern_dib(8, 8, 1, image_size);
    for row in 0..8 {
        dib[40 + row * 4] = 0xaa;
    }
    dib
}

pub(super) fn indexed_pattern_palette(bits_per_pixel: u16) -> Vec<u32> {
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

pub(super) fn indexed_pattern_index(bits_per_pixel: u16, x: usize, y: usize) -> u8 {
    match bits_per_pixel {
        1 => ((x + y) % 2) as u8,
        4 if (x, y) == (3, 3) => 15,
        8 if (x, y) == (3, 3) => 255,
        4 | 8 => ((x + 2 * y) % 4) as u8,
        _ => panic!("unsupported indexed pattern depth"),
    }
}

pub(super) fn indexed_pattern_dib(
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

pub(super) fn indexed_pattern_fixture(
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

pub(super) fn assert_indexed_pattern_rectangle(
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

pub(super) fn emf_pattern_brush_record(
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

pub(super) fn pattern_brush_rectangle_emf(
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

pub(super) fn wmf_pattern_brush_record(style: u32, dib: &[u8]) -> Vec<u8> {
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

pub(super) fn wmf_mono_pattern_dib(image_size: u32, palette: [u32; 2]) -> Vec<u8> {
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

pub(super) fn wmf_pattern_patblt(brush: Vec<u8>, rectangle: [i16; 4]) -> Vec<u8> {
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

pub(super) fn wmf_create_pattern_brush_record(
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

pub(super) fn wmf_create_pattern_brush(
    width: i16,
    height: i16,
    width_bytes: i16,
    pattern: &[u8],
) -> Vec<u8> {
    wmf_create_pattern_brush_record(0, width, height, width_bytes, 1, 1, pattern)
}

pub(super) fn wmf_create_pattern_patblt(
    brush: Vec<u8>,
    rectangle: [i16; 4],
    with_palette: bool,
) -> Vec<u8> {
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

pub(super) fn wmf_font_record(face: &[u8]) -> Vec<u8> {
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

pub(super) fn wmf_text_out_record(x: i16, y: i16, text: &[u8]) -> Vec<u8> {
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

pub(super) fn wmf_ext_text_out_record(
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

pub(super) fn wmf_ext_text_out_dx_record(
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

pub(super) fn wmf_with_text_font(
    font: Vec<u8>,
    background_mode: u16,
    background: u32,
    text: Vec<u8>,
) -> Vec<u8> {
    wmf_with_text_font_and_spacing(font, background_mode, background, &[], text)
}

pub(super) fn wmf_with_text_font_and_spacing(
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

#[derive(Clone, Copy, Debug)]
pub(super) enum EmfFontLayout {
    Short,
    Panose,
    ExDv(usize),
}

pub(super) fn emf_font_variant_record(face: &str, layout: EmfFontLayout) -> Vec<u8> {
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

pub(super) fn emf_font_record(face: &str) -> Vec<u8> {
    emf_font_variant_record(face, EmfFontLayout::ExDv(0))
}

pub(super) fn emf_color_space_record(
    handle: u32,
    wide: bool,
    color_space: u32,
    intent: u32,
) -> Vec<u8> {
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

pub(super) fn emf_ext_text_out_record_bytes(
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

pub(super) fn emf_ext_text_out_record(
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

pub(super) fn emf_ext_text_out_ansi_record(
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

pub(super) type EmfPolyTextOwnedEntry = (i32, i32, u32, Option<[i32; 4]>, Vec<u8>);

pub(super) type EmfPolyTextAdvanceEntry = (i32, i32, u32, Option<[i32; 4]>, Vec<u8>, Vec<i32>);

pub(super) type EmfPolyTextUnicodeEntry<'a> = (i32, i32, u32, Option<[i32; 4]>, &'a str);

pub(super) type EmfPolyTextAnsiEntry<'a> = (i32, i32, u32, Option<[i32; 4]>, &'a [u8]);

pub(super) fn emf_poly_text_out_record_with_advances(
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

pub(super) fn emf_poly_text_out_record_bytes(
    kind: u32,
    entries: &[EmfPolyTextOwnedEntry],
) -> Vec<u8> {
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

pub(super) fn emf_poly_text_out_record(entries: &[EmfPolyTextUnicodeEntry<'_>]) -> Vec<u8> {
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

pub(super) fn emf_poly_text_out_ansi_record(entries: &[EmfPolyTextAnsiEntry<'_>]) -> Vec<u8> {
    let encoded: Vec<EmfPolyTextOwnedEntry> = entries
        .iter()
        .map(|(x, y, options, rectangle, text)| (*x, *y, *options, *rectangle, text.to_vec()))
        .collect();
    emf_poly_text_out_record_bytes(96, &encoded)
}

pub(super) fn emf_small_text_out_record_bytes(options: u32, text: &[u8], count: usize) -> Vec<u8> {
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

pub(super) fn emf_small_text_out_record(options: u32, text: &str) -> Vec<u8> {
    let bytes = text
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    emf_small_text_out_record_bytes(options, &bytes, text.encode_utf16().count())
}

pub(super) fn emf_small_text_out_small_record(options: u32, text: &[u8]) -> Vec<u8> {
    emf_small_text_out_record_bytes(options, text, text.len())
}

pub(super) fn emf_with_text_font_records(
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

pub(super) fn emf_with_text_font(
    font: Vec<u8>,
    background_mode: i32,
    background: u32,
    text: Vec<u8>,
) -> Vec<u8> {
    emf_with_text_font_records(font, background_mode, background, &[text], 96, 48)
}

pub(super) fn alpha_blend_color(x: usize, y: usize) -> [u8; 4] {
    match (x % 3, y % 2) {
        (0, 0) => [255, 0, 0, 255],
        (1, 0) => [0, 255, 0, 255],
        (2, 0) => [0, 0, 255, 255],
        (0, 1) => [255, 255, 0, 255],
        (1, 1) => [0, 0, 0, 0],
        _ => [255, 0, 255, 255],
    }
}

pub(super) fn alpha_blend_dib(width: i32, height: i32, image_size: u32) -> Vec<u8> {
    alpha_blend_dib_options(width, height, image_size, false, true, false)
}

pub(super) fn alpha_blend_dib_options(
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

pub(super) fn emf_alpha_blend_record_config(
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

pub(super) fn emf_alpha_blend_record_at(dib: &[u8], x_dest: i32, y_dest: i32) -> Vec<u8> {
    let width = i32::from_le_bytes(dib[4..8].try_into().unwrap());
    let height = i32::from_le_bytes(dib[8..12].try_into().unwrap()).unsigned_abs() as i32;
    emf_alpha_blend_record_config(dib, x_dest, y_dest, (width, height), 1, (width, height))
}

pub(super) fn emf_alpha_blend_record(dib: &[u8]) -> Vec<u8> {
    emf_alpha_blend_record_at(dib, 8, 10)
}

pub(super) fn mono_mask_dib(width: i32, height: i32, bits: &[u8], image_size: u32) -> Vec<u8> {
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

pub(super) fn mono_mask_4x4(row: u8, image_size: u32) -> Vec<u8> {
    let mut bits = vec![0; 16];
    for index in 0..4 {
        bits[index * 4] = row;
    }
    mono_mask_dib(4, 4, &bits, image_size)
}

pub(super) fn emf_plgblt_record(source: &[u8], mask: &[u8]) -> Vec<u8> {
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

pub(super) fn emf_pixel_format_record() -> Vec<u8> {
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

pub(super) fn wmf_dib_stretch_blt_record(dib: &[u8]) -> Vec<u8> {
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

pub(super) fn transparent_blt_dib(
    width: i32,
    height: i32,
    top_down: bool,
    image_size: u32,
) -> Vec<u8> {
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

pub(super) fn transparent_blt_test_rgb(index: usize) -> [u8; 3] {
    match index {
        0 => [255, 0, 0],
        1 => [30, 40, 200],
        2 => [0, 255, 0],
        3 => [0, 0, 255],
        4 => [255, 255, 255],
        _ => [0, 0, 0],
    }
}

pub(super) fn transparent_blt_test_image_size(bits_per_pixel: u16) -> u32 {
    let stride = (3 * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    (stride * 2) as u32
}

pub(super) fn transparent_blt_test_dib(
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

pub(super) const TRANSPARENT_BLT_TALL_RGB: [u8; 3] = [200, 100, 50];

pub(super) const TRANSPARENT_BLT_TALL_COLOR: u32 = 0x0032_64c8;

pub(super) fn transparent_blt_tall_palette_rgb(index: usize) -> [u8; 3] {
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

pub(super) fn transparent_blt_tall_palette_index(x: usize, y: usize, entries: usize) -> usize {
    if (x, y) == (1, 0) || (x, y) == (2, 1) {
        1
    } else {
        (x + y * 3) % entries
    }
}

pub(super) fn transparent_blt_tall_direct_rgb(x: usize, y: usize) -> [u8; 3] {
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

pub(super) fn transparent_blt_tall_pixel_rgb(bits_per_pixel: u16, x: usize, y: usize) -> [u8; 3] {
    match bits_per_pixel {
        4 => transparent_blt_tall_palette_rgb(transparent_blt_tall_palette_index(x, y, 16)),
        8 => transparent_blt_tall_palette_rgb(transparent_blt_tall_palette_index(x, y, 256)),
        24 | 32 => transparent_blt_tall_direct_rgb(x, y),
        _ => unreachable!(),
    }
}

pub(super) fn transparent_blt_tall_image_size(
    bits_per_pixel: u16,
    width: usize,
    height: usize,
) -> u32 {
    let stride = (width * usize::from(bits_per_pixel)).div_ceil(32) * 4;
    (stride * height) as u32
}

pub(super) fn transparent_blt_tall_dib(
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
pub(super) fn emf_transparent_blt_region_record_at(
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

pub(super) fn emf_transparent_blt_record_at(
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

pub(super) fn emf_transparent_blt_record(dib: &[u8]) -> Vec<u8> {
    emf_transparent_blt_record_at(dib, 8, 10, 0x00c8_281e, 0x00ff_ffff)
}

#[cfg(windows)]
pub(super) fn emf_transparent_blt_tall_pixels(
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
    decode_emf_rgba(&records, 97, 49)
}

#[cfg(windows)]
pub(super) fn assert_emf_transparent_blt_tall_pixels(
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

pub(super) fn emf_palette_create_bytes(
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

pub(super) fn emf_palette_create(index: u32, entries: u16, fill: u8) -> Vec<u8> {
    let payload = vec![fill; usize::from(entries) * 4];
    emf_palette_create_bytes(index, 0x0300, entries, &payload)
}

pub(super) fn emf_palette_entries_bytes(
    index: u32,
    start: u32,
    count: u32,
    payload: &[u8],
) -> Vec<u8> {
    let mut record = vec![0; 20];
    put32(&mut record, 0, 50);
    put32(&mut record, 4, (20 + payload.len()) as u32);
    put32(&mut record, 8, index);
    put32(&mut record, 12, start);
    put32(&mut record, 16, count);
    record.extend_from_slice(payload);
    record
}

pub(super) fn emf_palette_entries(index: u32, start: u32, count: u32, fill: u8) -> Vec<u8> {
    let payload = vec![fill; count as usize * 4];
    emf_palette_entries_bytes(index, start, count, &payload)
}

pub(super) fn emf_palette_select(index: u32) -> Vec<u8> {
    emf_record(48, &[index as i32])
}

pub(super) fn emf_palette_resize(index: u32, entries: u32) -> Vec<u8> {
    emf_record(51, &[index as i32, entries as i32])
}

pub(super) fn emf_palette_realize() -> Vec<u8> {
    emf_record(52, &[])
}

pub(super) fn wmf_palette_create_bytes(
    version: u16,
    declared_entries: u16,
    payload: &[u8],
) -> Vec<u8> {
    let mut record = vec![0; 10];
    put16(&mut record, 4, 0x00f7);
    put16(&mut record, 6, version);
    put16(&mut record, 8, declared_entries);
    record.extend_from_slice(payload);
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

pub(super) fn wmf_palette_create(entries: u16, fill: u8) -> Vec<u8> {
    let payload = vec![fill; usize::from(entries) * 4];
    wmf_palette_create_bytes(0x0300, entries, &payload)
}

pub(super) fn wmf_palette_entries_bytes(start: u16, count: u16, payload: &[u8]) -> Vec<u8> {
    let mut record = vec![0; 10];
    put16(&mut record, 4, 0x0037);
    put16(&mut record, 6, start);
    put16(&mut record, 8, count);
    record.extend_from_slice(payload);
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

pub(super) fn wmf_palette_entries(start: u16, count: u16, fill: u8) -> Vec<u8> {
    let payload = vec![fill; usize::from(count) * 4];
    wmf_palette_entries_bytes(start, count, &payload)
}

pub(super) fn wmf_palette_animate_bytes(start: u16, count: u16, payload: &[u8]) -> Vec<u8> {
    let mut record = vec![0; 10];
    put16(&mut record, 4, 0x0436);
    put16(&mut record, 6, start);
    put16(&mut record, 8, count);
    record.extend_from_slice(payload);
    let words = (record.len() / 2) as u32;
    put32(&mut record, 0, words);
    record
}

pub(super) fn wmf_palette_animate(start: u16, count: u16, fill: u8) -> Vec<u8> {
    let payload = vec![fill; usize::from(count) * 4];
    wmf_palette_animate_bytes(start, count, &payload)
}

pub(super) fn wmf_palette_select(index: u16) -> Vec<u8> {
    wmf_record(0x0234, &[index])
}

pub(super) fn wmf_palette_resize(entries: u16) -> Vec<u8> {
    wmf_record(0x0139, &[entries])
}

pub(super) fn wmf_palette_realize() -> Vec<u8> {
    wmf_record(0x0035, &[])
}

pub(super) fn wmf_set_dib_to_dev_bytes(dib: &[u8], header: [u16; 9]) -> Vec<u8> {
    let mut payload = Vec::with_capacity(18 + dib.len());
    for value in header {
        payload.extend_from_slice(&value.to_le_bytes());
    }
    payload.extend_from_slice(dib);
    wmf_byte_record(0x0d33, &payload)
}

pub(super) fn wmf_set_dib_to_dev(dib: &[u8], x_dest: i16, y_dest: i16) -> Vec<u8> {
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

#[cfg(windows)]
pub(super) fn wmf_dib_direct_pattern(
    bits_per_pixel: u16,
    top_down: bool,
    image_size: u32,
) -> Vec<u8> {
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
pub(super) fn wmf_dib_direct_crop_pattern(
    bits_per_pixel: u16,
    top_down: bool,
    image_size: u32,
) -> Vec<u8> {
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
pub(super) fn direct_color_16(color: [u8; 4]) -> [u8; 4] {
    let expand = |channel: u8| {
        let value = channel >> 3;
        (value << 3) | (value >> 2)
    };
    [expand(color[0]), expand(color[1]), expand(color[2]), 255]
}

pub(super) fn wmf_escape_declared(function: u16, declared: u16, payload: &[u8]) -> Vec<u8> {
    assert_eq!(payload.len() % 2, 0);
    let mut body = Vec::with_capacity(4 + payload.len());
    body.extend_from_slice(&function.to_le_bytes());
    body.extend_from_slice(&declared.to_le_bytes());
    body.extend_from_slice(payload);
    wmf_byte_record(0x0626, &body)
}

pub(super) fn wmf_escape_record(function: u16, payload: &[u8]) -> Vec<u8> {
    wmf_escape_declared(function, payload.len() as u16, payload)
}

pub(super) fn wmf_neutral_escape_records() -> Vec<Vec<u8>> {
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

#[cfg(windows)]
#[allow(clippy::too_many_arguments)]
pub(super) fn assert_wmf_indexed_dib_pixels(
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

pub(super) fn emf_escape_declared(kind: u32, function: u32, declared: u32, data: &[u8]) -> Vec<u8> {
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

pub(super) fn emf_escape_record(kind: u32, function: u32, data: &[u8]) -> Vec<u8> {
    emf_escape_declared(kind, function, data.len() as u32, data)
}

pub(super) fn emf_driver_name(name: &str) -> Vec<u8> {
    let mut driver: Vec<u8> = name
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    driver.extend_from_slice(&[0, 0]);
    driver
}

pub(super) fn emf_named_escape_declared(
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

pub(super) fn emf_named_escape_record(function: u32, driver: &[u8], data: &[u8]) -> Vec<u8> {
    emf_named_escape_declared(
        function,
        driver,
        driver.len() as u32,
        data,
        data.len() as u32,
    )
}

pub(super) fn emf_color_correct_palette(
    index: u32,
    first: u32,
    count: u32,
    reserved: u32,
) -> Vec<u8> {
    emf_record(
        111,
        &[index as i32, first as i32, count as i32, reserved as i32],
    )
}

pub(super) fn emf_neutral_escape_records() -> Vec<Vec<u8>> {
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
