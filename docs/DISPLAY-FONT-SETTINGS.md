# Standard and password fonts94–96

The Appearance Layout page adds independent standard and password font settings.
They map the purpose of KeePass UI.StandardFont/UI.PasswordFont, including the
default-disabled override. They are a compact local-font implementation. The
later named-family extension is documented in `LOCAL-FONT-FAMILY-SETTINGS.md`;
complete AceFont serialization and installed-font enumeration remain separate.

## Saved settings and application

`general.standardFont` and `general.passwordFont` each contain enabled, family,
customFamily, size, bold and italic. TS/Rust defaults are
false/default/empty/0/false/false. Families use default/mono/sans/serif stacks or
one bounded quoted local name in custom mode, with no network font or arbitrary
stored CSS. Zero follows the UI base size; explicit sizes are8–20pixels. TS
normalization accepts strict booleans and valid compact integer sizes, retaining
the normalized caller fallback. Native container defaults load old configs;
native normalization resets invalid families/sizes to default/0. Wrong JSON types
remain serde errors. No credential or vault schema changes.

`utils/display-font.ts` reuses the existing attachment font-family resolver and
normalizer, with independent compact sizing and override flags. The ordinary
settings subscription calls applySettingsToDocument in each mounted renderer.
It applies saved fonts with the existing theme and density setup. The standard
family uses one new semantic --font-standard token containing the unchanged
original stack by default. Its optional weight/style apply at the document root;
component-specific title/control sizes and emphasis remain authoritative.

An explicit enabled standard-font size supplies --font-size-base and the root
font size. The existing base-size slider is disabled while that override is
active; secondary/card sizes remain independent. Disabling removes overrides
and restores the saved base slider. Enabling again preserves the font choices;
Reset clears only that font preference to its independent default.

## Password presentation

The password override uses --font-password with the existing --font-mono as its
default, plus size/weight/style tokens. An explicit document capability attribute
enables these tokens only on marked input/textarea/span nodes. The selector also
outweighs scoped mono/control selectors, so password and code fonts stay distinct.

Shared TextField marks password-type controls automatically and provides an
explicit passwordFont flag to retain styling during reveal. MasterPasswordFields
uses it for both password/repetition, and the entry editor for password/protected
custom fields. Detail password text/inline edit, masked/revealed table password
cells and the historical password mask use the same marker. Remote secret inputs
already use password-type TextField. No extra password read, plaintext preview,
visibility change, clipboard operation or value persistence is introduced.

The settings card's sample is fixed nonsecret text. The standard sample uses the
effective base-size token, while the password sample uses the same presentation
marker as password fields. It composes existing
setting-card/heading/row, Select, Toggle and Button controls without
new scoped CSS or spacing/palette changes. Code, OTP and attachment typography
continue through their original font settings. Font changes do not rewrite any
stored entry or attachment bytes.

## Combined evidence and limits

The sole verifier exercised both old-config defaults and enabled/disabled
save/load, strict normalizer fallbacks, invalid families/sizes/types, independent
reset and no aliasing between font objects. Coverage executes the actual document bootstrap
and utility, including setting changes, stale-token removal and standard-size
precedence. Actual shared font cards and password fields/cells were inspected in three
themes, two languages and1280/320px. The checks verify computed font properties against
scoped mono rules, masking/reveal continuity and ordinary code/attachment defaults.
Existing settings/secret-lifetime regressions and the27-stage composite gate are covered.
See `docs/DISPLAY-FONT-SETTINGS-VERIFICATION.md` for source hashes, original
failures and the uncovered continuation; this was not a green single full run.

The source-bound94–96 evidence above covers the original four-preset revision;
the later named-family extension requires its own combined acceptance.
Native font installation/glyph availability, real Windows/WebView/mobile,
point/unit/underline/strikeout/DPI and full AceFont client
serialization remain outside this implementation. No broad TODO is checked from
the presence of these settings. The main thread developed and integrated;
all product checks were run by the designated verifier.
