# Bounded EMF world-transform records

Development source, 2026-12-18. This extends the classic EMF subset with
explicitly replaced, reset or multiplied world-space to page-space transforms.

## Official record basis

Microsoft [MS-EMF] section 2.3.12 defines EMR_SETWORLDTRANSFORM (35) as a
32-byte record. Its XForm is six IEEE-754 single-precision values in the order
M11, M12, M21, M22, Dx, Dy and maps a point with:

```text
X' = M11 * X + M21 * Y + Dx
Y' = M12 * X + M22 * Y + Dy
```

The same section defines EMR_MODIFYWORLDTRANSFORM (36) as a 36-byte record: the
same four matrix values and two translation values followed by a
ModifyWorldTransformMode value. Section 2.1.24 defines MWT_IDENTITY (1), which
discards the supplied matrix and resets identity, and MWT_SET (4), which
replaces the current transform with the supplied matrix. MWT_LEFTMULTIPLY (2)
and MWT_RIGHTMULTIPLY (3) compose the supplied matrix with the current matrix;
the supplied matrix is respectively the left and right multiplicand.

## Admission and work

SetWorldTransform requires exactly 32 bytes, six finite components, linear
coefficients within +/-64, translation components within +/-1,000,000, and a
determinant with magnitude at least 0.000001. The determinant gate rejects
singular matrices before native playback. Rotation, reflection, translation and
uniform or non-uniform scale remain accepted within those component bounds.

ModifyWorldTransform accepts MWT_IDENTITY, MWT_LEFTMULTIPLY, MWT_RIGHTMULTIPLY
and MWT_SET. Identity requires exactly 36 bytes and ignores its XForm data as
required by the specification. The other three modes apply the same finite,
component and determinant checks as record 35. Every unknown mode is refused.

Admission retains the current effective XForm. A multiply computes the row
matrix product in double precision, rounds the six results to the single
precision used by XForm, and then requires the complete result to satisfy the
same finite, +/-64 linear, +/-1,000,000 translation and 0.000001 determinant
bounds. A set replaces that state and identity resets it. SaveDC and RestoreDC
include the transform in the same bounded 64-entry state stack as selected
objects, so a restored transform participates in subsequent multiply checks.

For the pixel baseline, a current translation of `(24,8)` and supplied uniform
scale of `2` produce `(2*X + 24, 2*Y + 8)` with MWT_LEFTMULTIPLY and
`(2*X + 48, 2*Y + 16)` with MWT_RIGHTMULTIPLY. The portable tests distinguish
the two orders and reject compositions that exceed the component or
determinant bounds even though both operands are individually valid.

The complete input still passes the existing coordinate, record, canvas and
joint area-times-work limits before GDI+ playback. Transform records are not
accepted inside an open path bracket because BeginPath's drawing-function list
does not include them. No geometric simulation or trigonometric approximation
is performed in admission; finite validated matrices are replayed by GDI+.

## Prepared evidence and acceptance

Portable tests cover exact layouts, finite/component/determinant bounds, allowed
and refused modify modes, identity's ignored matrix data, composed limits,
distinct multiply orders, RestoreDC transform tracking, malformed records and
path-bracket refusal. Windows tests prepare private-memory pixels for
scale-plus-translation, rotation, MWT_SET, MWT_IDENTITY, both multiply modes and
SaveDC/RestoreDC transform restoration. The sole verifier owns all formatting,
compilation, tests, native pixels and final acceptance; failures go to an
independent repair agent.

Primary references: Microsoft [MS-EMF] sections 2.3.12, 2.2.28 and the Win32
BeginPath drawing-function list.
