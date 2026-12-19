//! Admit a bounded classic vector subset before calling any Windows drawing API.
//! Only a bounded horizontal text subset and closed allowlists of
//! playback-neutral WMF and EMF escapes plus EMF palette color correction are
//! admitted; device-bearing escapes, predefined comment records/EMF+, profiles
//! and complex embedded images are not admitted.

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
    const MAX_POLY_TEXT_STRINGS: usize = 64;
    const MAX_COMMENT_BYTES: usize = 65_535;
    const MAX_REGION_RECTS: usize = 1024;
    const MAX_PALETTE_ENTRIES: usize = 0x0400;
    const MAX_COORDINATE: i32 = 1_000_000;
    const MAX_ARC_DEGREES: f32 = 3600.0;
    const MAX_FONT_ROTATION_TENTHS: i32 = 3600;
    const MAX_WMF_FONT_ROTATION_TENTHS: i32 = 3600;
    const MAX_TRANSFORM_LINEAR: f32 = 64.0;
    const MAX_TRANSFORM_TRANSLATION: f32 = 1_000_000.0;
    const MIN_TRANSFORM_DETERMINANT: f64 = 0.000_001;
    const EMF_DEFAULT_STRETCH_MODE: u32 = 3;
    const EMF_HALFTONE_STRETCH_MODE: u32 = 4;
    const MAX_EMF_MITER_LIMIT: u32 = 65_535;
    const SRCCOPY: u32 = 0x00cc_0020;
    const WMF_DIBBITBLT: u16 = 0x0940;
    const WMF_DIBSTRETCHBLT: u16 = 0x0b41;
    const WMF_SETDIBTODEV: u16 = 0x0d33;
    const WMF_STRETCHDIB: u16 = 0x0f43;
    const WMF_BITBLT: u16 = 0x0922;
    const WMF_STRETCHBLT: u16 = 0x0b23;
    const WMF_SETRELABS: u16 = 0x0105;
    const WMF_DIBCREATEPATTERNBRUSH: u16 = 0x0142;
    const WMF_CREATEPATTERNBRUSH: u16 = 0x01f9;
    const WMF_CREATEFONTINDIRECT: u16 = 0x02fb;
    const WMF_CREATEPALETTE: u16 = 0x00f7;
    const WMF_SETPALENTRIES: u16 = 0x0037;
    const WMF_ANIMATEPALETTE: u16 = 0x0436;
    const WMF_SELECTPALETTE: u16 = 0x0234;
    const WMF_RESIZEPALETTE: u16 = 0x0139;
    const WMF_REALIZEPALETTE: u16 = 0x0035;
    const WMF_TEXTOUT: u16 = 0x0521;
    const WMF_EXTTEXTOUT: u16 = 0x0a32;
    const WMF_ESCAPE: u16 = 0x0626;
    const WMF_ESCAPE_QUERYESCSUPPORT: u16 = 8;
    const WMF_ESCAPE_GETSCALINGFACTOR: u16 = 14;
    const WMF_ESCAPE_MFCOMMENT: u16 = 15;
    const WMF_ESCAPE_SETCOPYCOUNT: u16 = 17;
    const WMF_ESCAPE_SETLINECAP: u16 = 21;
    const WMF_ESCAPE_SETLINEJOIN: u16 = 22;
    const WMF_ESCAPE_SETMITERLIMIT: u16 = 23;
    const WMF_ESCAPE_SETDIBSCALING: u16 = 32;
    const WMF_ESCAPE_EPSPRINTING: u16 = 33;
    const WMF_ESCAPE_POSTSCRIPT_IGNORE: u16 = 38;
    const WMF_ESCAPE_MOUSETRAILS: u16 = 39;
    const MAX_EMF_ESCAPE_BYTES: usize = 65_535;
    const EMR_ESCAPE_QUERYESCSUPPORT: u32 = 8;
    const EMR_ESCAPE_GETSCALINGFACTOR: u32 = 14;
    const EMR_ESCAPE_MFCOMMENT: u32 = 15;
    const EMR_ESCAPE_SETCOPYCOUNT: u32 = 17;
    const EMR_ESCAPE_SETLINECAP: u32 = 21;
    const EMR_ESCAPE_SETLINEJOIN: u32 = 22;
    const EMR_ESCAPE_SETMITERLIMIT: u32 = 23;
    const EMR_ESCAPE_SETDIBSCALING: u32 = 32;
    const EMR_ESCAPE_EPSPRINTING: u32 = 33;
    const EMR_ESCAPE_POSTSCRIPT_IGNORE: u32 = 38;
    const EMR_ESCAPE_MOUSETRAILS: u32 = 39;
    const EMR_COMMENT_EMFSPOOL: u32 = 0;
    const EMR_COMMENT_EMFPLUS: u32 = 0x2b46_4d45;
    const EMR_COMMENT_PUBLIC: u32 = 0x4349_4447;
    const EMR_TRANSPARENTBLT: u32 = 116;
    const EMR_COLORSPACE_SIGNATURE: u32 = 0x5053_4f43;
    const EMR_COLORSPACE_VERSION: u32 = 0x0000_0400;
    const EMR_COLORSPACE_SRGB: u32 = 0x7352_4742;
    const EMR_COLORSPACE_WINDOWS: u32 = 0x5769_6e20;
    const EMR_COLORSPACE_WORK: usize = 8;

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
        Pen { width: i32 },
        Brush,
        Region,
        Font,
        Palette { entries: usize },
        ColorSpace,
    }

    #[derive(Clone, Copy)]
    enum EmfTextEncoding {
        Ansi,
        Unicode,
    }

    #[derive(Clone, Copy)]
    struct EmfTextEntry {
        count: usize,
        string_offset: usize,
        dx_offset: usize,
        pdy: bool,
    }

    #[derive(Clone, Copy)]
    struct Transform([f32; 6]);

    impl Transform {
        const IDENTITY: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    }

    #[derive(Clone, Copy)]
    struct GraphicsState {
        pen: Option<usize>,
        brush: Option<usize>,
        font: Option<usize>,
        palette: Option<usize>,
        color_space: Option<usize>,
        transform: Transform,
        stretch_mode: u32,
        color_adjustment_non_neutral: bool,
    }

    impl Default for GraphicsState {
        fn default() -> Self {
            Self {
                pen: None,
                brush: None,
                font: None,
                palette: None,
                color_space: None,
                transform: Transform::IDENTITY,
                stretch_mode: EMF_DEFAULT_STRETCH_MODE,
                color_adjustment_non_neutral: false,
            }
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum PathState {
        None,
        Open,
        Closed,
    }

    #[derive(Clone, Copy)]
    struct Path {
        state: PathState,
        work: usize,
    }

    impl Default for Path {
        fn default() -> Self {
            Self {
                state: PathState::None,
                work: 0,
            }
        }
    }

    struct Objects {
        slots: Vec<Option<Object>>,
        state: GraphicsState,
        saved: Vec<GraphicsState>,
        work: usize,
        path: Path,
        palette_activity: bool,
        monochrome_pattern_brush: bool,
    }

    impl Objects {
        fn new(count: usize) -> Result<Self, &'static str> {
            if count > MAX_OBJECTS {
                return Err(INVALID);
            }
            Ok(Self {
                slots: vec![None; count],
                state: GraphicsState::default(),
                saved: Vec::new(),
                work: 0,
                path: Path::default(),
                palette_activity: false,
                monochrome_pattern_brush: false,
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

        fn select(
            &mut self,
            index: u32,
            stock_mask: u32,
            stock_fonts: bool,
            allow_custom_palette: bool,
        ) -> Result<(), &'static str> {
            let (object, owner) = if index & stock_mask != 0 {
                let object = match index & !stock_mask {
                    0..=5 => Object::Brush,
                    6..=8 => Object::Pen { width: 1 },
                    10..=14 | 16..=17 if stock_fonts => Object::Font,
                    15 => Object::Palette { entries: 0 },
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
            if matches!(object, Object::Palette { .. })
                && (self.monochrome_pattern_brush || (owner.is_some() && !allow_custom_palette))
            {
                return Err(INVALID);
            }
            match object {
                Object::Pen { .. } => self.state.pen = owner,
                Object::Brush => self.state.brush = owner,
                Object::Region => {}
                Object::Font => self.state.font = owner,
                Object::Palette { .. } => {
                    self.state.palette = owner;
                    self.palette_activity = true;
                }
                Object::ColorSpace => return Err(INVALID),
            }
            Ok(())
        }

        fn select_color_space(&mut self, index: usize) -> Result<(), &'static str> {
            if matches!(
                self.slots.get(index).copied().flatten(),
                Some(Object::ColorSpace)
            ) {
                self.state.color_space = Some(index);
                Ok(())
            } else {
                Err(INVALID)
            }
        }

        fn select_palette(&mut self, index: usize) -> Result<(), &'static str> {
            if self.monochrome_pattern_brush {
                return Err(INVALID);
            }
            if let Some(Object::Palette { .. }) = self.slots.get(index).copied().flatten() {
                self.state.palette = Some(index);
                self.palette_activity = true;
                Ok(())
            } else {
                Err(INVALID)
            }
        }

        fn select_default_palette(&mut self) -> Result<(), &'static str> {
            if self.monochrome_pattern_brush {
                return Err(INVALID);
            }
            self.state.palette = None;
            self.palette_activity = true;
            Ok(())
        }

        fn palette_entries(&self, index: usize) -> Result<usize, &'static str> {
            if let Some(Object::Palette { entries }) = self.slots.get(index).copied().flatten() {
                Ok(entries)
            } else {
                Err(INVALID)
            }
        }

        fn palette_in_use(&self, index: usize) -> bool {
            self.state.palette == Some(index)
                || self.saved.iter().any(|state| state.palette == Some(index))
        }

        fn set_palette_entries(
            &mut self,
            index: usize,
            start: usize,
            count: usize,
        ) -> Result<(), &'static str> {
            if self.monochrome_pattern_brush || count == 0 || count > MAX_PALETTE_ENTRIES {
                return Err(INVALID);
            }
            let entries = self.palette_entries(index)?;
            if start.checked_add(count).ok_or(INVALID)? > entries {
                return Err(INVALID);
            }
            self.palette_activity = true;
            self.charge(count)
        }

        fn correct_palette_entries(
            &mut self,
            index: usize,
            start: usize,
            count: usize,
        ) -> Result<(), &'static str> {
            if self.monochrome_pattern_brush || count > MAX_PALETTE_ENTRIES {
                return Err(INVALID);
            }
            let entries = self.palette_entries(index)?;
            if start.checked_add(count).ok_or(INVALID)? > entries {
                return Err(INVALID);
            }
            self.palette_activity = true;
            self.charge(count)
        }

        fn resize_palette(&mut self, index: usize, entries: usize) -> Result<(), &'static str> {
            if self.palette_in_use(index) {
                return Err(INVALID);
            }
            self.resize_palette_entries(index, entries)
        }

        fn resize_selected_palette(&mut self, entries: usize) -> Result<(), &'static str> {
            let index = self.state.palette.ok_or(INVALID)?;
            self.resize_palette_entries(index, entries)
        }

        fn resize_palette_entries(
            &mut self,
            index: usize,
            entries: usize,
        ) -> Result<(), &'static str> {
            if self.monochrome_pattern_brush || entries == 0 || entries > MAX_PALETTE_ENTRIES {
                return Err(INVALID);
            }
            let Some(Some(Object::Palette { entries: current })) = self.slots.get_mut(index) else {
                return Err(INVALID);
            };
            *current = entries;
            self.palette_activity = true;
            self.charge(entries)
        }

        fn realize_palette(&mut self) -> Result<(), &'static str> {
            if self.monochrome_pattern_brush {
                return Err(INVALID);
            }
            let entries = match self.state.palette {
                Some(index) => self.palette_entries(index)?,
                None => 0,
            };
            self.palette_activity = true;
            self.charge(entries.max(1))
        }

        fn check_brush(&self, index: u32, stock_mask: u32) -> Result<(), &'static str> {
            if index & stock_mask != 0 {
                if (index & !stock_mask) <= 5 {
                    return Ok(());
                }
                return Err(INVALID);
            }
            if matches!(self.slots.get(index as usize), Some(Some(Object::Brush))) {
                Ok(())
            } else {
                Err(INVALID)
            }
        }

        fn check_region(&self, index: usize) -> Result<(), &'static str> {
            if matches!(self.slots.get(index), Some(Some(Object::Region))) {
                Ok(())
            } else {
                Err(INVALID)
            }
        }

        fn check_clip_region(&self, index: usize) -> Result<(), &'static str> {
            if index == 0 {
                return Ok(());
            }
            self.check_region(index)
        }

        fn delete(&mut self, index: usize) -> Result<(), &'static str> {
            self.delete_object(index, false)
        }

        fn delete_color_space(&mut self, index: usize) -> Result<(), &'static str> {
            self.delete_object(index, true)
        }

        fn delete_object(&mut self, index: usize, color_space: bool) -> Result<(), &'static str> {
            if self.state.pen == Some(index)
                || self.state.brush == Some(index)
                || self.state.font == Some(index)
                || self.state.palette == Some(index)
                || self.state.color_space == Some(index)
                || self.saved.iter().any(|state| {
                    state.pen == Some(index)
                        || state.brush == Some(index)
                        || state.font == Some(index)
                        || state.palette == Some(index)
                        || state.color_space == Some(index)
                })
            {
                return Err(INVALID);
            }
            let slot = self.slots.get_mut(index).ok_or(INVALID)?;
            let Some(object) = *slot else {
                return Err(INVALID);
            };
            if matches!(object, Object::ColorSpace) != color_space {
                return Err(INVALID);
            }
            *slot = None;
            Ok(())
        }

        fn save(&mut self) -> Result<(), &'static str> {
            if self.saved.len() >= 64 {
                return Err(INVALID);
            }
            self.saved.push(self.state);
            Ok(())
        }

        fn restore(&mut self, saved_dc: i32) -> Result<(), &'static str> {
            let index = saved_state_index(self.saved.len(), saved_dc)?;
            self.state = self.saved[index];
            self.saved.truncate(index);
            Ok(())
        }

        fn set_transform(&mut self, transform: Transform) {
            self.state.transform = transform;
        }

        fn modify_transform(
            &mut self,
            transform: Transform,
            mode: u32,
        ) -> Result<(), &'static str> {
            self.state.transform = match mode {
                1 => Transform::IDENTITY,
                2 => compose_transforms(transform, self.state.transform)?,
                3 => compose_transforms(self.state.transform, transform)?,
                4 => transform,
                _ => return Err(INVALID),
            };
            Ok(())
        }

        fn charge(&mut self, amount: usize) -> Result<(), &'static str> {
            self.work = self.work.checked_add(amount).ok_or(INVALID)?;
            if self.work > MAX_POINTS {
                return Err(INVALID);
            }
            Ok(())
        }

        fn points(&mut self, count: usize) -> Result<(), &'static str> {
            self.points_at_least(count, 2)
        }

        fn points_to(&mut self, count: usize) -> Result<(), &'static str> {
            self.points_at_least(count, 1)
        }

        fn points_at_least(&mut self, count: usize, minimum: usize) -> Result<(), &'static str> {
            if count < minimum {
                return Err(INVALID);
            }
            self.geometry_charge(count)
        }

        fn geometry_charge(&mut self, amount: usize) -> Result<(), &'static str> {
            self.charge(amount)?;
            if self.path.state == PathState::Open {
                self.path.work = self.path.work.checked_add(amount).ok_or(INVALID)?;
                if self.path.work > MAX_POINTS {
                    return Err(INVALID);
                }
            }
            Ok(())
        }

        fn curves(&mut self, count: usize) -> Result<(), &'static str> {
            // Charge curved segments more than straight primitive points.
            // This joint work bound is conservative accounting, not a CPU deadline.
            self.points(count.checked_mul(32).ok_or(INVALID)?)
        }

        fn no_current_path(&self) -> Result<(), &'static str> {
            if self.path.state == PathState::None {
                Ok(())
            } else {
                Err(INVALID)
            }
        }

        fn begin_path(&mut self) -> Result<(), &'static str> {
            if self.path.state == PathState::Open {
                return Err(INVALID);
            }
            self.path = Path {
                state: PathState::Open,
                work: 0,
            };
            Ok(())
        }

        fn end_path(&mut self) -> Result<(), &'static str> {
            if self.path.state != PathState::Open {
                return Err(INVALID);
            }
            self.path.state = PathState::Closed;
            Ok(())
        }

        fn close_figure(&mut self) -> Result<(), &'static str> {
            if self.path.state == PathState::Open {
                Ok(())
            } else {
                Err(INVALID)
            }
        }

        fn abort_path(&mut self) {
            self.path = Path::default();
        }

        fn closed_path_work(&self) -> Result<usize, &'static str> {
            if self.path.state == PathState::Closed {
                Ok(self.path.work)
            } else {
                Err(INVALID)
            }
        }

        fn flatten_path(&mut self) -> Result<(), &'static str> {
            let work = self.closed_path_work()?;
            self.charge(work.max(1))
        }

        fn wide_pen_selected(&self) -> bool {
            let Some(owner) = self.state.pen else {
                return false;
            };
            matches!(
                self.slots.get(owner),
                Some(Some(Object::Pen { width })) if *width > 1
            )
        }

        fn widen_path(&mut self) -> Result<(), &'static str> {
            let work = self.closed_path_work()?;
            if work == 0 || !self.wide_pen_selected() {
                return Err(INVALID);
            }
            let grown = work.checked_mul(64).ok_or(INVALID)?;
            self.charge(grown - work)?;
            self.path.work = grown;
            Ok(())
        }

        fn paint_path(&mut self, stroke: bool, fill: bool) -> Result<(), &'static str> {
            let work = self.closed_path_work()?;
            let weight = if stroke && self.wide_pen_selected() {
                64
            } else if stroke && fill {
                3
            } else if stroke {
                2
            } else {
                1
            };
            self.charge(work.max(1).checked_mul(weight).ok_or(INVALID)?)?;
            self.path = Path::default();
            Ok(())
        }

        fn select_clip_path(&mut self) -> Result<(), &'static str> {
            let work = self.closed_path_work()?;
            self.charge(work.max(1).checked_mul(4).ok_or(INVALID)?)?;
            self.path = Path::default();
            Ok(())
        }

        fn modify_clip(&mut self) -> Result<(), &'static str> {
            self.charge(128)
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

    fn saved_state_index(len: usize, saved_dc: i32) -> Result<usize, &'static str> {
        if saved_dc >= 0 {
            return Err(INVALID);
        }
        len.checked_sub(saved_dc.unsigned_abs() as usize)
            .ok_or(INVALID)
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
        let primitive_work = objects.work.max(1);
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

    fn region_rectangles(bytes: &[u8]) -> Result<usize, &'static str> {
        if bytes.len() < 32 || u32_at(bytes, 0)? != 32 || u32_at(bytes, 4)? != 1 {
            return Err(INVALID);
        }
        let count = u32_at(bytes, 8)? as usize;
        let size = u32_at(bytes, 12)? as usize;
        if count == 0
            || count > MAX_REGION_RECTS
            || size != count.checked_mul(16).ok_or(INVALID)?
            || bytes.len() != 32usize.checked_add(size).ok_or(INVALID)?
        {
            return Err(INVALID);
        }
        rectangle(bytes, 16)?;
        let bounds = [
            i32_at(bytes, 16)?,
            i32_at(bytes, 20)?,
            i32_at(bytes, 24)?,
            i32_at(bytes, 28)?,
        ];
        if bounds[0] >= bounds[2] || bounds[1] >= bounds[3] {
            return Err(INVALID);
        }
        for index in 0..count {
            let offset = 32 + index * 16;
            let rect = [
                i32_at(bytes, offset)?,
                i32_at(bytes, offset + 4)?,
                i32_at(bytes, offset + 8)?,
                i32_at(bytes, offset + 12)?,
            ];
            if rect[0] >= rect[2]
                || rect[1] >= rect[3]
                || rect[0] < bounds[0]
                || rect[1] < bounds[1]
                || rect[2] > bounds[2]
                || rect[3] > bounds[3]
            {
                return Err(INVALID);
            }
        }
        Ok(count)
    }

    fn color(value: u32) -> Result<(), &'static str> {
        if value > 0x00ff_ffff {
            return Err(INVALID);
        }
        Ok(())
    }

    fn color_adjustment(bytes: &[u8]) -> Result<bool, &'static str> {
        if u16_at(bytes, 8)? != 24 {
            return Err(INVALID);
        }
        let flags = u16_at(bytes, 10)?;
        let illuminant = u16_at(bytes, 12)?;
        let gammas = [u16_at(bytes, 14)?, u16_at(bytes, 16)?, u16_at(bytes, 18)?];
        let reference_black = u16_at(bytes, 20)?;
        let reference_white = u16_at(bytes, 22)?;
        let adjustments = [
            i16_at(bytes, 24)?,
            i16_at(bytes, 26)?,
            i16_at(bytes, 28)?,
            i16_at(bytes, 30)?,
        ];
        if flags > 3
            || illuminant > 8
            || gammas.iter().any(|value| !(2500..=65_000).contains(value))
            || !(0..=4000).contains(&reference_black)
            || !(6000..=10_000).contains(&reference_white)
            || adjustments
                .iter()
                .any(|value| !(-100..=100).contains(value))
        {
            return Err(INVALID);
        }
        Ok(flags != 0
            || illuminant != 0
            || gammas != [10_000; 3]
            || reference_black != 0
            || reference_white != 10_000
            || adjustments != [0; 4])
    }

    fn emf_comment(record: &[u8]) -> Result<(), &'static str> {
        let data_size = u32_at(record, 8)? as usize;
        if data_size > MAX_COMMENT_BYTES {
            return Err(INVALID);
        }
        let padded_size = 12usize
            .checked_add(data_size)
            .and_then(|size| size.checked_add(3))
            .map(|size| size & !3)
            .ok_or(INVALID)?;
        exact(record, padded_size)?;
        if data_size >= 4
            && matches!(
                u32_at(record, 12)?,
                EMR_COMMENT_EMFSPOOL | EMR_COMMENT_EMFPLUS | EMR_COMMENT_PUBLIC
            )
        {
            return Err(INVALID);
        }
        Ok(())
    }

    fn neutral_emf_escape(function: u32) -> bool {
        matches!(
            function,
            EMR_ESCAPE_QUERYESCSUPPORT
                | EMR_ESCAPE_GETSCALINGFACTOR
                | EMR_ESCAPE_MFCOMMENT
                | EMR_ESCAPE_SETCOPYCOUNT
                | EMR_ESCAPE_SETLINECAP
                | EMR_ESCAPE_SETLINEJOIN
                | EMR_ESCAPE_SETMITERLIMIT
                | EMR_ESCAPE_SETDIBSCALING
                | EMR_ESCAPE_EPSPRINTING
                | EMR_ESCAPE_POSTSCRIPT_IGNORE
                | EMR_ESCAPE_MOUSETRAILS
        )
    }

    fn padded_escape_end(offset: usize, length: usize) -> Result<usize, &'static str> {
        offset
            .checked_add(length)
            .and_then(|end| end.checked_add(3))
            .map(|end| end & !3)
            .ok_or(INVALID)
    }

    fn emf_escape(record: &[u8]) -> Result<(), &'static str> {
        if record.len() < 16 {
            return Err(INVALID);
        }
        let function = u32_at(record, 8)?;
        let data = u32_at(record, 12)? as usize;
        if !neutral_emf_escape(function) || data > MAX_EMF_ESCAPE_BYTES {
            return Err(INVALID);
        }
        exact(record, padded_escape_end(16, data)?)
    }

    fn emf_named_escape(record: &[u8]) -> Result<(), &'static str> {
        if record.len() < 20 {
            return Err(INVALID);
        }
        let function = u32_at(record, 8)?;
        let driver = u32_at(record, 12)? as usize;
        let data = u32_at(record, 16)? as usize;
        if !neutral_emf_escape(function)
            || driver < 4
            || !driver.is_multiple_of(2)
            || driver > MAX_EMF_ESCAPE_BYTES
            || data > MAX_EMF_ESCAPE_BYTES
        {
            return Err(INVALID);
        }
        let name_end = 20usize.checked_add(driver).ok_or(INVALID)?;
        exact(record, padded_escape_end(name_end, data)?)?;
        let name = record.get(20..name_end).ok_or(INVALID)?;
        if !name.ends_with(&[0, 0]) {
            return Err(INVALID);
        }
        utf16_text(&name[..driver - 2])
    }

    fn brush(style: u32, hatch: u32) -> Result<(), &'static str> {
        if !matches!(style, 0..=2) || (style == 2 && hatch > 5) || (style != 2 && hatch != 0) {
            return Err(INVALID);
        }
        Ok(())
    }

    fn emf_ext_pen_has_no_dib(
        record_len: usize,
        styles_end: usize,
        off_bmi: usize,
        cb_bmi: usize,
        off_bits: usize,
        cb_bits: usize,
    ) -> bool {
        cb_bmi == 0
            && cb_bits == 0
            && ((off_bmi == 0 && off_bits == 0 && record_len == styles_end)
                || (off_bmi == off_bits && off_bmi >= styles_end && off_bmi == record_len))
    }

    fn emf_ext_create_pen(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        if record.len() < 52 {
            return Err(INVALID);
        }
        let index = u32_at(record, 8)? as usize;
        let off_bmi = u32_at(record, 12)? as usize;
        let cb_bmi = u32_at(record, 16)? as usize;
        let off_bits = u32_at(record, 20)? as usize;
        let cb_bits = u32_at(record, 24)? as usize;
        if index == 0 {
            return Err(INVALID);
        }
        let pen_style = u32_at(record, 28)?;
        let width = u32_at(record, 32)?;
        let brush_style = u32_at(record, 36)?;
        let color_ref = u32_at(record, 40)?;
        let brush_hatch = u32_at(record, 44)?;
        let entries = u32_at(record, 48)? as usize;
        if pen_style & !0x000f_ff0f != 0 {
            return Err(INVALID);
        }
        let line = pen_style & 0x0f;
        let geometric = pen_style & 0x000f_0000;
        if line > 8
            || !matches!(pen_style & 0x0f00, 0 | 0x0100 | 0x0200)
            || !matches!(pen_style & 0xf000, 0 | 0x1000 | 0x2000)
            || !matches!(geometric, 0 | 0x0001_0000)
            || (line == 8 && geometric != 0)
            || (geometric == 0 && (width != 1 || (pen_style & 0xff00) != 0))
            || width > 4096
        {
            return Err(INVALID);
        }
        color(color_ref)?;
        if (line == 7) != (entries > 0) || entries > 16 {
            return Err(INVALID);
        }
        let styles_end = 52usize
            .checked_add(entries.checked_mul(4).ok_or(INVALID)?)
            .ok_or(INVALID)?;
        let pattern_dib = match brush_style {
            0 => {
                if !emf_ext_pen_has_no_dib(
                    record.len(),
                    styles_end,
                    off_bmi,
                    cb_bmi,
                    off_bits,
                    cb_bits,
                ) {
                    return Err(INVALID);
                }
                None
            }
            1 if geometric != 0 && line == 5 => {
                if !emf_ext_pen_has_no_dib(
                    record.len(),
                    styles_end,
                    off_bmi,
                    cb_bmi,
                    off_bits,
                    cb_bits,
                ) {
                    return Err(INVALID);
                }
                None
            }
            2 if geometric != 0 => {
                if brush_hatch > 11
                    || !emf_ext_pen_has_no_dib(
                        record.len(),
                        styles_end,
                        off_bmi,
                        cb_bmi,
                        off_bits,
                        cb_bits,
                    )
                {
                    return Err(INVALID);
                }
                None
            }
            5 | 6 if geometric != 0 => {
                if color_ref != 0
                    || off_bmi < styles_end
                    || cb_bmi < 40
                    || off_bits != off_bmi.checked_add(cb_bmi).ok_or(INVALID)?
                    || record.len() != off_bits.checked_add(cb_bits).ok_or(INVALID)?
                {
                    return Err(INVALID);
                }
                let header = record.get(off_bmi..off_bits).ok_or(INVALID)?;
                Some(valid_emf_pattern_dib(header, cb_bmi, cb_bits)?)
            }
            _ => return Err(INVALID),
        };
        for entry in 0..entries {
            let value = u32_at(record, 52 + entry * 4)?;
            if value == 0 || value > MAX_COORDINATE as u32 {
                return Err(INVALID);
            }
        }
        objects.create(
            index,
            Object::Pen {
                width: width as i32,
            },
        )?;
        if let Some(layout) = pattern_dib {
            objects.charge(layout.pixels)?;
        }
        Ok(())
    }

    fn emf_ext_create_font(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        let len = record.len();
        let design_axes = match len {
            104 | 332 => None,
            len @ 368..=432 if (len - 368).is_multiple_of(4) => Some((len - 368) / 4),
            _ => return Err(INVALID),
        };
        let index = u32_at(record, 8)? as usize;
        let height = i32_at(record, 12)?;
        let width = i32_at(record, 16)?;
        let escapement = i32_at(record, 20)?;
        let orientation = i32_at(record, 24)?;
        let weight = i32_at(record, 28)?;
        let clip_precision = record[37];
        let quality = record[38];
        if index == 0
            || height.unsigned_abs() > 4096
            || !(0..=4096).contains(&width)
            || !(-MAX_FONT_ROTATION_TENTHS..=MAX_FONT_ROTATION_TENTHS).contains(&escapement)
            || !(-MAX_FONT_ROTATION_TENTHS..=MAX_FONT_ROTATION_TENTHS).contains(&orientation)
            || !(0..=1000).contains(&weight)
            || record[32..35].iter().any(|flag| *flag > 1)
            || record[36] > 9
            || clip_precision & 0x0f > 3
            || clip_precision & 0xc0 == 0xc0
            || quality > 5
        {
            return Err(INVALID);
        }
        utf16_field(record, 40, 32)?;
        if len != 104 {
            utf16_field(record, 104, 64)?;
            utf16_field(record, 232, 32)?;
        }
        if let Some(axes) = design_axes {
            utf16_field(record, 296, 32)?;
            if u32_at(record, 360)? != 0x0800_7664 || u32_at(record, 364)? != axes as u32 {
                return Err(INVALID);
            }
        }
        objects.create(index, Object::Font)?;
        objects.charge(8)
    }

    fn emf_text_header(record: &[u8]) -> Result<(), &'static str> {
        rectangle(record, 8)?;
        if i32_at(record, 8)? >= i32_at(record, 16)? || i32_at(record, 12)? >= i32_at(record, 20)? {
            return Err(INVALID);
        }
        if u32_at(record, 24)? != 1 {
            return Err(INVALID);
        }
        for offset in [28, 32] {
            let scale = f32_at(record, offset)?;
            if !scale.is_finite() || !(0.01..=64.0).contains(&scale) {
                return Err(INVALID);
            }
        }
        Ok(())
    }

    fn emf_text_entry(
        record: &[u8],
        offset: usize,
        encoding: EmfTextEncoding,
    ) -> Result<EmfTextEntry, &'static str> {
        coordinate(i32_at(record, offset)?)?;
        coordinate(i32_at(record, offset + 4)?)?;
        let count = u32_at(record, offset + 8)? as usize;
        if count == 0 || count > 4096 {
            return Err(INVALID);
        }
        let string_offset = u32_at(record, offset + 12)? as usize;
        let options = u32_at(record, offset + 16)?;
        if options & !0x2006 != 0 {
            return Err(INVALID);
        }
        let rectangle_offset = offset + 20;
        if options & 0x0006 != 0 {
            rectangle(record, rectangle_offset)?;
            if i32_at(record, rectangle_offset)? >= i32_at(record, rectangle_offset + 8)?
                || i32_at(record, rectangle_offset + 4)? >= i32_at(record, rectangle_offset + 12)?
            {
                return Err(INVALID);
            }
        }
        let dx_offset = u32_at(record, offset + 36)? as usize;
        let code_unit_bytes = match encoding {
            EmfTextEncoding::Ansi => 1,
            EmfTextEncoding::Unicode => 2,
        };
        if !string_offset.is_multiple_of(code_unit_bytes) || !dx_offset.is_multiple_of(4) {
            return Err(INVALID);
        }
        Ok(EmfTextEntry {
            count,
            string_offset,
            dx_offset,
            pdy: options & 0x2000 != 0,
        })
    }

    fn emf_text_validate_string(
        record: &[u8],
        entry: EmfTextEntry,
        encoding: EmfTextEncoding,
    ) -> Result<usize, &'static str> {
        let code_unit_bytes = match encoding {
            EmfTextEncoding::Ansi => 1,
            EmfTextEncoding::Unicode => 2,
        };
        let string_end = entry
            .string_offset
            .checked_add(entry.count.checked_mul(code_unit_bytes).ok_or(INVALID)?)
            .ok_or(INVALID)?;
        let text = record.get(entry.string_offset..string_end).ok_or(INVALID)?;
        match encoding {
            EmfTextEncoding::Ansi => ansi_text(text)?,
            EmfTextEncoding::Unicode => utf16_text(text)?,
        }
        Ok(string_end)
    }

    fn emf_text_dx_end(
        record: &[u8],
        dx_offset: usize,
        count: usize,
        pdy: bool,
    ) -> Result<usize, &'static str> {
        let values = count.checked_mul(if pdy { 2 } else { 1 }).ok_or(INVALID)?;
        let dx_end = dx_offset
            .checked_add(values.checked_mul(4).ok_or(INVALID)?)
            .ok_or(INVALID)?;
        let advances = record.get(dx_offset..dx_end).ok_or(INVALID)?;
        for advance in advances.chunks_exact(4) {
            let value = i32::from_le_bytes([advance[0], advance[1], advance[2], advance[3]]);
            if !(-4096..=4096).contains(&value) {
                return Err(INVALID);
            }
        }
        Ok(dx_end)
    }

    fn emf_ext_text_out(
        record: &[u8],
        objects: &mut Objects,
        encoding: EmfTextEncoding,
    ) -> Result<(), &'static str> {
        if record.len() < 76 {
            return Err(INVALID);
        }
        emf_text_header(record)?;
        let entry = emf_text_entry(record, 36, encoding)?;
        if entry.string_offset != 76 {
            return Err(INVALID);
        }
        let string_end = emf_text_validate_string(record, entry, encoding)?;
        let dx_offset = string_end.checked_add(3).ok_or(INVALID)? & !3;
        if entry.dx_offset != dx_offset {
            return Err(INVALID);
        }
        let dx_end = emf_text_dx_end(record, entry.dx_offset, entry.count, entry.pdy)?;
        exact(record, dx_end)?;
        text_work(entry.count, objects)
    }

    fn emf_poly_text_out(
        record: &[u8],
        objects: &mut Objects,
        encoding: EmfTextEncoding,
    ) -> Result<(), &'static str> {
        if record.len() < 40 {
            return Err(INVALID);
        }
        emf_text_header(record)?;
        let strings = u32_at(record, 36)? as usize;
        if strings == 0 || strings > MAX_POLY_TEXT_STRINGS {
            return Err(INVALID);
        }
        let entries_end = 40usize
            .checked_add(strings.checked_mul(40).ok_or(INVALID)?)
            .ok_or(INVALID)?;
        if entries_end > record.len() {
            return Err(INVALID);
        }

        let mut counts = [0usize; MAX_POLY_TEXT_STRINGS];
        let mut dx_offsets = [0usize; MAX_POLY_TEXT_STRINGS];
        let mut pdy = [false; MAX_POLY_TEXT_STRINGS];
        let mut string_cursor = entries_end;
        let mut total_characters = 0usize;
        for index in 0..strings {
            let entry = emf_text_entry(record, 40 + index * 40, encoding)?;
            if entry.string_offset != string_cursor {
                return Err(INVALID);
            }
            string_cursor = emf_text_validate_string(record, entry, encoding)?;
            total_characters = total_characters.checked_add(entry.count).ok_or(INVALID)?;
            if total_characters > 4096 {
                return Err(INVALID);
            }
            counts[index] = entry.count;
            dx_offsets[index] = entry.dx_offset;
            pdy[index] = entry.pdy;
        }

        let mut dx_cursor = string_cursor.checked_add(3).ok_or(INVALID)? & !3;
        for index in 0..strings {
            if dx_offsets[index] != dx_cursor {
                return Err(INVALID);
            }
            dx_cursor = emf_text_dx_end(record, dx_cursor, counts[index], pdy[index])?;
        }
        exact(record, dx_cursor)?;
        text_work(total_characters, objects)
    }

    fn emf_small_text_out(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        if record.len() < 36 {
            return Err(INVALID);
        }
        coordinate(i32_at(record, 8)?)?;
        coordinate(i32_at(record, 12)?)?;
        let count = u32_at(record, 16)? as usize;
        if count == 0 || count > 4096 {
            return Err(INVALID);
        }
        let options = u32_at(record, 20)?;
        let no_rectangle = options & 0x0100 != 0;
        let small_characters = options & 0x0200 != 0;
        if options & !0x0306 != 0 || (no_rectangle && options & 0x0006 != 0) {
            return Err(INVALID);
        }
        if u32_at(record, 24)? != 1 {
            return Err(INVALID);
        }
        for offset in [28, 32] {
            let scale = f32_at(record, offset)?;
            if !scale.is_finite() || !(0.01..=64.0).contains(&scale) {
                return Err(INVALID);
            }
        }
        let text_start: usize = if no_rectangle { 36 } else { 52 };
        if !no_rectangle {
            rectangle(record, 36)?;
            if i32_at(record, 36)? >= i32_at(record, 44)?
                || i32_at(record, 40)? >= i32_at(record, 48)?
            {
                return Err(INVALID);
            }
        }
        let code_unit_bytes = if small_characters { 1 } else { 2 };
        let text_end = text_start
            .checked_add(count.checked_mul(code_unit_bytes).ok_or(INVALID)?)
            .ok_or(INVALID)?;
        let padded = text_end.checked_add(3).ok_or(INVALID)? & !3;
        exact(record, padded)?;
        let text = record.get(text_start..text_end).ok_or(INVALID)?;
        if small_characters {
            small_unicode_text(text)?;
        } else {
            utf16_text(text)?;
        }
        text_work(count, objects)
    }

    fn emf_region_work(
        record: &[u8],
        kind: u32,
        objects: &mut Objects,
    ) -> Result<(), &'static str> {
        let header = match kind {
            71 => 32,
            72 => 40,
            73 | 74 => 28,
            _ => return Err(INVALID),
        };
        if record.len() < header {
            return Err(INVALID);
        }
        rectangle(record, 8)?;
        let size = u32_at(record, 24)? as usize;
        if header.checked_add(size).ok_or(INVALID)? != record.len() {
            return Err(INVALID);
        }
        let data = &record[header..];
        if data.is_empty() {
            return Err(INVALID);
        }
        if kind == 72 {
            for offset in [32, 36] {
                if !(1..=4096).contains(&i32_at(record, offset)?) {
                    return Err(INVALID);
                }
            }
        }
        if matches!(kind, 71 | 72) {
            objects.check_brush(u32_at(record, 28)?, 0x8000_0000)?;
        }
        let rectangles = region_rectangles(data)?;
        objects.charge(
            128usize
                .checked_add(rectangles.checked_mul(4).ok_or(INVALID)?)
                .ok_or(INVALID)?,
        )
    }

    fn text_alignment(value: u32) -> Result<(), &'static str> {
        if value & !0x011f != 0
            || !matches!(value & 0x0006, 0 | 2 | 6)
            || !matches!(value & 0x0018, 0 | 8 | 0x18)
        {
            return Err(INVALID);
        }
        Ok(())
    }

    fn emf_gradient_fill_work(record: &[u8]) -> Result<usize, &'static str> {
        if record.len() < 36 {
            return Err(INVALID);
        }
        rectangle(record, 8)?;
        let vertices = u32_at(record, 24)? as usize;
        let fills = u32_at(record, 28)? as usize;
        let mode = u32_at(record, 32)?;
        let minimum_vertices = match mode {
            0 | 1 => 2,
            2 => 3,
            _ => return Err(INVALID),
        };
        if vertices < minimum_vertices || vertices > MAX_POINTS || fills == 0 || fills > MAX_POINTS
        {
            return Err(INVALID);
        }
        let vertex_bytes = vertices.checked_mul(16).ok_or(INVALID)?;
        let fill_start = 36usize.checked_add(vertex_bytes).ok_or(INVALID)?;
        exact(
            record,
            fill_start
                .checked_add(fills.checked_mul(12).ok_or(INVALID)?)
                .ok_or(INVALID)?,
        )?;
        for index in 0..vertices {
            pair(record, 36 + index * 16, false, false)?;
        }
        let indices = if mode == 2 { 3 } else { 2 };
        let stride = if mode == 2 { 12 } else { 8 };
        for fill in 0..fills {
            let offset = fill_start + fill * stride;
            for index in 0..indices {
                if u32_at(record, offset + index * 4)? as usize >= vertices {
                    return Err(INVALID);
                }
            }
        }
        vertices
            .checked_add(fills.checked_mul(16).ok_or(INVALID)?)
            .ok_or(INVALID)
    }

    fn wmf_polypolygon_points(record: &[u8]) -> Result<usize, &'static str> {
        let polygons = usize::from(u16_at(record, 6)?);
        if polygons == 0 || polygons > MAX_POINTS / 2 {
            return Err(INVALID);
        }
        let counts_end = 8usize
            .checked_add(polygons.checked_mul(2).ok_or(INVALID)?)
            .ok_or(INVALID)?;
        let mut points = 0usize;
        for index in 0..polygons {
            let count = usize::from(u16_at(record, 8 + index * 2)?);
            if count < 2 {
                return Err(INVALID);
            }
            points = points.checked_add(count).ok_or(INVALID)?;
            if points > MAX_POINTS {
                return Err(INVALID);
            }
        }
        exact(
            record,
            counts_end
                .checked_add(points.checked_mul(4).ok_or(INVALID)?)
                .ok_or(INVALID)?,
        )?;
        Ok(points)
    }

    struct PatternDibLayout {
        width: usize,
        height: usize,
        palette_entries: usize,
        pixels: usize,
        pixel_bytes: usize,
    }

    struct WmfDib {
        width: usize,
        height: usize,
        pixels: usize,
    }

    struct PackedDib32Alpha {
        width: usize,
        height: usize,
        pixels: usize,
        pixel_bytes: usize,
    }

    fn dib_layout(
        header: &[u8],
        bits_per_pixel: u16,
        palette_entries: usize,
        allow_full_color_table: bool,
    ) -> Result<PatternDibLayout, &'static str> {
        if header.len() < 40
            || u32_at(header, 0)? != 40
            || u16_at(header, 12)? != 1
            || u16_at(header, 14)? != bits_per_pixel
            || u32_at(header, 16)? != 0
            || u32_at(header, 36)? != 0
        {
            return Err(INVALID);
        }
        let used = u32_at(header, 32)? as usize;
        if used != 0 && (!allow_full_color_table || used != palette_entries) {
            return Err(INVALID);
        }
        let width = i32_at(header, 4)?;
        let height = i32_at(header, 8)?;
        if width <= 0 || height == 0 {
            return Err(INVALID);
        }
        let width = width as usize;
        let height = height.unsigned_abs() as usize;
        dimensions(width as i64, height as i64)?;
        let pixels = width.checked_mul(height).ok_or(INVALID)?;
        if pixels > MAX_POINTS {
            return Err(INVALID);
        }
        let stride = width
            .checked_mul(usize::from(bits_per_pixel))
            .and_then(|value| value.checked_add(31))
            .map(|value| (value / 32) * 4)
            .ok_or(INVALID)?;
        let pixel_bytes = stride.checked_mul(height).ok_or(INVALID)?;
        let image_size = u32_at(header, 20)?;
        if image_size != 0 && image_size as usize != pixel_bytes {
            return Err(INVALID);
        }
        Ok(PatternDibLayout {
            width,
            height,
            palette_entries,
            pixels,
            pixel_bytes,
        })
    }

    fn pattern_dib_layout(
        header: &[u8],
        bits_per_pixel: u16,
        allow_full_color_table: bool,
    ) -> Result<PatternDibLayout, &'static str> {
        let palette_entries = match bits_per_pixel {
            1 => 2,
            4 => 16,
            8 => 256,
            24 => 0,
            _ => return Err(INVALID),
        };
        dib_layout(
            header,
            bits_per_pixel,
            palette_entries,
            allow_full_color_table,
        )
    }

    // EMR_CREATEDIBPATTERNBRUSHPT agrees between GDI and GDI+ for 16/32-bit
    // BI_RGB tiles, while Windows GDI+ paints WMF 16/32-bit pattern brushes
    // white. Keep this direct-color allowance EMF-specific.
    fn emf_pattern_dib_layout(
        header: &[u8],
        bits_per_pixel: u16,
    ) -> Result<PatternDibLayout, &'static str> {
        let palette_entries = match bits_per_pixel {
            1 => 2,
            4 => 16,
            8 => 256,
            16 | 24 | 32 => 0,
            _ => return Err(INVALID),
        };
        dib_layout(header, bits_per_pixel, palette_entries, true)
    }

    // META_SETDIBTODEV and EMR_SETDIBITSTODEVICE are the private-memory
    // transfers whose GDI+ playback handles 16/32-bit BI_RGB rows. Keep the
    // other DIB records on their narrower depth gates.
    fn set_dib_transfer_layout(
        header: &[u8],
        bits_per_pixel: u16,
    ) -> Result<PatternDibLayout, &'static str> {
        let palette_entries = match bits_per_pixel {
            1 => 2,
            4 => 16,
            8 => 256,
            16 | 24 | 32 => 0,
            _ => return Err(INVALID),
        };
        dib_layout(header, bits_per_pixel, palette_entries, true)
    }

    // EMR_BITBLT, EMR_STRETCHBLT and EMR_STRETCHDIBITS agree between GDI and
    // GDI+ for complete 4/8-bit palettes and 24/32-bit BI_RGB rows. Windows
    // truncates or misdecodes 1-bit and 16-bit sources, so keep those depths
    // out of the shared allowlist.
    fn emf_dib_transfer_layout(
        header: &[u8],
        bits_per_pixel: u16,
    ) -> Result<PatternDibLayout, &'static str> {
        let palette_entries = match bits_per_pixel {
            4 => 16,
            8 => 256,
            24 | 32 => 0,
            _ => return Err(INVALID),
        };
        dib_layout(header, bits_per_pixel, palette_entries, true)
    }

    // GDI and GDI+ agree on these 32-bit BI_RGB/BI_BITFIELDS sources in either
    // row orientation when partial alpha and constant-alpha blending are absent.
    fn packed_dib_32_alpha(bytes: &[u8]) -> Result<PackedDib32Alpha, &'static str> {
        if !matches!(bytes.len(), 40 | 52)
            || u32_at(bytes, 0)? != 40
            || u16_at(bytes, 12)? != 1
            || u16_at(bytes, 14)? != 32
            || u32_at(bytes, 32)? != 0
            || u32_at(bytes, 36)? != 0
        {
            return Err(INVALID);
        }
        let compression = u32_at(bytes, 16)?;
        if (bytes.len() == 40 && compression != 0)
            || (bytes.len() == 52
                && (compression != 3
                    || u32_at(bytes, 40)? != 0x00ff_0000
                    || u32_at(bytes, 44)? != 0x0000_ff00
                    || u32_at(bytes, 48)? != 0x0000_00ff))
        {
            return Err(INVALID);
        }
        let width = i32_at(bytes, 4)?;
        let height = i32_at(bytes, 8)?;
        if width <= 0 || height == 0 {
            return Err(INVALID);
        }
        let width = width as usize;
        let height = height.unsigned_abs() as usize;
        dimensions(width as i64, height as i64)?;
        let pixels = width.checked_mul(height).ok_or(INVALID)?;
        if pixels > MAX_POINTS {
            return Err(INVALID);
        }
        let pixel_bytes = pixels.checked_mul(4).ok_or(INVALID)?;
        let image_size = u32_at(bytes, 20)?;
        if image_size != 0 && image_size as usize != pixel_bytes {
            return Err(INVALID);
        }
        Ok(PackedDib32Alpha {
            width,
            height,
            pixels,
            pixel_bytes,
        })
    }

    fn emf_alpha_blend(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        if record.len() < 152 {
            return Err(INVALID);
        }
        rectangle(record, 8)?;
        let x_dest = i32_at(record, 24)?;
        let y_dest = i32_at(record, 28)?;
        let width = i32_at(record, 32)?;
        let height = i32_at(record, 36)?;
        coordinate(x_dest)?;
        coordinate(y_dest)?;
        if width <= 0
            || height <= 0
            || record[40] != 0
            || record[41] != 0
            || record[42] != 0xff
            || !matches!(record[43], 0 | 1)
            || i32_at(record, 44)? != 0
            || i32_at(record, 48)? != 0
            || u32_at(record, 52)? != 0x3f80_0000
            || u32_at(record, 56)? != 0
            || u32_at(record, 60)? != 0
            || u32_at(record, 64)? != 0x3f80_0000
            || u32_at(record, 68)? != 0
            || u32_at(record, 72)? != 0
        {
            return Err(INVALID);
        }
        dimensions(i64::from(width), i64::from(height))?;
        color(u32_at(record, 76)?)?;
        if u32_at(record, 80)? != 0 {
            return Err(INVALID);
        }
        let off_bmi = u32_at(record, 84)? as usize;
        let cb_bmi = u32_at(record, 88)? as usize;
        let off_bits = u32_at(record, 92)? as usize;
        let cb_bits = u32_at(record, 96)? as usize;
        if off_bmi != 108 || off_bits != off_bmi.checked_add(cb_bmi).ok_or(INVALID)? {
            return Err(INVALID);
        }
        let dib = packed_dib_32_alpha(record.get(off_bmi..off_bits).ok_or(INVALID)?)?;
        let source_width = i32_at(record, 100)?;
        let source_height = i32_at(record, 104)?;
        if cb_bits != dib.pixel_bytes
            || source_width <= 0
            || source_height <= 0
            || source_width as usize > dib.width
            || source_height as usize > dib.height
        {
            return Err(INVALID);
        }
        exact(
            record,
            off_bits.checked_add(dib.pixel_bytes).ok_or(INVALID)?,
        )?;
        let right = i64::from(x_dest) + i64::from(width) - 1;
        let bottom = i64::from(y_dest) + i64::from(height) - 1;
        if right != i64::from(i32_at(record, 16)?)
            || bottom != i64::from(i32_at(record, 20)?)
            || i32_at(record, 8)? != x_dest
            || i32_at(record, 12)? != y_dest
        {
            return Err(INVALID);
        }
        if record[43] == 1 {
            for pixel in record[off_bits..].chunks_exact(4) {
                if !matches!(pixel[3], 0 | 255)
                    || (pixel[3] == 0 && pixel[..3].iter().any(|byte| *byte != 0))
                {
                    return Err(INVALID);
                }
            }
        }
        objects.charge(dib.pixels)
    }

    fn emf_transparent_blt(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        if record.len() < 148 {
            return Err(INVALID);
        }
        rectangle(record, 8)?;
        let x_dest = i32_at(record, 24)?;
        let y_dest = i32_at(record, 28)?;
        let width = i32_at(record, 32)?;
        let height = i32_at(record, 36)?;
        let source_width = i32_at(record, 100)?;
        let source_height = i32_at(record, 104)?;
        coordinate(x_dest)?;
        coordinate(y_dest)?;
        let off_bmi = u32_at(record, 84)? as usize;
        let cb_bmi = u32_at(record, 88)? as usize;
        let off_bits = u32_at(record, 92)? as usize;
        if width <= 0
            || height <= 0
            || i32_at(record, 44)? != 0
            || i32_at(record, 48)? != 0
            || u32_at(record, 52)? != 0x3f80_0000
            || u32_at(record, 56)? != 0
            || u32_at(record, 60)? != 0
            || u32_at(record, 64)? != 0x3f80_0000
            || u32_at(record, 68)? != 0
            || u32_at(record, 72)? != 0
            || u32_at(record, 80)? != 0
            || off_bmi != 108
            || cb_bmi < 40
            || off_bits != off_bmi.checked_add(cb_bmi).ok_or(INVALID)?
        {
            return Err(INVALID);
        }
        dimensions(i64::from(width), i64::from(height))?;
        color(u32_at(record, 40)?)?;
        color(u32_at(record, 76)?)?;
        let header = record.get(off_bmi..off_bits).ok_or(INVALID)?;
        let layout = emf_dib_transfer_layout(header, u16_at(header, 14)?)?;
        let palette_bytes = layout.palette_entries.checked_mul(4).ok_or(INVALID)?;
        if cb_bmi != 40usize.checked_add(palette_bytes).ok_or(INVALID)? {
            return Err(INVALID);
        }
        for entry in 0..layout.palette_entries {
            color(u32_at(header, 40 + entry * 4)?)?;
        }
        // GDI and GDI+ agree for every admitted target size, top-left crop and
        // source height when the metafile is replayed at its intrinsic size,
        // as this decoder does.
        if u32_at(record, 96)? as usize != layout.pixel_bytes
            || source_width <= 0
            || source_height <= 0
            || source_width as usize > layout.width
            || source_height as usize > layout.height
        {
            return Err(INVALID);
        }
        exact(
            record,
            off_bits.checked_add(layout.pixel_bytes).ok_or(INVALID)?,
        )?;
        let right = i64::from(x_dest) + i64::from(width) - 1;
        let bottom = i64::from(y_dest) + i64::from(height) - 1;
        if right != i64::from(i32_at(record, 16)?)
            || bottom != i64::from(i32_at(record, 20)?)
            || i32_at(record, 8)? != x_dest
            || i32_at(record, 12)? != y_dest
        {
            return Err(INVALID);
        }
        objects.charge(layout.pixels)
    }

    fn emf_pixel_format(record: &[u8]) -> Result<(), &'static str> {
        const KNOWN_FLAGS: u32 = 0xe000_9fff;

        if record.len() != 48
            || u16_at(record, 8)? != 40
            || u16_at(record, 10)? != 1
            || u32_at(record, 12)? & !KNOWN_FLAGS != 0
            || !matches!(record[16], 0 | 1)
            || record[17] > 32
            || record[26] > 64
            || record[27..=30].iter().any(|bits| *bits > record[26])
            || record[31] > 32
            || record[32] > 32
            || record[34] != 0
            || record[35] != 0
            || u32_at(record, 36)? != 0
            || u32_at(record, 40)? != 0
            || u32_at(record, 44)? != 0
        {
            return Err(INVALID);
        }
        for (bits, shift) in [(18, 19), (20, 21), (22, 23), (24, 25)] {
            let width = u16::from(record[bits]);
            let offset = u16::from(record[shift]);
            if width > 32 || offset > 31 || width + offset > 32 {
                return Err(INVALID);
            }
        }
        Ok(())
    }

    fn emf_color_space(
        record: &[u8],
        wide: bool,
        objects: &mut Objects,
    ) -> Result<(), &'static str> {
        let metadata_size = if wide { 588usize } else { 328usize };
        let metadata_end = 12usize.checked_add(metadata_size).ok_or(INVALID)?;
        exact(
            record,
            metadata_end
                .checked_add(if wide { 8 } else { 0 })
                .ok_or(INVALID)?,
        )?;
        let index = u32_at(record, 8)? as usize;
        if index == 0
            || u32_at(record, 12)? != EMR_COLORSPACE_SIGNATURE
            || u32_at(record, 16)? != EMR_COLORSPACE_VERSION
            || u32_at(record, 20)? as usize != metadata_size
            || !matches!(
                u32_at(record, 24)?,
                EMR_COLORSPACE_SRGB | EMR_COLORSPACE_WINDOWS
            )
            || !matches!(u32_at(record, 28)?, 1 | 2 | 4 | 8)
            || record[80..metadata_end].iter().any(|byte| *byte != 0)
        {
            return Err(INVALID);
        }
        if wide && (u32_at(record, metadata_end)? != 0 || u32_at(record, metadata_end + 4)? != 0) {
            return Err(INVALID);
        }
        objects.create(index, Object::ColorSpace)?;
        objects.charge(EMR_COLORSPACE_WORK)
    }

    fn valid_emf_pattern_dib(
        header: &[u8],
        cb_bmi: usize,
        cb_bits: usize,
    ) -> Result<PatternDibLayout, &'static str> {
        let bits_per_pixel = u16_at(header, 14)?;
        let layout = emf_pattern_dib_layout(header, bits_per_pixel)?;
        let palette_bytes = layout.palette_entries.checked_mul(4).ok_or(INVALID)?;
        if cb_bmi != 40usize.checked_add(palette_bytes).ok_or(INVALID)?
            || cb_bits != layout.pixel_bytes
        {
            return Err(INVALID);
        }
        for entry in 0..layout.palette_entries {
            color(u32_at(header, 40 + entry * 4)?)?;
        }
        Ok(layout)
    }

    fn emf_pattern_brush(
        record: &[u8],
        kind: u32,
        objects: &mut Objects,
    ) -> Result<(), &'static str> {
        if record.len() < 32 {
            return Err(INVALID);
        }
        let index = u32_at(record, 8)? as usize;
        let usage = u32_at(record, 12)?;
        let off_bmi = u32_at(record, 16)? as usize;
        let cb_bmi = u32_at(record, 20)? as usize;
        let off_bits = u32_at(record, 24)? as usize;
        let cb_bits = u32_at(record, 28)? as usize;
        if index == 0
            || off_bmi < 32
            || cb_bmi < 40
            || off_bits != off_bmi.checked_add(cb_bmi).ok_or(INVALID)?
            || record.len() != off_bits.checked_add(cb_bits).ok_or(INVALID)?
        {
            return Err(INVALID);
        }
        let header = record.get(off_bmi..off_bits).ok_or(INVALID)?;
        match kind {
            93 => {
                if usage != 2 {
                    return Err(INVALID);
                }
                let layout = pattern_dib_layout(header, 1, false)?;
                if cb_bmi != 40
                    || cb_bits != layout.pixel_bytes
                    || i32_at(header, 8)? < 0
                    || objects.palette_activity
                {
                    return Err(INVALID);
                }
                objects.create(index, Object::Brush)?;
                objects.monochrome_pattern_brush = true;
                objects.charge(layout.pixels)
            }
            94 => {
                if usage != 0 {
                    return Err(INVALID);
                }
                let layout = valid_emf_pattern_dib(header, cb_bmi, cb_bits)?;
                objects.create(index, Object::Brush)?;
                objects.charge(layout.pixels)
            }
            _ => Err(INVALID),
        }
    }

    fn emf_palette_record(
        record: &[u8],
        kind: u32,
        objects: &mut Objects,
    ) -> Result<(), &'static str> {
        if objects.monochrome_pattern_brush {
            return Err(INVALID);
        }
        match kind {
            48 => {
                exact(record, 12)?;
                let index = u32_at(record, 8)?;
                if index == 0x8000_000f {
                    objects.select_default_palette()
                } else if index == 0 {
                    Err(INVALID)
                } else {
                    objects.select_palette(index as usize)
                }
            }
            49 => {
                if record.len() < 20 || u16_at(record, 12)? != 0x0300 {
                    return Err(INVALID);
                }
                let index = u32_at(record, 8)? as usize;
                let entries = u16_at(record, 14)? as usize;
                if index == 0 || entries == 0 || entries > MAX_PALETTE_ENTRIES {
                    return Err(INVALID);
                }
                exact(
                    record,
                    16usize
                        .checked_add(entries.checked_mul(4).ok_or(INVALID)?)
                        .ok_or(INVALID)?,
                )?;
                objects.create(index, Object::Palette { entries })?;
                objects.palette_activity = true;
                objects.charge(entries)
            }
            50 => {
                if record.len() < 24 {
                    return Err(INVALID);
                }
                let index = u32_at(record, 8)? as usize;
                let start = u32_at(record, 12)? as usize;
                let entries = u32_at(record, 16)? as usize;
                exact(
                    record,
                    20usize
                        .checked_add(entries.checked_mul(4).ok_or(INVALID)?)
                        .ok_or(INVALID)?,
                )?;
                objects.set_palette_entries(index, start, entries)
            }
            51 => {
                exact(record, 16)?;
                objects.resize_palette(u32_at(record, 8)? as usize, u32_at(record, 12)? as usize)
            }
            52 => {
                exact(record, 8)?;
                objects.realize_palette()
            }
            111 => {
                exact(record, 24)?;
                let index = u32_at(record, 8)? as usize;
                let start = u32_at(record, 12)? as usize;
                let entries = u32_at(record, 16)? as usize;
                objects.correct_palette_entries(index, start, entries)
            }
            _ => Err(INVALID),
        }
    }

    fn wmf_palette_record(
        record: &[u8],
        kind: u16,
        objects: &mut Objects,
    ) -> Result<(), &'static str> {
        match kind {
            WMF_CREATEPALETTE => {
                if record.len() < 10 || u16_at(record, 6)? != 0x0300 {
                    return Err(INVALID);
                }
                let entries = u16_at(record, 8)? as usize;
                if entries == 0 || entries > MAX_PALETTE_ENTRIES {
                    return Err(INVALID);
                }
                exact(
                    record,
                    10usize
                        .checked_add(entries.checked_mul(4).ok_or(INVALID)?)
                        .ok_or(INVALID)?,
                )?;
                objects.create_next(Object::Palette { entries })?;
                objects.palette_activity = true;
                objects.charge(entries)
            }
            WMF_SETPALENTRIES | WMF_ANIMATEPALETTE => {
                if record.len() < 10 {
                    return Err(INVALID);
                }
                let start = u16_at(record, 6)? as usize;
                let entries = u16_at(record, 8)? as usize;
                if entries == 0 || entries > MAX_PALETTE_ENTRIES {
                    return Err(INVALID);
                }
                exact(
                    record,
                    10usize
                        .checked_add(entries.checked_mul(4).ok_or(INVALID)?)
                        .ok_or(INVALID)?,
                )?;
                let index = objects.state.palette.ok_or(INVALID)?;
                objects.set_palette_entries(index, start, entries)
            }
            WMF_SELECTPALETTE => {
                exact(record, 8)?;
                objects.select_palette(u16_at(record, 6)? as usize)
            }
            WMF_RESIZEPALETTE => {
                exact(record, 8)?;
                objects.resize_selected_palette(u16_at(record, 6)? as usize)
            }
            WMF_REALIZEPALETTE => {
                exact(record, 6)?;
                objects.realize_palette()
            }
            _ => Err(INVALID),
        }
    }

    // Windows GDI and GDI+ private-memory playback ignore these escapes; path,
    // device, banding and drawing escapes stay outside the bounded subset.
    fn wmf_escape(record: &[u8]) -> Result<(), &'static str> {
        if record.len() < 10 {
            return Err(INVALID);
        }
        let function = u16_at(record, 6)?;
        let payload = u16_at(record, 8)? as usize;
        exact(record, 10usize.checked_add(payload).ok_or(INVALID)?)?;
        let allowed = match function {
            WMF_ESCAPE_MFCOMMENT => true,
            WMF_ESCAPE_GETSCALINGFACTOR => payload == 0,
            WMF_ESCAPE_QUERYESCSUPPORT
            | WMF_ESCAPE_SETCOPYCOUNT
            | WMF_ESCAPE_SETLINECAP
            | WMF_ESCAPE_SETLINEJOIN
            | WMF_ESCAPE_SETMITERLIMIT
            | WMF_ESCAPE_SETDIBSCALING
            | WMF_ESCAPE_EPSPRINTING
            | WMF_ESCAPE_POSTSCRIPT_IGNORE
            | WMF_ESCAPE_MOUSETRAILS => payload == 2,
            _ => false,
        };
        if allowed {
            Ok(())
        } else {
            Err(INVALID)
        }
    }

    fn wmf_dib_with_layout(bytes: &[u8], layout: PatternDibLayout) -> Result<WmfDib, &'static str> {
        let palette_bytes = layout.palette_entries.checked_mul(4).ok_or(INVALID)?;
        let pixels_at = 40usize.checked_add(palette_bytes).ok_or(INVALID)?;
        exact(
            bytes,
            pixels_at.checked_add(layout.pixel_bytes).ok_or(INVALID)?,
        )?;
        for entry in 0..layout.palette_entries {
            color(u32_at(bytes, 40 + entry * 4)?)?;
        }
        Ok(WmfDib {
            width: layout.width,
            height: layout.height,
            pixels: layout.pixels,
        })
    }

    fn wmf_dib_bytes(bytes: &[u8], allow_one_bit: bool) -> Result<WmfDib, &'static str> {
        if bytes.len() < 40 {
            return Err(INVALID);
        }
        let bits = u16_at(bytes, 14)?;
        if !(matches!(bits, 4 | 8 | 24) || allow_one_bit && bits == 1) {
            return Err(INVALID);
        }
        let layout = pattern_dib_layout(bytes, bits, true)?;
        wmf_dib_with_layout(bytes, layout)
    }

    fn wmf_set_dib_bytes(bytes: &[u8]) -> Result<WmfDib, &'static str> {
        if bytes.len() < 40 {
            return Err(INVALID);
        }
        let bits = u16_at(bytes, 14)?;
        let layout = set_dib_transfer_layout(bytes, bits)?;
        wmf_dib_with_layout(bytes, layout)
    }

    fn wmf_dib(record: &[u8], offset: usize) -> Result<WmfDib, &'static str> {
        wmf_dib_bytes(record.get(offset..).ok_or(INVALID)?, false)
    }

    fn wmf_constant_blt(
        record: &[u8],
        size: usize,
        height_width: [usize; 2],
        objects: &mut Objects,
    ) -> Result<(), &'static str> {
        exact(record, size)?;
        if !matches!(u32_at(record, 6)?, 0x0000_0042 | 0x00ff_0062) {
            return Err(INVALID);
        }
        for at in height_width {
            if !(1..=4096).contains(&i16_at(record, at)?) {
                return Err(INVALID);
            }
        }
        objects.points(4)
    }

    fn wmf_dib_stretch_blt(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        if record.len() < 66 || u32_at(record, 6)? != SRCCOPY {
            return Err(INVALID);
        }
        let source_height = i64::from(i16_at(record, 10)?);
        let source_width = i64::from(i16_at(record, 12)?);
        let source_y = i64::from(i16_at(record, 14)?);
        let source_x = i64::from(i16_at(record, 16)?);
        let destination_height = i64::from(i16_at(record, 18)?);
        let destination_width = i64::from(i16_at(record, 20)?);
        let dib = wmf_dib(record, 26)?;
        let top_down = i32_at(record, 34)? < 0;
        let full_source = source_x == 0
            && source_y == 0
            && source_width == dib.width as i64
            && source_height == dib.height as i64;
        if source_x < 0
            || source_y < 0
            || source_height <= 0
            || source_width <= 0
            || (destination_height != source_height && destination_height != -source_height)
            || (destination_width != source_width && destination_width != -source_width)
            || source_x + source_width > dib.width as i64
            || source_y + source_height > dib.height as i64
            || (top_down && !full_source)
        {
            return Err(INVALID);
        }
        objects.charge(dib.pixels)
    }

    fn wmf_set_dib_to_dev(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        if record.len() < 24 || u16_at(record, 6)? != 0 {
            return Err(INVALID);
        }
        let scan_count = usize::from(u16_at(record, 8)?);
        let start_scan = u16_at(record, 10)?;
        let dib_bytes = record.get(24..).ok_or(INVALID)?;
        let dib = wmf_set_dib_bytes(dib_bytes)?;
        let y_dib = i16_at(record, 12)?;
        let x_dib = usize::try_from(i16_at(record, 14)?).map_err(|_| INVALID)?;
        let height = usize::from(u16_at(record, 16)?);
        let width = usize::from(u16_at(record, 18)?);
        if start_scan != 0
            || scan_count != height
            || y_dib != 0
            || height == 0
            || height > dib.height
            || width == 0
            || x_dib + width > dib.width
        {
            return Err(INVALID);
        }
        objects.charge(dib.pixels)
    }

    fn wmf_dib_pattern_brush(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        if record.len() < 50 {
            return Err(INVALID);
        }
        let style = u32_at(record, 6)?;
        let dib = record.get(10..).ok_or(INVALID)?;
        let bits_per_pixel = match style {
            3 => 1,
            5 => u16_at(dib, 14)?,
            _ => return Err(INVALID),
        };
        let layout = pattern_dib_layout(dib, bits_per_pixel, style == 5)?;
        let palette_bytes = layout.palette_entries.checked_mul(4).ok_or(INVALID)?;
        let bits_offset = 40usize.checked_add(palette_bytes).ok_or(INVALID)?;
        if dib.len() != bits_offset.checked_add(layout.pixel_bytes).ok_or(INVALID)? {
            return Err(INVALID);
        }
        for entry in 0..layout.palette_entries {
            color(u32_at(dib, 40 + entry * 4)?)?;
        }
        objects.create_next(Object::Brush)?;
        objects.charge(layout.pixels)
    }

    fn wmf_create_pattern_brush(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        // Windows GDI and GDI+ start the pattern at byte 42, four bytes
        // after the offset described by MS-WMF.
        const PATTERN_OFFSET: usize = 42;
        if record.len() < PATTERN_OFFSET
            || i16_at(record, 6)? != 0
            || record[14] != 1
            || record[15] != 1
        {
            return Err(INVALID);
        }
        let width = i16_at(record, 8)?;
        let height = i16_at(record, 10)?;
        let width_bytes = i16_at(record, 12)?;
        if width <= 0 || height <= 0 || width_bytes <= 0 || width_bytes % 2 != 0 {
            return Err(INVALID);
        }
        let width = width as usize;
        let height = height as usize;
        let width_bytes = width_bytes as usize;
        dimensions(width as i64, height as i64)?;
        let pixels = width.checked_mul(height).ok_or(INVALID)?;
        if pixels > MAX_POINTS || width_bytes < width.div_ceil(16) * 2 {
            return Err(INVALID);
        }
        let pattern_bytes = width_bytes.checked_mul(height).ok_or(INVALID)?;
        exact(
            record,
            PATTERN_OFFSET.checked_add(pattern_bytes).ok_or(INVALID)?,
        )?;
        objects.create_next(Object::Brush)?;
        objects.charge(pixels)
    }

    fn ansi_text(bytes: &[u8]) -> Result<(), &'static str> {
        if bytes.iter().any(|byte| *byte < 0x20 || *byte == 0x7f) {
            return Err(INVALID);
        }
        Ok(())
    }

    fn small_unicode_text(bytes: &[u8]) -> Result<(), &'static str> {
        if bytes
            .iter()
            .any(|byte| *byte < 0x20 || (0x7f..=0x9f).contains(byte))
        {
            return Err(INVALID);
        }
        Ok(())
    }

    fn utf16_text(bytes: &[u8]) -> Result<(), &'static str> {
        if !bytes.len().is_multiple_of(2) {
            return Err(INVALID);
        }
        let units = bytes
            .chunks_exact(2)
            .map(|unit| u16::from_le_bytes([unit[0], unit[1]]));
        for decoded in char::decode_utf16(units) {
            if decoded.map_err(|_| INVALID)?.is_control() {
                return Err(INVALID);
            }
        }
        Ok(())
    }

    fn utf16_field(bytes: &[u8], offset: usize, units: usize) -> Result<(), &'static str> {
        let end = offset
            .checked_add(units.checked_mul(2).ok_or(INVALID)?)
            .ok_or(INVALID)?;
        let field = bytes.get(offset..end).ok_or(INVALID)?;
        let terminator = field
            .chunks_exact(2)
            .position(|unit| unit == [0, 0])
            .ok_or(INVALID)?;
        if field[(terminator + 1) * 2..].iter().any(|byte| *byte != 0) {
            return Err(INVALID);
        }
        utf16_text(&field[..terminator * 2])
    }

    fn wmf_font(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        if record.len() != 56 {
            return Err(INVALID);
        }
        let height = i16_at(record, 6)?;
        let width = i16_at(record, 8)?;
        let escapement = i16_at(record, 10)?;
        let orientation = i16_at(record, 12)?;
        let weight = i16_at(record, 14)?;
        let clip_precision = record[21];
        let quality = record[22];
        if i32::from(height).unsigned_abs() > 4096
            || !(0..=4096).contains(&width)
            || !(-MAX_WMF_FONT_ROTATION_TENTHS..=MAX_WMF_FONT_ROTATION_TENTHS)
                .contains(&i32::from(escapement))
            || !(-MAX_WMF_FONT_ROTATION_TENTHS..=MAX_WMF_FONT_ROTATION_TENTHS)
                .contains(&i32::from(orientation))
            || !(0..=1000).contains(&weight)
            || record[16..19].iter().any(|flag| *flag > 1)
            || record[20] > 9
            || clip_precision & 0x0f > 3
            || clip_precision & 0xc0 == 0xc0
            || quality > 5
        {
            return Err(INVALID);
        }
        let face = &record[24..56];
        let end = face.iter().position(|byte| *byte == 0).ok_or(INVALID)?;
        if face[end + 1..].iter().any(|byte| *byte != 0) {
            return Err(INVALID);
        }
        ansi_text(&face[..end])?;
        objects.create_next(Object::Font)?;
        objects.charge(8)
    }

    fn text_work(count: usize, objects: &mut Objects) -> Result<(), &'static str> {
        if count == 0 || count > 4096 {
            return Err(INVALID);
        }
        objects.charge(
            8usize
                .checked_add(count.checked_mul(4).ok_or(INVALID)?)
                .ok_or(INVALID)?,
        )
    }

    fn wmf_text_work(count: u16, objects: &mut Objects) -> Result<(), &'static str> {
        text_work(usize::from(count), objects)
    }

    fn wmf_text_out(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        if record.len() < 16 {
            return Err(INVALID);
        }
        let count = u16_at(record, 6)?;
        let text_end = 8usize.checked_add(usize::from(count)).ok_or(INVALID)?;
        let coordinates = text_end.checked_add(1).ok_or(INVALID)? & !1;
        exact(record, coordinates.checked_add(4).ok_or(INVALID)?)?;
        ansi_text(&record[8..text_end])?;
        wmf_text_work(count, objects)
    }

    fn wmf_ext_text_out(record: &[u8], objects: &mut Objects) -> Result<(), &'static str> {
        if record.len() < 14 {
            return Err(INVALID);
        }
        let count = u16_at(record, 10)?;
        let options = u16_at(record, 12)?;
        if options & !0x0006 != 0 {
            return Err(INVALID);
        }
        let text_start = if options & 0x0006 == 0 { 14 } else { 22 };
        if record.len() < text_start {
            return Err(INVALID);
        }
        if text_start == 22 {
            let left = i16_at(record, 14)?;
            let top = i16_at(record, 16)?;
            let right = i16_at(record, 18)?;
            let bottom = i16_at(record, 20)?;
            if left >= right || top >= bottom {
                return Err(INVALID);
            }
        }
        let text_end = text_start.checked_add(usize::from(count)).ok_or(INVALID)?;
        let aligned = text_end.checked_add(1).ok_or(INVALID)? & !1;
        let dx_end = aligned.checked_add(usize::from(count) * 2).ok_or(INVALID)?;
        let has_dx = record.len() == dx_end;
        if !has_dx {
            exact(record, aligned)?;
        }
        let text = record.get(text_start..text_end).ok_or(INVALID)?;
        ansi_text(text)?;
        if has_dx {
            // Every signed 16-bit advance is valid; read each slot so the
            // count and alignment stay explicit before GDI+ playback.
            for offset in (aligned..dx_end).step_by(2) {
                i16_at(record, offset)?;
            }
        }
        wmf_text_work(count, objects)
    }

    fn wmf_region_rectangles(record: &[u8]) -> Result<usize, &'static str> {
        if record.len() < 28 {
            return Err(INVALID);
        }
        let region = &record[6..];
        if u16_at(region, 2)? != 6 {
            return Err(INVALID);
        }
        let region_size = usize::from(u16_at(region, 8)?);
        if region_size != record.len().checked_sub(4).ok_or(INVALID)?
            || region_size > i16::MAX as usize
        {
            return Err(INVALID);
        }
        let scan_count = usize::from(u16_at(region, 10)?);
        let max_scan = usize::from(u16_at(region, 12)?);
        if scan_count == 0
            || scan_count > MAX_REGION_RECTS
            || max_scan < 2
            || !max_scan.is_multiple_of(2)
            || max_scan > MAX_REGION_RECTS * 2
        {
            return Err(INVALID);
        }
        let bounds = [
            i16_at(region, 14)?,
            i16_at(region, 16)?,
            i16_at(region, 18)?,
            i16_at(region, 20)?,
        ];
        if bounds[0] >= bounds[2] || bounds[1] >= bounds[3] {
            return Err(INVALID);
        }
        let mut offset = 22usize;
        let mut rectangles = 0usize;
        let mut observed_max = 0usize;
        for _ in 0..scan_count {
            let count = usize::from(u16_at(region, offset)?);
            let top = i16_at(region, offset + 2)?;
            let bottom = i16_at(region, offset + 4)?;
            if count < 2
                || !count.is_multiple_of(2)
                || count > max_scan
                || top >= bottom
                || top < bounds[1]
                || bottom > bounds[3]
            {
                return Err(INVALID);
            }
            let scanlines = offset.checked_add(6).ok_or(INVALID)?;
            let delimiter = scanlines
                .checked_add(count.checked_mul(2).ok_or(INVALID)?)
                .ok_or(INVALID)?;
            if usize::from(u16_at(region, delimiter)?) != count {
                return Err(INVALID);
            }
            let mut previous_right = None;
            for pair in 0..count / 2 {
                let left = i16_at(region, scanlines + pair * 4)?;
                let right = i16_at(region, scanlines + pair * 4 + 2)?;
                if left >= right
                    || left < bounds[0]
                    || right > bounds[2]
                    || previous_right.is_some_and(|previous| previous > left)
                {
                    return Err(INVALID);
                }
                previous_right = Some(right);
            }
            rectangles = rectangles.checked_add(count / 2).ok_or(INVALID)?;
            if rectangles > MAX_REGION_RECTS {
                return Err(INVALID);
            }
            observed_max = observed_max.max(count);
            offset = delimiter.checked_add(2).ok_or(INVALID)?;
        }
        if offset != region.len() || observed_max != max_scan {
            return Err(INVALID);
        }
        Ok(rectangles)
    }

    fn polydraw_work(types: &[u8]) -> Result<usize, &'static str> {
        if types.is_empty() {
            return Err(INVALID);
        }
        let mut work = 0usize;
        let mut index = 0usize;
        while index < types.len() {
            let amount = match types[index] {
                2 | 3 | 6 => {
                    index += 1;
                    2
                }
                4 | 5 => {
                    if index + 2 >= types.len()
                        || types[index] != 4
                        || types[index + 1] != 4
                        || !matches!(types[index + 2], 4 | 5)
                    {
                        return Err(INVALID);
                    }
                    index += 3;
                    96
                }
                _ => return Err(INVALID),
            };
            work = work.checked_add(amount).ok_or(INVALID)?;
        }
        Ok(work)
    }

    fn angle_arc_work(sweep: f32) -> Result<usize, &'static str> {
        if !sweep.is_finite() || sweep.abs() > MAX_ARC_DEGREES {
            return Err(INVALID);
        }
        let turns = ((sweep.abs() / 360.0).ceil() as usize).max(1);
        turns.checked_mul(128).ok_or(INVALID)
    }

    fn f32_at(bytes: &[u8], offset: usize) -> Result<f32, &'static str> {
        Ok(f32::from_bits(u32_at(bytes, offset)?))
    }

    fn validated_transform(values: [f64; 6]) -> Result<Transform, &'static str> {
        if values.iter().any(|value| !value.is_finite())
            || values[..4]
                .iter()
                .any(|value| value.abs() > f64::from(MAX_TRANSFORM_LINEAR))
            || values[4..]
                .iter()
                .any(|value| value.abs() > f64::from(MAX_TRANSFORM_TRANSLATION))
        {
            return Err(INVALID);
        }
        let determinant = values[0] * values[3] - values[1] * values[2];
        if !determinant.is_finite() || determinant.abs() < MIN_TRANSFORM_DETERMINANT {
            return Err(INVALID);
        }
        let transform = Transform([
            values[0] as f32,
            values[1] as f32,
            values[2] as f32,
            values[3] as f32,
            values[4] as f32,
            values[5] as f32,
        ]);
        let rounded = transform.0.map(f64::from);
        if rounded.iter().any(|value| !value.is_finite())
            || rounded[..4]
                .iter()
                .any(|value| value.abs() > f64::from(MAX_TRANSFORM_LINEAR))
            || rounded[4..]
                .iter()
                .any(|value| value.abs() > f64::from(MAX_TRANSFORM_TRANSLATION))
        {
            return Err(INVALID);
        }
        let determinant = rounded[0] * rounded[3] - rounded[1] * rounded[2];
        if !determinant.is_finite() || determinant.abs() < MIN_TRANSFORM_DETERMINANT {
            return Err(INVALID);
        }
        Ok(transform)
    }

    fn transform(bytes: &[u8], offset: usize) -> Result<Transform, &'static str> {
        validated_transform([
            f64::from(f32_at(bytes, offset)?),
            f64::from(f32_at(bytes, offset + 4)?),
            f64::from(f32_at(bytes, offset + 8)?),
            f64::from(f32_at(bytes, offset + 12)?),
            f64::from(f32_at(bytes, offset + 16)?),
            f64::from(f32_at(bytes, offset + 20)?),
        ])
    }

    fn compose_transforms(left: Transform, right: Transform) -> Result<Transform, &'static str> {
        let left = left.0.map(f64::from);
        let right = right.0.map(f64::from);
        validated_transform([
            left[0] * right[0] + left[1] * right[2],
            left[0] * right[1] + left[1] * right[3],
            left[2] * right[0] + left[3] * right[2],
            left[2] * right[1] + left[3] * right[3],
            left[4] * right[0] + left[5] * right[2] + right[4],
            left[4] * right[1] + left[5] * right[3] + right[5],
        ])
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
            if objects.path.state == PathState::Open
                && !matches!(
                    kind,
                    2..=6
                        | 7..=8
                        | 27
                        | 41
                        | 42..=44
                        | 45..=47
                        | 54
                        | 55
                        | 56
                        | 59..=61
                        | 68
                        | 85..=89
                        | 90..=91
                        | 92
                )
            {
                return Err(INVALID);
            }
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
                13 => {
                    exact(record, 16)?;
                    pair(record, 8, false, false)?;
                }
                22 => {
                    exact(record, 12)?;
                    text_alignment(u32_at(record, 8)?)?;
                }
                24 => {
                    exact(record, 12)?;
                    color(u32_at(record, 8)?)?;
                }
                16 => {
                    exact(record, 12)?;
                    if !matches!(u32_at(record, 8)?, 0 | 1) {
                        return Err(INVALID);
                    }
                }
                21 => {
                    exact(record, 12)?;
                    let mode = u32_at(record, 8)?;
                    if !(1..=4).contains(&mode) {
                        return Err(INVALID);
                    }
                    objects.state.stretch_mode = mode;
                }
                23 => {
                    exact(record, 32)?;
                    objects.state.color_adjustment_non_neutral = color_adjustment(record)?;
                }
                58 => {
                    exact(record, 12)?;
                    let limit = u32_at(record, 8)?;
                    if limit > MAX_EMF_MITER_LIMIT {
                        return Err(INVALID);
                    }
                }
                35 => {
                    exact(record, 32)?;
                    let transform = transform(record, 8)?;
                    objects.set_transform(transform);
                }
                36 => {
                    exact(record, 36)?;
                    let mode = u32_at(record, 32)?;
                    let transform = if mode == 1 {
                        Transform::IDENTITY
                    } else {
                        transform(record, 8)?
                    };
                    objects.modify_transform(transform, mode)?;
                }
                15 => {
                    exact(record, 20)?;
                    pair(record, 8, false, false)?;
                    color(u32_at(record, 16)?)?;
                    objects.geometry_charge(1)?;
                }
                28 => {
                    exact(record, 8)?;
                    objects.modify_clip()?;
                }
                29 | 30 => {
                    exact(record, 24)?;
                    rectangle(record, 8)?;
                    objects.modify_clip()?;
                }
                75 => {
                    if record.len() < 16 {
                        return Err(INVALID);
                    }
                    let size = u32_at(record, 8)? as usize;
                    let mode = u32_at(record, 12)?;
                    if !(1..=5).contains(&mode)
                        || 16usize.checked_add(size).ok_or(INVALID)? != record.len()
                    {
                        return Err(INVALID);
                    }
                    if size == 0 {
                        if mode != 5 {
                            return Err(INVALID);
                        }
                        objects.modify_clip()?;
                    } else {
                        let rectangles = region_rectangles(&record[16..])?;
                        objects.charge(
                            128usize
                                .checked_add(rectangles.checked_mul(4).ok_or(INVALID)?)
                                .ok_or(INVALID)?,
                        )?;
                    }
                }
                70 => {
                    emf_comment(record)?;
                }
                105 | 106 => {
                    emf_escape(record)?;
                }
                110 => {
                    emf_named_escape(record)?;
                }
                59 => {
                    exact(record, 8)?;
                    objects.begin_path()?;
                }
                60 => {
                    exact(record, 8)?;
                    objects.end_path()?;
                }
                61 => {
                    exact(record, 8)?;
                    objects.close_figure()?;
                }
                62..=64 => {
                    exact(record, 24)?;
                    rectangle(record, 8)?;
                    objects.paint_path(matches!(kind, 63 | 64), matches!(kind, 62 | 63))?;
                }
                65 => {
                    exact(record, 8)?;
                    objects.flatten_path()?;
                }
                66 => {
                    exact(record, 8)?;
                    objects.widen_path()?;
                }
                67 => {
                    exact(record, 12)?;
                    if !(1..=5).contains(&u32_at(record, 8)?) {
                        return Err(INVALID);
                    }
                    objects.select_clip_path()?;
                }
                68 => {
                    exact(record, 8)?;
                    objects.abort_path();
                }
                118 => {
                    let work = emf_gradient_fill_work(record)?;
                    objects.charge(work)?;
                }
                99 => emf_color_space(record, false, &mut objects)?,
                100 => {
                    exact(record, 12)?;
                    objects.select_color_space(u32_at(record, 8)? as usize)?;
                }
                101 => {
                    exact(record, 12)?;
                    objects.delete_color_space(u32_at(record, 8)? as usize)?;
                }
                122 => emf_color_space(record, true, &mut objects)?,
                120 => {
                    exact(record, 16)?;
                    if !(-MAX_COORDINATE..=MAX_COORDINATE).contains(&i32_at(record, 8)?)
                        || !(0..=MAX_COORDINATE).contains(&i32_at(record, 12)?)
                    {
                        return Err(INVALID);
                    }
                }
                115 => {
                    exact(record, 12)?;
                    if u32_at(record, 8)? != 0 {
                        return Err(INVALID);
                    }
                }
                98 => {
                    exact(record, 12)?;
                    if !(1..=4).contains(&u32_at(record, 8)?) {
                        return Err(INVALID);
                    }
                }
                109 => {
                    exact(record, 16)?;
                }
                119 => {
                    if record.len() < 20 {
                        return Err(INVALID);
                    }
                    let count = u32_at(record, 8)? as usize;
                    if count > 64
                        || 20usize
                            .checked_add(count.checked_mul(8).ok_or(INVALID)?)
                            .ok_or(INVALID)?
                            != record.len()
                    {
                        return Err(INVALID);
                    }
                }
                76 => {
                    if objects.state.color_adjustment_non_neutral {
                        return Err(INVALID);
                    }
                    if record.len() < 140 {
                        return Err(INVALID);
                    }
                    rectangle(record, 8)?;
                    coordinate(i32_at(record, 24)?)?;
                    coordinate(i32_at(record, 28)?)?;
                    let off_bmi = u32_at(record, 84)? as usize;
                    let cb_bmi = u32_at(record, 88)? as usize;
                    let off_bits = u32_at(record, 92)? as usize;
                    if u32_at(record, 40)? != SRCCOPY
                        || i32_at(record, 48)? != 0
                        || u32_at(record, 52)? != 0x3f80_0000
                        || u32_at(record, 56)? != 0
                        || u32_at(record, 60)? != 0
                        || u32_at(record, 64)? != 0x3f80_0000
                        || u32_at(record, 68)? != 0
                        || u32_at(record, 72)? != 0
                        || u32_at(record, 80)? != 0
                        || off_bmi != 100
                        || cb_bmi < 40
                        || off_bits != off_bmi.checked_add(cb_bmi).ok_or(INVALID)?
                    {
                        return Err(INVALID);
                    }
                    color(u32_at(record, 76)?)?;
                    let header = record.get(off_bmi..off_bits).ok_or(INVALID)?;
                    let layout = emf_dib_transfer_layout(header, u16_at(header, 14)?)?;
                    let palette_bytes = layout.palette_entries.checked_mul(4).ok_or(INVALID)?;
                    if cb_bmi != 40usize.checked_add(palette_bytes).ok_or(INVALID)? {
                        return Err(INVALID);
                    }
                    for entry in 0..layout.palette_entries {
                        color(u32_at(header, 40 + entry * 4)?)?;
                    }
                    // GDI and GDI+ disagree on vertical EMR_BITBLT cropping,
                    // so only horizontal source cropping at full height is admitted.
                    let source_x = i64::from(i32_at(record, 44)?);
                    let width = i32_at(record, 32)?;
                    let height = i32_at(record, 36)?;
                    if source_x < 0
                        || width <= 0
                        || height <= 0
                        || height as usize != layout.height
                        || source_x + i64::from(width) > layout.width as i64
                        || u32_at(record, 96)? as usize != layout.pixel_bytes
                    {
                        return Err(INVALID);
                    }
                    exact(
                        record,
                        off_bits.checked_add(layout.pixel_bytes).ok_or(INVALID)?,
                    )?;
                    objects.charge(layout.pixels)?;
                }
                77 => {
                    if objects.state.color_adjustment_non_neutral
                        && objects.state.stretch_mode != EMF_HALFTONE_STRETCH_MODE
                    {
                        return Err(INVALID);
                    }
                    if record.len() < 148 {
                        return Err(INVALID);
                    }
                    rectangle(record, 8)?;
                    coordinate(i32_at(record, 24)?)?;
                    coordinate(i32_at(record, 28)?)?;
                    let off_bmi = u32_at(record, 84)? as usize;
                    let cb_bmi = u32_at(record, 88)? as usize;
                    let off_bits = u32_at(record, 92)? as usize;
                    if u32_at(record, 40)? != SRCCOPY
                        || u32_at(record, 52)? != 0x3f80_0000
                        || u32_at(record, 56)? != 0
                        || u32_at(record, 60)? != 0
                        || u32_at(record, 64)? != 0x3f80_0000
                        || u32_at(record, 68)? != 0
                        || u32_at(record, 72)? != 0
                        || u32_at(record, 80)? != 0
                        || off_bmi != 108
                        || cb_bmi < 40
                        || off_bits != off_bmi.checked_add(cb_bmi).ok_or(INVALID)?
                    {
                        return Err(INVALID);
                    }
                    color(u32_at(record, 76)?)?;
                    let header = record.get(off_bmi..off_bits).ok_or(INVALID)?;
                    let layout = emf_dib_transfer_layout(header, u16_at(header, 14)?)?;
                    let palette_bytes = layout.palette_entries.checked_mul(4).ok_or(INVALID)?;
                    if cb_bmi != 40usize.checked_add(palette_bytes).ok_or(INVALID)? {
                        return Err(INVALID);
                    }
                    for entry in 0..layout.palette_entries {
                        color(u32_at(header, 40 + entry * 4)?)?;
                    }
                    // Both paths measure ySrc from the top for bottom-up DIBs.
                    // For top-down DIBs GDI measures ySrc from the top while
                    // GDI+ measures it from the bottom, so only vertically
                    // centered bands agree. Opposite destination signs agree
                    // for mirroring; scaling and unequal magnitudes refuse.
                    let source_x = i64::from(i32_at(record, 44)?);
                    let source_y = i64::from(i32_at(record, 48)?);
                    let source_width = i64::from(i32_at(record, 100)?);
                    let source_height = i64::from(i32_at(record, 104)?);
                    let destination_width = i64::from(i32_at(record, 32)?);
                    let destination_height = i64::from(i32_at(record, 36)?);
                    let top_down = i32_at(record, 116)? < 0;
                    if source_x < 0
                        || source_y < 0
                        || source_width <= 0
                        || source_height <= 0
                        || source_x + source_width > layout.width as i64
                        || source_y + source_height > layout.height as i64
                        || (destination_width != source_width && destination_width != -source_width)
                        || (destination_height != source_height
                            && destination_height != -source_height)
                        || (top_down && 2 * source_y + source_height != layout.height as i64)
                        || u32_at(record, 96)? as usize != layout.pixel_bytes
                    {
                        return Err(INVALID);
                    }
                    exact(
                        record,
                        off_bits.checked_add(layout.pixel_bytes).ok_or(INVALID)?,
                    )?;
                    objects.charge(layout.pixels)?;
                }
                80 => {
                    if record.len() < 116 {
                        return Err(INVALID);
                    }
                    rectangle(record, 8)?;
                    coordinate(i32_at(record, 24)?)?;
                    coordinate(i32_at(record, 28)?)?;
                    let off_bmi = u32_at(record, 48)? as usize;
                    let cb_bmi = u32_at(record, 52)? as usize;
                    let off_bits = u32_at(record, 56)? as usize;
                    if i32_at(record, 36)? != 0
                        || off_bmi != 76
                        || cb_bmi < 40
                        || off_bits != off_bmi.checked_add(cb_bmi).ok_or(INVALID)?
                        || u32_at(record, 64)? != 0
                        || u32_at(record, 68)? != 0
                    {
                        return Err(INVALID);
                    }
                    let header = record.get(off_bmi..off_bits).ok_or(INVALID)?;
                    let layout = set_dib_transfer_layout(header, u16_at(header, 14)?)?;
                    let palette_bytes = layout.palette_entries.checked_mul(4).ok_or(INVALID)?;
                    if cb_bmi != 40usize.checked_add(palette_bytes).ok_or(INVALID)? {
                        return Err(INVALID);
                    }
                    for entry in 0..layout.palette_entries {
                        color(u32_at(header, 40 + entry * 4)?)?;
                    }
                    let source_x = i64::from(i32_at(record, 32)?);
                    let source_width = i32_at(record, 40)?;
                    let source_height = i32_at(record, 44)?;
                    if source_x < 0
                        || source_width <= 0
                        || source_height <= 0
                        || source_x + i64::from(source_width) > layout.width as i64
                        || source_height as usize > layout.height
                        || u32_at(record, 72)? as usize != source_height as usize
                        || u32_at(record, 60)? as usize != layout.pixel_bytes
                    {
                        return Err(INVALID);
                    }
                    exact(
                        record,
                        off_bits.checked_add(layout.pixel_bytes).ok_or(INVALID)?,
                    )?;
                    objects.charge(layout.pixels)?;
                }
                81 => {
                    if objects.state.color_adjustment_non_neutral
                        && objects.state.stretch_mode != EMF_HALFTONE_STRETCH_MODE
                    {
                        return Err(INVALID);
                    }
                    if record.len() < 120 {
                        return Err(INVALID);
                    }
                    rectangle(record, 8)?;
                    let destination_x = i32_at(record, 24)?;
                    let destination_y = i32_at(record, 28)?;
                    coordinate(destination_x)?;
                    coordinate(destination_y)?;
                    let off_bmi = u32_at(record, 48)? as usize;
                    let cb_bmi = u32_at(record, 52)? as usize;
                    let off_bits = u32_at(record, 56)? as usize;
                    if off_bmi != 80
                        || cb_bmi < 40
                        || off_bits != off_bmi.checked_add(cb_bmi).ok_or(INVALID)?
                        || u32_at(record, 64)? != 0
                        || u32_at(record, 68)? != SRCCOPY
                    {
                        return Err(INVALID);
                    }
                    let header = record.get(off_bmi..off_bits).ok_or(INVALID)?;
                    let layout = emf_dib_transfer_layout(header, u16_at(header, 14)?)?;
                    let palette_bytes = layout.palette_entries.checked_mul(4).ok_or(INVALID)?;
                    if cb_bmi != 40usize.checked_add(palette_bytes).ok_or(INVALID)? {
                        return Err(INVALID);
                    }
                    for entry in 0..layout.palette_entries {
                        color(u32_at(header, 40 + entry * 4)?)?;
                    }
                    // For bottom-up DIBs both paths measure ySrc from the bottom.
                    // For top-down DIBs GDI+ measures ySrc from the bottom while
                    // GDI treats ySrc == 0 as the topmost row; ySrc > 0 and
                    // full-height bands agree. Opposite destination signs agree
                    // for mirroring; scaling and unequal magnitudes refuse.
                    let source_x = i64::from(i32_at(record, 32)?);
                    let source_y = i64::from(i32_at(record, 36)?);
                    let source_width = i64::from(i32_at(record, 40)?);
                    let source_height = i64::from(i32_at(record, 44)?);
                    let destination_width = i64::from(i32_at(record, 72)?);
                    let destination_height = i64::from(i32_at(record, 76)?);
                    let top_down = i32_at(record, 88)? < 0;
                    if source_x < 0
                        || source_y < 0
                        || source_width <= 0
                        || source_height <= 0
                        || source_x + source_width > layout.width as i64
                        || source_y + source_height > layout.height as i64
                        || (destination_width != source_width && destination_width != -source_width)
                        || (destination_height != source_height
                            && destination_height != -source_height)
                        || (top_down && source_y == 0 && source_height != layout.height as i64)
                        || u32_at(record, 60)? as usize != layout.pixel_bytes
                    {
                        return Err(INVALID);
                    }
                    exact(
                        record,
                        off_bits.checked_add(layout.pixel_bytes).ok_or(INVALID)?,
                    )?;
                    objects.charge(layout.pixels)?;
                }
                104 => {
                    emf_pixel_format(record)?;
                }
                114 => {
                    emf_alpha_blend(record, &mut objects)?;
                }
                EMR_TRANSPARENTBLT => {
                    emf_transparent_blt(record, &mut objects)?;
                }
                71..=74 => {
                    emf_region_work(record, kind, &mut objects)?;
                }
                48..=52 | 111 => {
                    emf_palette_record(record, kind, &mut objects)?;
                }
                53 => {
                    exact(record, 24)?;
                    pair(record, 8, false, false)?;
                    color(u32_at(record, 16)?)?;
                    if !matches!(u32_at(record, 20)?, 0 | 1) {
                        return Err(INVALID);
                    }
                    objects.charge(128)?;
                }
                6 | 89 => {
                    rectangle(record, 8)?;
                    let count = u32_at(record, 24)? as usize;
                    let point_size = if kind == 89 { 4 } else { 8 };
                    let length = 28usize
                        .checked_add(count.checked_mul(point_size).ok_or(INVALID)?)
                        .ok_or(INVALID)?;
                    exact(record, length)?;
                    if kind == 6 {
                        for point in (28..record.len()).step_by(8) {
                            pair(record, point, false, false)?;
                        }
                    }
                    objects.points_to(count)?;
                }
                45..=47 | 55 => {
                    exact(record, 40)?;
                    rectangle(record, 8)?;
                    for offset in [24, 32] {
                        pair(record, offset, false, false)?;
                    }
                    objects.curves(4)?;
                }
                57 => {
                    exact(record, 12)?;
                    if !matches!(u32_at(record, 8)?, 1 | 2) {
                        return Err(INVALID);
                    }
                }
                7 | 8 | 90 | 91 => {
                    rectangle(record, 8)?;
                    let groups = u32_at(record, 24)? as usize;
                    let count = u32_at(record, 28)? as usize;
                    if groups == 0 || groups > MAX_POINTS / 2 || count > MAX_POINTS {
                        return Err(INVALID);
                    }
                    let point_size = if kind >= 90 { 4 } else { 8 };
                    let counts_end = 32usize
                        .checked_add(groups.checked_mul(4).ok_or(INVALID)?)
                        .ok_or(INVALID)?;
                    let length = counts_end
                        .checked_add(count.checked_mul(point_size).ok_or(INVALID)?)
                        .ok_or(INVALID)?;
                    exact(record, length)?;
                    let minimum = if matches!(kind, 8 | 91) { 3 } else { 2 };
                    let mut total = 0usize;
                    for index in 0..groups {
                        let amount = u32_at(record, 32 + index * 4)? as usize;
                        if amount < minimum {
                            return Err(INVALID);
                        }
                        total = total.checked_add(amount).ok_or(INVALID)?;
                    }
                    if total != count {
                        return Err(INVALID);
                    }
                    if point_size == 8 {
                        for point in (counts_end..record.len()).step_by(8) {
                            pair(record, point, false, false)?;
                        }
                    }
                    objects.points(count)?;
                }
                41 => {
                    exact(record, 28)?;
                    pair(record, 8, false, false)?;
                    if !(1..=4096).contains(&u32_at(record, 16)?) {
                        return Err(INVALID);
                    }
                    let start = f32::from_bits(u32_at(record, 20)?);
                    let sweep = f32::from_bits(u32_at(record, 24)?);
                    if !start.is_finite()
                        || start.abs() > MAX_ARC_DEGREES
                        || !sweep.is_finite()
                        || sweep.abs() > MAX_ARC_DEGREES
                    {
                        return Err(INVALID);
                    }
                    objects.geometry_charge(angle_arc_work(sweep)?)?;
                }
                56 | 92 => {
                    rectangle(record, 8)?;
                    let count = u32_at(record, 24)? as usize;
                    let point_size = if kind == 92 { 4 } else { 8 };
                    let types_at = 28usize
                        .checked_add(count.checked_mul(point_size).ok_or(INVALID)?)
                        .ok_or(INVALID)?;
                    let body = types_at.checked_add(count).ok_or(INVALID)?;
                    let padded = body.checked_add(3).ok_or(INVALID)? & !3;
                    exact(record, padded)?;
                    if kind == 56 {
                        for point in (28..types_at).step_by(8) {
                            pair(record, point, false, false)?;
                        }
                    }
                    objects.geometry_charge(polydraw_work(&record[types_at..body])?)?;
                }
                9..=12 => {
                    exact(record, 16)?;
                    pair(record, 8, kind == 9 || kind == 11, kind == 11)?;
                }
                31 | 32 => {
                    exact(record, 24)?;
                    for offset in [8, 12, 16, 20] {
                        let value = i32_at(record, offset)?;
                        coordinate(value)?;
                        if value == 0 {
                            return Err(INVALID);
                        }
                    }
                }
                17..=20 | 25 => {
                    exact(record, 12)?;
                    let value = u32_at(record, 8)?;
                    if (kind == 17 && !(1..=8).contains(&value))
                        || (matches!(kind, 18 | 19) && !matches!(value, 1 | 2))
                        || (kind == 20 && !matches!(value, 1 | 4 | 11 | 13 | 16))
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
                    objects.no_current_path()?;
                    objects.save()?;
                }
                34 => {
                    exact(record, 12)?;
                    objects.no_current_path()?;
                    objects.restore(i32_at(record, 8)?)?;
                }
                37 => {
                    exact(record, 12)?;
                    objects.select(u32_at(record, 8)?, 0x8000_0000, true, true)?;
                }
                38 => {
                    exact(record, 28)?;
                    let width = i32_at(record, 16)?;
                    if u32_at(record, 12)? > 6
                        || !(0..=4096).contains(&width)
                        || i32_at(record, 20)? != 0
                    {
                        return Err(INVALID);
                    }
                    color(u32_at(record, 24)?)?;
                    let index = u32_at(record, 8)? as usize;
                    if index == 0 {
                        return Err(INVALID);
                    }
                    objects.create(index, Object::Pen { width })?;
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
                93 | 94 => {
                    emf_pattern_brush(record, kind, &mut objects)?;
                }
                95 => {
                    emf_ext_create_pen(record, &mut objects)?;
                }
                82 => {
                    emf_ext_create_font(record, &mut objects)?;
                }
                83 => {
                    emf_ext_text_out(record, &mut objects, EmfTextEncoding::Ansi)?;
                }
                84 => {
                    emf_ext_text_out(record, &mut objects, EmfTextEncoding::Unicode)?;
                }
                96 => {
                    emf_poly_text_out(record, &mut objects, EmfTextEncoding::Ansi)?;
                }
                97 => {
                    emf_poly_text_out(record, &mut objects, EmfTextEncoding::Unicode)?;
                }
                108 => {
                    emf_small_text_out(record, &mut objects)?;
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
                return finish(format, &objects, pixels);
            }
            match kind {
                0x0103 | 0x0102 | 0x0104 | 0x0106 => {
                    exact(record, 8)?;
                    let value = u16_at(record, 6)?;
                    if (kind == 0x0103 && !(1..=8).contains(&value))
                        || (matches!(kind, 0x0102 | 0x0106) && !matches!(value, 1 | 2))
                        || (kind == 0x0104 && !matches!(value, 1 | 4 | 11 | 13 | 16))
                    {
                        return Err(INVALID);
                    }
                }
                WMF_SETRELABS => {
                    exact(record, 6)?;
                }
                WMF_ESCAPE => {
                    wmf_escape(record)?;
                }
                0x0201 => {
                    exact(record, 10)?;
                    color(u32_at(record, 6)?)?;
                }
                0x0107 => {
                    exact(record, 8)?;
                    if !(1..=4).contains(&u16_at(record, 6)?) {
                        return Err(INVALID);
                    }
                }
                0x0108 => {
                    exact(record, 8)?;
                }
                0x012e => {
                    exact(record, 8)?;
                    text_alignment(u32::from(u16_at(record, 6)?))?;
                }
                0x0149 => {
                    exact(record, 10)?;
                    if u16_at(record, 6)? != 0 {
                        return Err(INVALID);
                    }
                }
                0x0209 => {
                    exact(record, 10)?;
                    color(u32_at(record, 6)?)?;
                }
                0x020a => {
                    exact(record, 10)?;
                }
                0x0231 => {
                    exact(record, 10)?;
                    if !matches!(u32_at(record, 6)?, 0 | 1) {
                        return Err(INVALID);
                    }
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
                0x0410 | 0x0412 => {
                    if !matches!(format, Kind::Wmf { .. }) {
                        return Err(INVALID);
                    }
                    exact(record, 14)?;
                    for at in [6, 8, 10, 12] {
                        if i16_at(record, at)? == 0 {
                            return Err(INVALID);
                        }
                    }
                }
                0x020f | 0x0211 => {
                    if !matches!(format, Kind::Wmf { .. }) {
                        return Err(INVALID);
                    }
                    exact(record, 10)?;
                }
                0x001e => {
                    exact(record, 6)?;
                    objects.save()?;
                }
                0x0127 => {
                    exact(record, 8)?;
                    objects.restore(i32::from(i16_at(record, 6)?))?;
                }
                0x012d => {
                    exact(record, 8)?;
                    objects.select(u32::from(u16_at(record, 6)?), 0x8000, true, false)?;
                }
                0x012a | 0x012b => {
                    exact(record, 8)?;
                    objects.check_region(u16_at(record, 6)? as usize)?;
                    objects.charge(128)?;
                }
                0x012c => {
                    exact(record, 8)?;
                    objects.check_clip_region(u16_at(record, 6)? as usize)?;
                    objects.charge(128)?;
                }
                0x01f0 => {
                    exact(record, 8)?;
                    objects.delete(u16_at(record, 6)? as usize)?;
                }
                0x0228 => {
                    exact(record, 10)?;
                    objects.check_region(u16_at(record, 6)? as usize)?;
                    objects.check_brush(u32::from(u16_at(record, 8)?), 0x8000)?;
                    objects.charge(128)?;
                }
                0x02fa => {
                    exact(record, 16)?;
                    let width = i16_at(record, 8)?;
                    if u16_at(record, 6)? > 6
                        || !(0..=4096).contains(&width)
                        || i16_at(record, 10)? != 0
                    {
                        return Err(INVALID);
                    }
                    color(u32_at(record, 12)?)?;
                    objects.create_next(Object::Pen {
                        width: i32::from(width),
                    })?;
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
                WMF_CREATEFONTINDIRECT => {
                    wmf_font(record, &mut objects)?;
                }
                WMF_CREATEPALETTE | WMF_SETPALENTRIES | WMF_ANIMATEPALETTE | WMF_SELECTPALETTE
                | WMF_RESIZEPALETTE | WMF_REALIZEPALETTE => {
                    wmf_palette_record(record, kind, &mut objects)?;
                }
                0x0429 => {
                    exact(record, 14)?;
                    objects.check_region(u16_at(record, 6)? as usize)?;
                    objects.check_brush(u32::from(u16_at(record, 8)?), 0x8000)?;
                    for at in [10, 12] {
                        if !(1..=4096).contains(&i16_at(record, at)?) {
                            return Err(INVALID);
                        }
                    }
                    objects.charge(128)?;
                }
                0x06ff => {
                    let rectangles = wmf_region_rectangles(record)?;
                    objects.create_next(Object::Region)?;
                    objects.charge(
                        128usize
                            .checked_add(rectangles.checked_mul(4).ok_or(INVALID)?)
                            .ok_or(INVALID)?,
                    )?;
                }
                0x0418 | 0x041b => {
                    exact(record, 14)?;
                    objects.points(4)?;
                }
                0x0415 | 0x0416 => {
                    exact(record, 14)?;
                    objects.modify_clip()?;
                }
                0x0220 => {
                    exact(record, 10)?;
                    objects.modify_clip()?;
                }
                0x0419 => {
                    exact(record, 14)?;
                    color(u32_at(record, 6)?)?;
                    objects.charge(128)?;
                }
                0x041f => {
                    exact(record, 14)?;
                    color(u32_at(record, 6)?)?;
                    objects.geometry_charge(1)?;
                }
                0x0548 => {
                    exact(record, 16)?;
                    if !matches!(u16_at(record, 6)?, 0 | 1) {
                        return Err(INVALID);
                    }
                    color(u32_at(record, 8)?)?;
                    objects.charge(128)?;
                }
                0x061d => {
                    exact(record, 18)?;
                    // Admit only deterministic copies and constant writes.
                    // Pattern inversions and other raster operations have
                    // device- or surface-dependent results on the private
                    // transparent ARGB canvas.
                    match u32_at(record, 6)? {
                        0x00f0_0021 | 0x0000_0042 | 0x00ff_0062 => {}
                        _ => return Err(INVALID),
                    }
                    for at in [10, 12] {
                        if !(1..=4096).contains(&i16_at(record, at)?) {
                            return Err(INVALID);
                        }
                    }
                    objects.points(4)?;
                }
                WMF_DIBBITBLT => {
                    if record.len() == 24 {
                        wmf_constant_blt(record, 24, [16, 18], &mut objects)?;
                    } else if u32_at(record, 6)? == SRCCOPY {
                        let source_y = i64::from(i16_at(record, 10)?);
                        let source_x = i64::from(i16_at(record, 12)?);
                        let height = i64::from(i16_at(record, 14)?);
                        let width = i64::from(i16_at(record, 16)?);
                        let dib = wmf_dib(record, 22)?;
                        if source_x < 0
                            || source_y < 0
                            || height <= 0
                            || width <= 0
                            || source_x + width > dib.width as i64
                            || source_y + height > dib.height as i64
                        {
                            return Err(INVALID);
                        }
                        objects.charge(dib.pixels)?;
                    } else {
                        return Err(INVALID);
                    }
                }
                WMF_DIBSTRETCHBLT => {
                    if record.len() == 28 {
                        wmf_constant_blt(record, 28, [20, 22], &mut objects)?;
                    } else {
                        wmf_dib_stretch_blt(record, &mut objects)?;
                    }
                }
                WMF_BITBLT => {
                    wmf_constant_blt(record, 24, [16, 18], &mut objects)?;
                }
                WMF_STRETCHBLT => {
                    wmf_constant_blt(record, 28, [20, 22], &mut objects)?;
                }
                WMF_SETDIBTODEV => {
                    wmf_set_dib_to_dev(record, &mut objects)?;
                }
                WMF_TEXTOUT => {
                    wmf_text_out(record, &mut objects)?;
                }
                WMF_EXTTEXTOUT => {
                    wmf_ext_text_out(record, &mut objects)?;
                }
                WMF_STRETCHDIB => {
                    if u32_at(record, 6)? != SRCCOPY || u16_at(record, 10)? != 0 {
                        return Err(INVALID);
                    }
                    let source_height = i64::from(i16_at(record, 12)?);
                    let source_width = i64::from(i16_at(record, 14)?);
                    let source_y = i64::from(i16_at(record, 16)?);
                    let source_x = i64::from(i16_at(record, 18)?);
                    let destination_height = i64::from(i16_at(record, 20)?);
                    let destination_width = i64::from(i16_at(record, 22)?);
                    let dib = wmf_dib(record, 28)?;
                    if source_x < 0
                        || source_y < 0
                        || source_height <= 0
                        || source_width <= 0
                        || (destination_width != source_width && destination_width != -source_width)
                        || (destination_height != source_height
                            && destination_height != -source_height)
                        || source_x + source_width > dib.width as i64
                        || source_y + source_height > dib.height as i64
                    {
                        return Err(INVALID);
                    }
                    objects.charge(dib.pixels)?;
                }
                0x0817 | 0x081a | 0x0830 => {
                    exact(record, 22)?;
                    objects.curves(4)?;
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
                0x0538 => {
                    let count = wmf_polypolygon_points(record)?;
                    objects.points(count)?;
                }
                WMF_DIBCREATEPATTERNBRUSH => {
                    wmf_dib_pattern_brush(record, &mut objects)?;
                }
                WMF_CREATEPATTERNBRUSH => {
                    wmf_create_pattern_brush(record, &mut objects)?;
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
                    let index = saved_state_index(saved.len(), i32::from(i16_at(record, 6)?))?;
                    mapping = saved[index];
                    saved.truncate(index);
                }
                0x012a | 0x012b | 0x0213 | 0x0214 | 0x0228 | 0x0418 | 0x0419 | 0x041b | 0x0429
                | 0x0324 | 0x0325 | 0x0538 | 0x061c | 0x041f | 0x0817 | 0x081a | 0x0830
                | 0x0548 | 0x061d | WMF_BITBLT | WMF_STRETCHBLT | WMF_DIBBITBLT
                | WMF_DIBSTRETCHBLT | WMF_SETDIBTODEV | WMF_STRETCHDIB | WMF_TEXTOUT
                | WMF_EXTTEXTOUT => {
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
