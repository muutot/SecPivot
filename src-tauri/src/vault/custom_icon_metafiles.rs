//! Admit a bounded classic vector subset before calling any Windows drawing API.
//! Text, escapes, comments/EMF+, profiles and embedded images are not admitted.

pub(super) fn recognizes(bytes: &[u8]) -> bool {
    bytes.starts_with(&1u32.to_le_bytes())
        || bytes.starts_with(&0x9ac6_cdd7u32.to_le_bytes())
        || matches!(bytes.get(..6), Some([1 | 2, 0, 9, 0, 0, 1 | 3]))
}

pub(super) fn decode(bytes: &[u8]) -> Result<image::DynamicImage, String> {
    #[cfg(windows)]
    {
        let admitted = admission::inspect(bytes).map_err(str::to_owned)?;
        native::render(bytes, admitted)
    }
    #[cfg(not(windows))]
    {
        let _ = bytes;
        Err("EMF/WMF 图标仅支持 Windows 原生解码".into())
    }
}

#[cfg(windows)]
#[path = "custom_icon_metafile_native.rs"]
mod native;

#[cfg(any(windows, test))]
mod admission {
    const INVALID: &str = "矢量图标结构无效、记录不受支持或处理量超限";
    const MAX_RECORDS: usize = 4096;
    const MAX_OBJECTS: usize = 256;
    const MAX_POINTS: usize = 32768;
    const MAX_COORDINATE: i32 = 1_000_000;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum Kind {
        Emf,
        Wmf { bounds: [i16; 4], inch: u16 },
        WmfRecordFrame { bounds: [i16; 4] },
    }

    #[derive(Debug)]
    pub(super) struct Admitted {
        pub(super) kind: Kind,
        pub(super) primitive_work: usize,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Object {
        Pen,
        Brush,
    }

    #[derive(Clone, Copy, Default)]
    struct Selected {
        pen: Option<usize>,
        brush: Option<usize>,
    }

    struct Objects {
        slots: Vec<Option<Object>>,
        selected: Selected,
        saved: Vec<Selected>,
        points: usize,
    }

    impl Objects {
        fn new(count: usize) -> Result<Self, &'static str> {
            if count > MAX_OBJECTS {
                return Err(INVALID);
            }
            Ok(Self {
                slots: vec![None; count],
                selected: Selected::default(),
                saved: Vec::new(),
                points: 0,
            })
        }

        fn create(&mut self, index: usize, object: Object) -> Result<(), &'static str> {
            let slot = self.slots.get_mut(index).ok_or(INVALID)?;
            if slot.is_some() {
                return Err(INVALID);
            }
            *slot = Some(object);
            Ok(())
        }

        fn create_next(&mut self, object: Object) -> Result<(), &'static str> {
            let index = self.slots.iter().position(Option::is_none).ok_or(INVALID)?;
            self.create(index, object)
        }

        fn select(&mut self, index: u32, stock_mask: u32) -> Result<(), &'static str> {
            let (object, owner) = if index & stock_mask != 0 {
                let object = match index & !stock_mask {
                    0..=5 => Object::Brush,
                    6..=8 => Object::Pen,
                    _ => return Err(INVALID),
                };
                (object, None)
            } else {
                let owner = index as usize;
                (
                    self.slots.get(owner).copied().flatten().ok_or(INVALID)?,
                    Some(owner),
                )
            };
            match object {
                Object::Pen => self.selected.pen = owner,
                Object::Brush => self.selected.brush = owner,
            }
            Ok(())
        }

        fn delete(&mut self, index: usize) -> Result<(), &'static str> {
            if self.selected.pen == Some(index)
                || self.selected.brush == Some(index)
                || self
                    .saved
                    .iter()
                    .any(|state| state.pen == Some(index) || state.brush == Some(index))
            {
                return Err(INVALID);
            }
            let slot = self.slots.get_mut(index).ok_or(INVALID)?;
            if slot.take().is_none() {
                return Err(INVALID);
            }
            Ok(())
        }

        fn save(&mut self) -> Result<(), &'static str> {
            if self.saved.len() >= 64 {
                return Err(INVALID);
            }
            self.saved.push(self.selected);
            Ok(())
        }

        fn restore(&mut self) -> Result<(), &'static str> {
            self.selected = self.saved.pop().ok_or(INVALID)?;
            Ok(())
        }

        fn points(&mut self, count: usize) -> Result<(), &'static str> {
            self.points = self.points.checked_add(count).ok_or(INVALID)?;
            if count < 2 || self.points > MAX_POINTS {
                return Err(INVALID);
            }
            Ok(())
        }

        fn curves(&mut self, count: usize) -> Result<(), &'static str> {
            // Charge curved segments more than straight primitive points.
            // This joint work bound is conservative accounting, not a CPU deadline.
            self.points(count.checked_mul(32).ok_or(INVALID)?)
        }
    }

    fn u16_at(bytes: &[u8], offset: usize) -> Result<u16, &'static str> {
        let value = bytes.get(offset..offset + 2).ok_or(INVALID)?;
        Ok(u16::from_le_bytes([value[0], value[1]]))
    }

    fn u32_at(bytes: &[u8], offset: usize) -> Result<u32, &'static str> {
        let value = bytes.get(offset..offset + 4).ok_or(INVALID)?;
        Ok(u32::from_le_bytes([value[0], value[1], value[2], value[3]]))
    }

    fn i16_at(bytes: &[u8], offset: usize) -> Result<i16, &'static str> {
        Ok(u16_at(bytes, offset)? as i16)
    }

    fn i32_at(bytes: &[u8], offset: usize) -> Result<i32, &'static str> {
        Ok(u32_at(bytes, offset)? as i32)
    }

    fn exact(bytes: &[u8], size: usize) -> Result<(), &'static str> {
        if bytes.len() != size {
            return Err(INVALID);
        }
        Ok(())
    }

    fn coordinate(value: i32) -> Result<(), &'static str> {
        if !(-MAX_COORDINATE..=MAX_COORDINATE).contains(&value) {
            return Err(INVALID);
        }
        Ok(())
    }

    fn dimensions(width: i64, height: i64) -> Result<(), &'static str> {
        if !(1..=4096).contains(&width)
            || !(1..=4096).contains(&height)
            || width * height > 4 * 1024 * 1024
        {
            return Err(INVALID);
        }
        Ok(())
    }

    fn finish(kind: Kind, objects: &Objects, pixels: i64) -> Result<Admitted, &'static str> {
        let primitive_work = objects.points.max(1);
        if pixels <= 0 || pixels as u64 * primitive_work as u64 > 64 * 1024 * 1024 {
            return Err(INVALID);
        }
        Ok(Admitted {
            kind,
            primitive_work,
        })
    }

    fn pair(bytes: &[u8], offset: usize, extent: bool, viewport: bool) -> Result<(), &'static str> {
        for offset in [offset, offset + 4] {
            let value = i32_at(bytes, offset)?;
            coordinate(value)?;
            if extent && (value == 0 || (viewport && value.unsigned_abs() > 4096)) {
                return Err(INVALID);
            }
        }
        Ok(())
    }

    fn rectangle(bytes: &[u8], offset: usize) -> Result<(), &'static str> {
        for offset in (offset..offset + 16).step_by(4) {
            coordinate(i32_at(bytes, offset)?)?;
        }
        Ok(())
    }

    fn color(value: u32) -> Result<(), &'static str> {
        if value > 0x00ff_ffff {
            return Err(INVALID);
        }
        Ok(())
    }

    fn brush(style: u32, hatch: u32) -> Result<(), &'static str> {
        if !matches!(style, 0..=2) || (style == 2 && hatch > 5) || (style != 2 && hatch != 0) {
            return Err(INVALID);
        }
        Ok(())
    }

    fn emf(bytes: &[u8]) -> Result<Admitted, &'static str> {
        let header_size = u32_at(bytes, 4)? as usize;
        if !matches!(header_size, 88 | 108)
            || bytes.len() < header_size
            || u32_at(bytes, 0)? != 1
            || u32_at(bytes, 40)? != 0x464d_4520
            || u32_at(bytes, 44)? != 0x0001_0000
            || u32_at(bytes, 48)? as usize != bytes.len()
            || u16_at(bytes, 58)? != 0
            || u32_at(bytes, 60)? != 0
            || u32_at(bytes, 64)? != 0
            || u32_at(bytes, 68)? != 0
        {
            return Err(INVALID);
        }
        if header_size == 108
            && (u32_at(bytes, 88)? != 0 || u32_at(bytes, 92)? != 0 || u32_at(bytes, 96)? != 0)
        {
            return Err(INVALID);
        }
        if header_size == 108 {
            for offset in [100, 104] {
                if !(0..=MAX_COORDINATE).contains(&i32_at(bytes, offset)?) {
                    return Err(INVALID);
                }
            }
        }
        rectangle(bytes, 8)?;
        rectangle(bytes, 24)?;
        let width = i64::from(i32_at(bytes, 16)?) - i64::from(i32_at(bytes, 8)?);
        let height = i64::from(i32_at(bytes, 20)?) - i64::from(i32_at(bytes, 12)?);
        dimensions(width, height)?;
        let frame_width = i64::from(i32_at(bytes, 32)?) - i64::from(i32_at(bytes, 24)?);
        let frame_height = i64::from(i32_at(bytes, 36)?) - i64::from(i32_at(bytes, 28)?);
        // EMF frame units are .01 mm; bound its nominal 96-DPI raster too.
        let nominal_width = (frame_width * 96 + 2539) / 2540;
        let nominal_height = (frame_height * 96 + 2539) / 2540;
        dimensions(nominal_width, nominal_height)?;
        let pixels = (width * height).max(nominal_width * nominal_height);
        for offset in [72, 76, 80, 84] {
            if !(1..=MAX_COORDINATE).contains(&i32_at(bytes, offset)?) {
                return Err(INVALID);
            }
        }
        let handles = u16_at(bytes, 56)? as usize;
        if handles == 0 {
            return Err(INVALID);
        }
        let mut objects = Objects::new(handles)?;
        let declared_records = u32_at(bytes, 52)? as usize;
        if !(2..=MAX_RECORDS).contains(&declared_records) {
            return Err(INVALID);
        }
        let mut offset = header_size;
        let mut records = 1;
        while offset < bytes.len() {
            records += 1;
            if records > declared_records {
                return Err(INVALID);
            }
            let tail = &bytes[offset..];
            let size = u32_at(tail, 4)? as usize;
            if size < 8 || !size.is_multiple_of(4) {
                return Err(INVALID);
            }
            let record = tail.get(..size).ok_or(INVALID)?;
            let kind = u32_at(record, 0)?;
            if kind == 14 {
                exact(record, 20)?;
                if u32_at(record, 8)? != 0
                    || u32_at(record, 12)? != 0
                    || u32_at(record, 16)? != 20
                    || offset + size != bytes.len()
                    || records != declared_records
                    || !objects.saved.is_empty()
                {
                    return Err(INVALID);
                }
                return finish(Kind::Emf, &objects, pixels);
            }
            match kind {
                9..=12 => {
                    exact(record, 16)?;
                    pair(record, 8, kind == 9 || kind == 11, kind == 11)?;
                }
                17..=20 | 25 => {
                    exact(record, 12)?;
                    let value = u32_at(record, 8)?;
                    if (kind == 17 && !(1..=8).contains(&value))
                        || (matches!(kind, 18 | 19) && !matches!(value, 1 | 2))
                        || (kind == 20 && value != 13)
                    {
                        return Err(INVALID);
                    }
                    if kind == 25 {
                        color(value)?;
                    }
                }
                27 | 54 => {
                    exact(record, 16)?;
                    pair(record, 8, false, false)?;
                    objects.points(2)?;
                }
                33 => {
                    exact(record, 8)?;
                    objects.save()?;
                }
                34 => {
                    exact(record, 12)?;
                    if i32_at(record, 8)? != -1 {
                        return Err(INVALID);
                    }
                    objects.restore()?;
                }
                37 => {
                    exact(record, 12)?;
                    objects.select(u32_at(record, 8)?, 0x8000_0000)?;
                }
                38 => {
                    exact(record, 28)?;
                    if u32_at(record, 12)? > 6
                        || !(0..=4096).contains(&i32_at(record, 16)?)
                        || i32_at(record, 20)? != 0
                    {
                        return Err(INVALID);
                    }
                    color(u32_at(record, 24)?)?;
                    let index = u32_at(record, 8)? as usize;
                    if index == 0 {
                        return Err(INVALID);
                    }
                    objects.create(index, Object::Pen)?;
                }
                39 => {
                    exact(record, 24)?;
                    brush(u32_at(record, 12)?, u32_at(record, 20)?)?;
                    color(u32_at(record, 16)?)?;
                    let index = u32_at(record, 8)? as usize;
                    if index == 0 {
                        return Err(INVALID);
                    }
                    objects.create(index, Object::Brush)?;
                }
                40 => {
                    exact(record, 12)?;
                    objects.delete(u32_at(record, 8)? as usize)?;
                }
                42 | 43 => {
                    exact(record, 24)?;
                    rectangle(record, 8)?;
                    objects.points(4)?;
                }
                44 => {
                    exact(record, 32)?;
                    rectangle(record, 8)?;
                    for at in [24, 28] {
                        let value = i32_at(record, at)?;
                        coordinate(value)?;
                        if value <= 0 {
                            return Err(INVALID);
                        }
                    }
                    objects.points(32)?;
                }
                2 | 3 | 4 | 5 | 85 | 86 | 87 | 88 => {
                    rectangle(record, 8)?;
                    let count = u32_at(record, 24)? as usize;
                    if matches!(kind, 3 | 86) && count < 3 {
                        return Err(INVALID);
                    }
                    if matches!(kind, 2 | 85) && (count < 4 || !(count - 1).is_multiple_of(3))
                        || matches!(kind, 5 | 88) && (count < 3 || !count.is_multiple_of(3))
                    {
                        return Err(INVALID);
                    }
                    if matches!(kind, 2 | 5 | 85 | 88) {
                        objects.curves(count)?;
                    } else {
                        objects.points(count)?;
                    }
                    let point_size = if kind >= 85 { 4 } else { 8 };
                    exact(record, 28 + count * point_size)?;
                    if point_size == 8 {
                        for point in (28..record.len()).step_by(8) {
                            pair(record, point, false, false)?;
                        }
                    }
                }
                _ => return Err(INVALID),
            }
            offset += size;
        }
        Err(INVALID)
    }

    fn wmf(bytes: &[u8]) -> Result<Admitted, &'static str> {
        if bytes.len() < 46
            || u32_at(bytes, 0)? != 0x9ac6_cdd7
            || u16_at(bytes, 4)? != 0
            || u32_at(bytes, 16)? != 0
        {
            return Err(INVALID);
        }
        let mut checksum = 0;
        for offset in (0..20).step_by(2) {
            checksum ^= u16_at(bytes, offset)?;
        }
        if checksum != u16_at(bytes, 20)? {
            return Err(INVALID);
        }
        let bounds = [
            i16_at(bytes, 6)?,
            i16_at(bytes, 8)?,
            i16_at(bytes, 10)?,
            i16_at(bytes, 12)?,
        ];
        let inch = u16_at(bytes, 14)?;
        if !(1..=32767).contains(&inch) {
            return Err(INVALID);
        }
        let width = i64::from(bounds[2]) - i64::from(bounds[0]);
        let height = i64::from(bounds[3]) - i64::from(bounds[1]);
        let nominal_width = (width * 96 + i64::from(inch) - 1) / i64::from(inch);
        let nominal_height = (height * 96 + i64::from(inch) - 1) / i64::from(inch);
        dimensions(nominal_width, nominal_height)?;
        wmf_records(
            &bytes[22..],
            Kind::Wmf { bounds, inch },
            nominal_width * nominal_height,
        )
    }

    fn wmf_records(standard: &[u8], format: Kind, pixels: i64) -> Result<Admitted, &'static str> {
        if !matches!(u16_at(standard, 0)?, 1 | 2)
            || u16_at(standard, 2)? != 9
            || !matches!(u16_at(standard, 4)?, 0x100 | 0x300)
            || u32_at(standard, 6)? as u64 * 2 != standard.len() as u64
            || u16_at(standard, 16)? != 0
        {
            return Err(INVALID);
        }
        let mut objects = Objects::new(u16_at(standard, 10)? as usize)?;
        let declared_max = u32_at(standard, 12)? as usize;
        let mut max_record = 0;
        let mut offset = 18;
        let mut records = 0;
        while offset < standard.len() {
            records += 1;
            if records > MAX_RECORDS {
                return Err(INVALID);
            }
            let tail = &standard[offset..];
            let words = u32_at(tail, 0)? as usize;
            if words < 3 {
                return Err(INVALID);
            }
            let size = words.checked_mul(2).ok_or(INVALID)?;
            let record = tail.get(..size).ok_or(INVALID)?;
            max_record = max_record.max(words);
            let kind = u16_at(record, 4)?;
            if kind == 0 {
                exact(record, 6)?;
                if offset + size != standard.len()
                    || declared_max != max_record
                    || !objects.saved.is_empty()
                {
                    return Err(INVALID);
                }
                return finish(
                    format,
                    &objects,
                    pixels,
                );
            }
            match kind {
                0x0103 | 0x0102 | 0x0104 | 0x0106 => {
                    exact(record, 8)?;
                    let value = u16_at(record, 6)?;
                    if (kind == 0x0103 && !(1..=8).contains(&value))
                        || (matches!(kind, 0x0102 | 0x0106) && !matches!(value, 1 | 2))
                        || (kind == 0x0104 && value != 13)
                    {
                        return Err(INVALID);
                    }
                }
                0x0201 => {
                    exact(record, 10)?;
                    color(u32_at(record, 6)?)?;
                }
                0x020b | 0x020c | 0x020d | 0x020e | 0x0213 | 0x0214 => {
                    exact(record, 10)?;
                    if matches!(kind, 0x020c | 0x020e) {
                        for at in [6, 8] {
                            let value = i16_at(record, at)?;
                            if value == 0
                                || (kind == 0x020e && i32::from(value).unsigned_abs() > 4096)
                            {
                                return Err(INVALID);
                            }
                        }
                    }
                    if matches!(kind, 0x0213 | 0x0214) {
                        objects.points(2)?;
                    }
                }
                0x001e => {
                    exact(record, 6)?;
                    objects.save()?;
                }
                0x0127 => {
                    exact(record, 8)?;
                    if i16_at(record, 6)? != -1 {
                        return Err(INVALID);
                    }
                    objects.restore()?;
                }
                0x012d => {
                    exact(record, 8)?;
                    objects.select(u32::from(u16_at(record, 6)?), 0x8000)?;
                }
                0x01f0 => {
                    exact(record, 8)?;
                    objects.delete(u16_at(record, 6)? as usize)?;
                }
                0x02fa => {
                    exact(record, 16)?;
                    if u16_at(record, 6)? > 6
                        || !(0..=4096).contains(&i16_at(record, 8)?)
                        || i16_at(record, 10)? != 0
                    {
                        return Err(INVALID);
                    }
                    color(u32_at(record, 12)?)?;
                    objects.create_next(Object::Pen)?;
                }
                0x02fc => {
                    exact(record, 14)?;
                    brush(
                        u32::from(u16_at(record, 6)?),
                        u32::from(u16_at(record, 12)?),
                    )?;
                    color(u32_at(record, 8)?)?;
                    objects.create_next(Object::Brush)?;
                }
                0x0418 | 0x041b => {
                    exact(record, 14)?;
                    objects.points(4)?;
                }
                0x061c => {
                    exact(record, 18)?;
                    // WMF stores height, width, bottom, right, top, left.
                    for at in [6, 8] {
                        if !(1..=4096).contains(&i16_at(record, at)?) {
                            return Err(INVALID);
                        }
                    }
                    dimensions(
                        i64::from(i16_at(record, 12)?) - i64::from(i16_at(record, 16)?),
                        i64::from(i16_at(record, 10)?) - i64::from(i16_at(record, 14)?),
                    )?;
                    objects.points(32)?;
                }
                0x0324 | 0x0325 => {
                    let count = u16_at(record, 6)? as usize;
                    objects.points(count)?;
                    if kind == 0x0324 && count < 3 {
                        return Err(INVALID);
                    }
                    exact(record, 8 + count * 4)?;
                }
                _ => return Err(INVALID),
            }
            offset += size;
        }
        Err(INVALID)
    }

    #[derive(Clone, Copy, Default)]
    struct WmfMapping {
        mode: Option<u16>,
        origin: Option<[i16; 2]>,
        extent: Option<[i16; 2]>,
    }

    impl WmfMapping {
        fn bounds(self) -> Result<[i16; 4], &'static str> {
            // Ordinary WMF has no intrinsic physical frame. Admit only an
            // explicitly recorded, stable logical frame, without device/HDC
            // dependent viewport mapping. One logical unit becomes one pixel.
            if self.mode != Some(8) {
                return Err(INVALID);
            }
            let [x, y] = self.origin.ok_or(INVALID)?;
            let [width, height] = self.extent.ok_or(INVALID)?;
            dimensions(i64::from(width), i64::from(height))?;
            let right = x.checked_add(width).ok_or(INVALID)?;
            let bottom = y.checked_add(height).ok_or(INVALID)?;
            Ok([x, y, right, bottom])
        }
    }

    fn ordinary_wmf(bytes: &[u8]) -> Result<Admitted, &'static str> {
        let mut mapping = WmfMapping::default();
        let mut saved = Vec::new();
        let mut frame = None;
        let mut offset = 18;
        let mut records = 0;
        while offset < bytes.len() {
            records += 1;
            if records > MAX_RECORDS {
                return Err(INVALID);
            }
            let tail = &bytes[offset..];
            let words = u32_at(tail, 0)? as usize;
            if words < 3 {
                return Err(INVALID);
            }
            let size = words.checked_mul(2).ok_or(INVALID)?;
            let record = tail.get(..size).ok_or(INVALID)?;
            match u16_at(record, 4)? {
                0 => {
                    exact(record, 6)?;
                    if offset + size != bytes.len() || !saved.is_empty() {
                        return Err(INVALID);
                    }
                    let bounds = match frame {
                        Some(bounds) => bounds,
                        None => mapping.bounds()?,
                    };
                    let pixels = (i64::from(bounds[2]) - i64::from(bounds[0]))
                        * (i64::from(bounds[3]) - i64::from(bounds[1]));
                    // The entire original standard header, record allowlist,
                    // object lifetime and joint budget still gate publication.
                    return wmf_records(bytes, Kind::WmfRecordFrame { bounds }, pixels);
                }
                0x0103 => {
                    exact(record, 8)?;
                    mapping.mode = Some(u16_at(record, 6)?);
                }
                0x020b | 0x020c => {
                    exact(record, 10)?;
                    let pair = [i16_at(record, 8)?, i16_at(record, 6)?];
                    if u16_at(record, 4)? == 0x020b {
                        mapping.origin = Some(pair);
                    } else {
                        mapping.extent = Some(pair);
                    }
                }
                0x020d | 0x020e => return Err(INVALID),
                0x001e => {
                    exact(record, 6)?;
                    if saved.len() >= 64 {
                        return Err(INVALID);
                    }
                    saved.push(mapping);
                }
                0x0127 => {
                    exact(record, 8)?;
                    if i16_at(record, 6)? != -1 {
                        return Err(INVALID);
                    }
                    mapping = saved.pop().ok_or(INVALID)?;
                }
                0x0213 | 0x0214 | 0x0418 | 0x041b | 0x0324 | 0x0325 | 0x061c => {
                    let bounds = mapping.bounds()?;
                    if frame.is_some_and(|previous| previous != bounds) {
                        return Err(INVALID);
                    }
                    frame = Some(bounds);
                }
                _ => {}
            }
            offset += size;
        }
        Err(INVALID)
    }

    pub(super) fn inspect(bytes: &[u8]) -> Result<Admitted, &'static str> {
        if bytes.len() > super::super::images::MAX_INPUT_BYTES {
            return Err(INVALID);
        }
        if bytes.starts_with(&1u32.to_le_bytes()) {
            emf(bytes)
        } else if bytes.starts_with(&0x9ac6_cdd7u32.to_le_bytes()) {
            wmf(bytes)
        } else {
            ordinary_wmf(bytes)
        }
    }
}

#[cfg(test)]
#[path = "custom_icon_metafile_tests.rs"]
mod tests;
