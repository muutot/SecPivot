# Unknown KDBX XML preservation

The vendored KeePass XML reader now retains unknown elements alongside the
modeled database objects and writes them back on the next serialization. This
closes the previous loss where serde ignored a newer writer's XML element during
load and therefore omitted it after save.

## Capture and ownership

Before model deserialization, a streaming scan classifies every element by its
containing KDBX context. An unrecognized element is copied as its complete
original byte subtree, including attributes, namespace declarations, nested
elements, entities and CDATA, and removed from the XML view passed to serde.
The scanner never interprets an unknown subtree as a modeled field. Namespace
bindings inherited from modeled ancestors that are needed by the unknown
subtree are copied onto its root when it does not redeclare them, so moving the
fragment cannot leave an unbound prefix or silently change its default
namespace.

The retained fragments are private crate data and do not enter JSON or
frontend-facing serialization:

- `Database.preserved_xml` owns fragments directly under `KeePassFile` or
  `Root`.
- `Meta.preserved_xml` owns fragments beneath modeled metadata containers.
- `Group.preserved_xml` and `Entry.preserved_xml` travel with the actual group,
  current entry or historical entry object.

An unknown fragment records the path of its modeled parent. Group and entry
anchors use UUID; historical entries use the current owner UUID plus complete
history position. Repeated keyed containers (`String`, `Binary`, `CustomData`
item, custom icon and deleted object) use their key or UUID, so unordered model
maps cannot move an extension onto another object. `Association` and binary-pool
containers have no stable XML key and use sibling position.

Because the sidecar belongs to the object, moving a group or entry, inserting or
removing history versions, duplicating an object and cloning a complete subtree
retain the applicable fragments. A removed keyed field or deleted modeled
object has no target on write, so its extension is omitted. Keyed paths have no
separate generation identity: recreating the same key before a write can
reactivate that stored extension. An unknown fragment attached directly to an
optional structural container such as `AutoType`, `History` or `CustomData`
remains with that container even when its modeled children are empty.

Database merge treats retained group or entry XML as part of that object's
content. A source winner copies its current sidecar, a re-added group carries
its sidecar, and every retained current or historical version keeps its own
sidecar when histories are combined or a displaced destination current becomes
history. A retained-XML-only change still needs the usual newer modification
timestamp; an equal-timestamp divergence remains a merge conflict. SecPivot's
history restore and recycle-bin snapshot reconstruction copy modeled fields
individually, so they explicitly invoke the vendored `copy_preserved_xml_from`
integration hook. Database-level and metadata-sidecar merging keeps the existing
metadata policy: the local document keeps its values while remote per-device
change-journal batches are the only remote metadata brought into the merge.

## Serialization

Normal KDBX save injects retained fragments after serde emits the current
model. Missing structural containers are recreated when their path consists
only of known container elements. Multiple fragments beneath the same omitted
container share one reconstructed wrapper; modeled scalar values are never
invented as empty containers. Keyed or indexed objects are never invented: a
renamed or deleted modeled object does not revive extension markup. Fragments
that share a modeled parent keep their relative order among themselves when
appended after modeled children. Fragments under different parents are
canonically ordered in memory, making database equality independent of XML
field reordering on save.

PlainXml export reuses the same injection. Its additional inline binary pool is
merged into an already recreated `Binaries` container, including an empty
`<Binaries/>`, so unknown binary-pool siblings and generated `Binary` elements
share exactly one wrapper. When PlainXml replaces the modeled text of
`Generator`, a protected `Value` or a timestamp, retained child elements inside
that scalar are streamed into the converted element instead of being consumed
with the original text.

## Deliberate boundaries

- The retention unit is an unknown element subtree. Unknown attributes added to
  an element the model already understands, comments outside a retained
  subtree, and unknown text or CDATA mixed into a modeled scalar are not
  retained.
- Unknown descendants inside a modeled KDBX3 inline `<Binary>` element are not
  retained. KDBX4 stores attachment payloads in its binary inner header and
  removes the inline XML wrapper, so there is no compatible place to write
  wrapper-local extension markup. Unknown siblings inside `<Binaries>` and
  unknown children of modeled entry `Binary` reference elements are retained.
- The mechanism covers KDBX XML. Unknown outer/inner header records and
  arbitrary unknown formats are outside this contract.

Unknown fragments can contain vault data. Raw fragments, keyed identities and
pre-serialization insertion buffers use `Zeroizing`. `Debug` exposes only the
entry count and `[redacted]`; no loader diagnostic contains the fragment.
Serialized KDBX/PlainXml output necessarily owns the written bytes.

## Prepared evidence

`src-tauri/vendor/keepass-0.13.22/src/format/xml_db/mod.rs` contains direct
synthetic round-trip cases for document, metadata, protection, icon, custom
data, group, entry, field, Auto-Type, association, history, historical entry,
deleted-object and binary-pool siblings. They also cover duplicate/prune
behavior, redacted debug output, canonical re-open equality and single-wrapper
PlainXml binary export, shared reconstruction of an omitted structural
container, and retained children of all three converted scalar kinds. An
unknown prefixed group element inherits a namespace declared on its modeled
group; the case checks that the binding moves with the retained fragment.

Independent compilation, focused tests, Clippy, formatting, patch provenance,
official-library import/resave and native save/reopen remain delegated to the
sole verifier. The TODO stays open until that evidence passes.
