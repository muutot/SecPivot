# Auto-Type field transformation guide240 (development, unverified)

The fixed guide adds Text conversion and the existing native T-CONV capability.
Its default literal is `{T-CONV:/{USERNAME}/u/}`. The names-only builder accepts
the five standard field IDs or an admitted exact `S:Name` ID, together with one
of eight fixed mode IDs: u/l, Base64/Hex/URI encode and their decode modes.
Base64/Hex decode are existing SecPivot enhancements; native UTF-8/format and
Unicode casing policies remain those in `AUTOTYPE-TEXT-DECODERS.md`.

buildAutoTypeSequenceTransformInsertion constructs a single configured token,
without resolving, converting, caching or requesting a field value. Custom IDs
use the existing names-only admission and4096-byte per-name limit. Raw command,
REF, OTP, nested transform and arbitrary value arguments are not source IDs.
The eight fixed modes do not admit Raw or executable transformations.

Source parameters are parsed before field resolution in the native compiler.
The builder chooses a separator absent from the complete source placeholder;
slashes, pipes, colons and other symbols in a custom field name remain exact.
Preferred punctuation is followed by a bounded non-control/non-whitespace
Unicode fallback. This range has more admitted candidates than a4096-byte name
can contain. The separator is one scalar accepted by the native parser; field
values containing it cannot change the mode or parameter boundaries. The final
configured literal passes the same64KiB/UTF-16/NUL admission as other insertions.
Static failure categories do not include source names or input arguments.

The fixed catalog item is parameterless; the ordinary fixed builder accepts
its default literal and refuses numeric parameters/nonzero masks. The separate
names/mode helper provides the configurable literal. There are now16 fixed
categories plus optional customFields. The compact field/mode controls follow
in241, retaining explicit Insert as the only guide action that changes a draft.
No native token, command, DTO, config or persistence shape changes in240.

Static source/Git review is complete. This unit queues after the fixed231–239
batch. The sole verifier must cover all eight modes, five standard/custom source
IDs, exact Unicode/whitespace/punctuation names and separator fallback, invalid
runtime/standard-name/custom-name/mode arguments, bounds and independent native
parameter/terminal-result agreement. Native read-only/REF confirmation/HOTP and
source/caret/layout regressions stay in the combined gate. No broad TODO is
checked; full SprEngine/current-culture/WebView/platform parity remains open.
