# Bounded nested EMF and WMF RestoreDC state

Development source, 2026-12-19. This extends classic EMF and WMF state
admission from a single relative RestoreDC(-1) to bounded nested saved states
without widening the admitted drawing records.

## Official record basis

Microsoft [MS-EMF] defines EMR_SAVEDC (33) as an 8-byte record that pushes the
current playback state onto a stack and EMR_RESTOREDC (34) as a 12-byte record
whose signed SavedDC MUST be negative. -1 restores the most recently saved
state, -2 the state before that, and so on. Restoring a state also discards all
states saved more recently. Microsoft [MS-WMF] section 2.3.5.10 defines the
corresponding 6-byte META_SAVEDC and 8-byte META_RESTOREDC records; its signed
16-bit nSavedDC allows negative relative instances or positive specific
instances.

## Admission and compatibility

Both families retain the existing maximum of 64 simultaneously saved states.
EMF RestoreDC accepts only negative depths whose magnitude does not exceed the
current stack length. WMF RestoreDC accepts the same negative relative depths.
Zero, positive WMF values, out-of-range depths and restoring with an empty stack
refuse the complete input.

The WMF positive form remains refused because Windows GDI and GDI+ private
memory playback disagree. A local Windows probe saved three distinct brush
states and restored positive 1, 2 or 3: GDI restored each requested state,
while GDI+ restored the oldest saved state for all three values. Negative -1,
-2 and -3 produced identical pixels under GDI and GDI+. Admission therefore
keeps the forms whose playback contract agrees with this renderer.

Restoring to a stack position truncates that position and every newer saved
state in both the graphics-state stack and the ordinary-WMF mapping observer.
Object deletion consequently considers only the retained states: an object
whose final ownership disappeared with a discarded state becomes deletable.
The EOF checks still require every saved-state stack to be balanced. State
updates keep the existing minimum one-unit work accounting; all record,
object, coordinate, canvas and joint area-times-work limits remain in force.

## Prepared evidence and acceptance

Portable groups cover two- and three-level saves, maximum depth 64, too-deep
restores, zero and positive refusals, EMF i32 and WMF i16 extreme values, open
path brackets, discarded-state ownership, unbalanced EOF and ordinary-WMF
mapping restoration. A Windows group renders an EMF with two saved brush states
and RestoreDC(-2) and a WMF with three saved brush states, RestoreDC(-2) and a
final RestoreDC(-1), asserting the restored brush pixels. The sole verifier owns
formatting, compilation, all tests, native pixels and final acceptance; real
failures go to an independent repair agent. No broad compatibility TODO is
closed by this slice.

Primary references: Microsoft [MS-EMF] EMR_SAVEDC and EMR_RESTOREDC records;
Microsoft [MS-WMF] sections 2.3.5.10 and 3.1.5; Win32 SaveDC and RestoreDC.
