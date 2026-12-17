# Bounded WMF text and fonts

Development source, 2026-12-19. This admits a narrow classic WMF text subset:
fonts created by `META_CREATEFONTINDIRECT`, their selection and lifecycle,
bounded rotation values, `META_TEXTOUT`, and `META_EXTTEXTOUT` with
`ETO_OPAQUE` and `ETO_CLIPPED` plus the optional `Dx` advance arrays described
in CUSTOM-ICON-WMF-TEXT-DX.md. The native decoder continues to play the
original metafile with private-memory GDI+; application code does not measure,
shape or rasterize glyphs.

## Font record and ownership

Microsoft [MS-WMF] defines `META_CREATEFONTINDIRECT` as record function
`0x02FB`. Windows writes a six-byte WMF record header followed by a 50-byte
LogFont structure: five signed 16-bit height, width, escapement, orientation
and weight fields, eight one-byte style fields, then a 32-byte face name.
The prepared subset requires the complete 56-byte record.

The font height may be zero or have absolute value at most 4096; width must be
zero through 4096. Escapement and orientation accept `-3600..=3600` tenths of
a degree; values outside that range refuse the complete input. Weight must be
zero through 1000, italic, underline and strike-out flags are boolean, out
precision is zero through nine and quality is zero through five. The character
set is retained as an opaque byte so the selected platform font and GDI+
perform the normal single-byte mapping. Clip precision accepts the defined
low-nibble values and the combinable left-handed-angle, TrueType and
font-association flags, while rejecting the mutually exclusive disable and
override pair. Pitch and family remain a bounded byte passed to native
playback.

The face name must end in a NUL within its 32 bytes, have no nonzero byte
after that terminator, and contain no C0 control byte or DEL before it. Bytes
at or above `0x80` remain available for the declared character set. An empty
face name is valid and selects the platform default.

Each creation allocates the next free slot in the existing 256-slot object
table. Stock font objects 10 through 17 are selectable. A created font that
is selected or retained in a saved DC state cannot be deleted; replacing it
with a stock font releases that ownership, after which deletion follows the
existing object-table rules. Other stock object ranges retain their prior
meanings.

## Text records

`META_TEXTOUT` (`0x0521`) contains a 16-bit byte count, the single-byte
characters, one alignment byte when the byte count is odd, and signed 16-bit
Y then X origins. The alignment byte is part of the WMF record but its value
is ignored by Windows, so admission requires the exact aligned length without
requiring zero padding.

`META_EXTTEXTOUT` (`0x0A32`) contains signed 16-bit Y and X origins, a 16-bit
byte count, a 16-bit options field and then the string. The rectangle follows
the options field only when `ETO_OPAQUE` (`0x0002`) or `ETO_CLIPPED`
(`0x0004`) is present. Its four signed 16-bit fields are left, top, right and
bottom and must describe a nonempty rectangle. The string starts immediately
after that rectangle, or immediately after the options field when neither
option is set, and has the same optional alignment byte as `META_TEXTOUT`.
Only option values zero, opaque, clipped and their combination are admitted.
The optional `Dx` array following the aligned string is covered separately in
CUSTOM-ICON-WMF-TEXT-DX.md.

Both records require one through 4096 string bytes. C0 control bytes and DEL
are refused; ordinary single-byte text and bytes at or above `0x80` are passed
unchanged to GDI+ with the selected font's character set. Signed origins use
the complete 16-bit WMF range and remain subject to the existing canvas and
clip. The current font can be a created font, a stock font or the playback
device's initial default font.

Windows-emitted records confirmed both layouts, including opaque and clipped
`META_EXTTEXTOUT`. Direct GDI and GDI+ playback produced identical RGB output
for generated transparent `META_TEXTOUT`, transparent `META_EXTTEXTOUT` and
opaque `META_EXTTEXTOUT` probes. Their antialiased alpha values differ outside
fully opaque rectangle pixels; this decoder continues to use its established
GDI+ private-ARGB output policy.

A Windows GDI and GDI+ playback probe also covered `META_CREATEFONTINDIRECT`
with escapement and orientation values including negative, 45-degree,
cardinal, full-turn and out-of-range inputs. Every admitted rotation produced
zero pixel differences between GDI and GDI+ for both `META_TEXTOUT` and
`META_EXTTEXTOUT`: `900` produced the quarter-turn layout, `1800` the
half-turn layout, `-900` and `2700` the same three-quarter-turn layout, and
`-3600`, `3600` and zero reproduced the baseline. `lfOrientation` alone was
neutral while `lfEscapement` alone carried the rotation. Values outside
`-3600..=3600` remain refused even though Windows wraps them.

## Work and prepared evidence

Each validated font creation charges eight primitive-work units. Each text
record charges eight units plus four units per character byte. Thus a
4096-byte string costs 16392 units; repeated records cannot bypass the
aggregate 32768-unit work bound or the 64 Mi-unit
canvas-area-times-work limit. The existing 4096-record, 256-object, 64-saved-DC
and 8 MiB input bounds remain authoritative.

Portable tests cover the exact Windows layouts, all admitted option
combinations, signed coordinate extremes, stock font selection, font and
text-object lifecycle, character-set and pitch bytes, invalid font metrics and
face names, string control-byte and length limits, exact alignment and length,
rectangle validity, stable ordinary-WMF frames, aggregate work and the joint
canvas/work limit.

Windows tests decode transparent `META_TEXTOUT` and opaque `META_EXTTEXTOUT`
in private memory. They require visible foreground pixels, an exact opaque
background rectangle and transparent area outside it without depending on a
specific installed font's glyph bitmap. Another Windows test covers cardinal
rotation values for both text records and verifies changed bounds and pixels,
equivalent signed angles, neutral orientation-only input, full-turn
equivalence and matching `META_TEXTOUT`/`META_EXTTEXTOUT` rotation.

The sole verifier owns compilation, formatting, tests and final acceptance;
real failures go to an independent repair agent. This subset does not admit
`META_DRAWTEXT`, glyph-index or right-to-left option flags, unbounded
escapement fonts, font linking, Unicode UTF-16 text, color-font tables or
other palette or text escape forms. EMF has a separate bounded subset in
CUSTOM-ICON-EMF-TEXT.md.

Primary references: Microsoft [MS-WMF] `META_CREATEFONTINDIRECT`,
`META_TEXTOUT`, `META_EXTTEXTOUT`, `LogFont`, `ExtTextOutOptions` and
`ExtTextOut`, Win32 `CreateFontIndirect`, `SelectObject`, `TextOut` and
`ExtTextOut`, plus Windows-emitted records and live GDI/GDI+ playback probes.
