//! Auto-type: resolve a KeePass-style auto-type sequence and replay it as
//! keystrokes via `enigo` (the official cross-platform input-simulation crate).
//!
//! Sequence syntax (KeePass subset):
//! - `{USERNAME}` `{PASSWORD}` `{TITLE}` `{URL}` `{NOTES}` — entry placeholders
//! - `{REF:<Field>@<SearchIn>:<Text>}` — field references to other entries
//! - Entry-aware native preparation additionally resolves `{S:Field}`, `{UUID}`,
//!   `{GROUP}`, `{GROUP_PATH}`, `{GROUP_NOTES}`, `{TIMEOTP}` and `{HMACOTP}`.
//!   Date components (`DT_`/`DT_UTC_`) and HTTP(S) `URL:` components are
//!   native terminal projections too. DB_PATH/DIR/NAME/BASENAME/EXT, legacy
//!   DOCDIR, APPDIR, ENV_DIRSEP and Windows ENV_PROGRAMFILES_X86 use lexical
//!   native paths; no general environment/clipboard/run commands.
//!   `{T-CONV:/Text/base64/}`, `hex`, `uri` and strict UTF-8 `uri-dec`
//!   compile read-only field parameters and insert terminal literal text.
//!   Nested transforms, Raw/key tokens and deferred HOTP parameters are rejected.
//!   Stateful HOTP finalization is required before replay; the pure key parser
//!   does not read the vault or consume counters.
//!   (`{REF:U@I:46C9...}` inserts the user name of the entry whose UUID
//!   matches). `Field` is `T`/`U`/`P`/`A`/`N`/`I` or a custom string field
//!   name (`{REF:PIN@T:Bank}`); `SearchIn` is `T`/`U`/`P`/`A`/`N`/`I`/`O`
//!   (`O` searches custom string names); text matching is case-insensitive
//!   substring
//! - `{TAB}` `{ENTER}` `{SPACE}` `{BACKSPACE}` `{DELETE}` `{ESC}` `{UP}`
//!   `{DOWN}` `{LEFT}` `{RIGHT}` `{HOME}` `{END}` `{PAGEUP}` `{PAGEDOWN}` —
//!   special keys; official aliases, Insert/Clear/lock/system keys, F1–F24 and
//!   numeric-keypad digits/operators are also recognized. Platform-unavailable
//!   keys refuse during complete sequence planning, before input.
//! - `{TAB 3}` repeats any fixed special key, with per-command/sequence bounds
//! - `{DELAY X}` waits once; `{DELAY=X}` changes subsequent input pacing
//! - `{{` and `}}` escape literal braces
//! - `{C:...}` balanced comments are ignored, without expanding inner fields
//! - any other text is typed as-is
//!
//! Parsing is pure logic and unit-tested; execution runs on a background
//! thread so the UI never blocks while keystrokes are being sent.

use std::fmt;
pub(crate) mod comments;
pub(crate) mod keys;
pub(crate) mod metadata;
pub(crate) mod paths;
pub(crate) mod picking;
#[cfg(test)]
mod picking_tests;
pub(crate) mod timing;
#[cfg(test)]
mod timing_tests;
pub(crate) mod values;
#[cfg(desktop)]
use std::time::Duration;
#[cfg(desktop)]
use tauri::Manager;

#[cfg(desktop)]
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

#[cfg(desktop)]
pub(crate) mod layout;
#[cfg(desktop)]
mod replay;
#[cfg(desktop)]
mod safety;
#[cfg(desktop)]
pub(crate) mod window;

/// Cancels every currently admitted replay without resetting older requests.
#[cfg(desktop)]
pub fn cancel_replay() {
    replay::coordinator().cancel();
    window::cancel_all();
    picking::prompt::cancel_pending();
}

/// Replay owns automatic window changes from admission through completion.
#[cfg(target_os = "windows")]
pub(crate) fn window_state_auto_blocked() -> bool {
    replay::coordinator().window_state_auto_blocked()
}

/// Values available for `{PLACEHOLDER}` substitution.
#[derive(Debug, Clone, Default)]
pub struct AutotypeContext {
    pub username: String,
    pub password: String,
    pub title: String,
    pub url: String,
    pub notes: String,
    /// Actual compiled password references, never the reference text or value.
    pub password_reference_used: bool,
}

impl zeroize::Zeroize for AutotypeContext {
    fn zeroize(&mut self) {
        self.username.zeroize();
        self.password.zeroize();
        self.title.zeroize();
        self.url.zeroize();
        self.notes.zeroize();
        self.password_reference_used = false;
    }
}
impl Drop for AutotypeContext {
    fn drop(&mut self) {
        zeroize::Zeroize::zeroize(self);
    }
}

/// One resolved auto-type action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutotypeToken {
    /// Literal text to type.
    Text(String),
    /// A special key to press.
    Key(SpecialKey),
    /// One elapsed-compensated pause, in milliseconds.
    Delay(u32),
    /// Override the subsequent per-input interval for this replay only.
    SetDelay(u32),
}

impl zeroize::Zeroize for AutotypeToken {
    fn zeroize(&mut self) {
        if let Self::Text(text) = self {
            text.zeroize();
        }
    }
}
impl Drop for AutotypeToken {
    fn drop(&mut self) {
        zeroize::Zeroize::zeroize(self);
    }
}

/// Special keys understood by the sequence syntax.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialKey {
    Tab,
    Enter,
    Space,
    Backspace,
    Delete,
    Escape,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    Break,
    CapsLock,
    Clear,
    LeftWindows,
    RightWindows,
    Apps,
    Help,
    NumLock,
    PrintScreen,
    ScrollLock,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    F13,
    F14,
    F15,
    F16,
    F17,
    F18,
    F19,
    F20,
    F21,
    F22,
    F23,
    F24,
    Add,
    Subtract,
    Multiply,
    Divide,
    Numpad0,
    Numpad1,
    Numpad2,
    Numpad3,
    Numpad4,
    Numpad5,
    Numpad6,
    Numpad7,
    Numpad8,
    Numpad9,
}

/// Errors resolving or executing an auto-type sequence.
#[derive(Debug)]
pub enum AutotypeError {
    /// A `{PLACEHOLDER}` with an unknown name.
    UnknownPlaceholder(String),
    /// The sequence contains an unmatched `{`.
    UnclosedPlaceholder,
    /// A `{REF:...}` field reference is malformed.
    InvalidRef(String),
    /// A well-formed `{REF:...}` did not resolve to any entry.
    RefNotFound(String),
    /// enigo reported a keyboard simulation failure.
    Input(String),
    /// Nonsecret admission or live policy category.
    Policy(String),
}

impl fmt::Display for AutotypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AutotypeError::UnknownPlaceholder(p) => {
                write!(f, "未知的自动填充占位符: {{{p}}}")
            }
            AutotypeError::UnclosedPlaceholder => {
                write!(f, "自动填充序列中 '{{' 没有对应的 '}}'")
            }
            AutotypeError::InvalidRef(spec) => {
                write!(
                    f,
                    "字段引用格式无效: {{REF:{spec}}}(应为 {{REF:字段@搜索字段:文本}})"
                )
            }
            AutotypeError::RefNotFound(spec) => {
                write!(f, "字段引用未找到匹配条目: {{REF:{spec}}}")
            }
            AutotypeError::Input(msg) => write!(f, "键盘模拟失败: {msg}"),
            AutotypeError::Policy(category) => f.write_str(category),
        }
    }
}

impl std::error::Error for AutotypeError {}

/// A parsed `{REF:<Field>@<SearchIn>:<Text>}` field reference.
///
/// `field` is the value to fetch: one of `T`/`U`/`P`/`A`/`N`/`I`, or a custom
/// string field name (matched case-insensitively against the entry's custom
/// fields). `search` is the field to match on (`T`/`U`/`P`/`A`/`N`/`I`/`O` —
/// `O` matches custom string names), and `text` the search string
/// (substring, case-insensitive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefSpec<'a> {
    pub field: &'a str,
    pub search: &'a str,
    pub text: &'a str,
}

const REF_FIELDS: &str = "TUPANI";
const REF_SEARCH_FIELDS: &str = "TUPANIO";

/// Replace every `{REF:...}` placeholder in `sequence` using `resolve`.
///
/// `resolve` receives each parsed reference and returns the value to insert
/// (or `None` when nothing matches). Non-`REF` placeholders and `{{`/`}}`
/// escapes are preserved verbatim so `parse_sequence` can process them later.
/// Resolved values have their braces escaped (`{` -> `{{`, `}` -> `}}`) so a
/// referenced field can never be re-interpreted as placeholders or keys.
pub fn expand_refs(
    sequence: &str,
    resolve: impl Fn(RefSpec<'_>) -> Option<String>,
) -> Result<String, AutotypeError> {
    let mut out = zeroize::Zeroizing::new(String::with_capacity(sequence.len()));
    let mut chars = sequence.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => {
                if chars.peek() == Some(&'{') {
                    chars.next();
                    out.push_str("{{");
                    continue;
                }
                let mut name = String::new();
                let mut closed = false;
                for inner in chars.by_ref() {
                    if inner == '}' {
                        closed = true;
                        break;
                    }
                    name.push(inner);
                }
                if !closed {
                    return Err(AutotypeError::UnclosedPlaceholder);
                }
                let upper = name.to_ascii_uppercase();
                if upper.starts_with("REF:") {
                    let spec = parse_ref(&name[4..])?;
                    let value = zeroize::Zeroizing::new(
                        resolve(spec).ok_or_else(|| AutotypeError::RefNotFound(name.clone()))?,
                    );
                    let escaped = zeroize::Zeroizing::new(escape_value(&value));
                    out.push_str(&escaped);
                } else {
                    out.push('{');
                    out.push_str(&name);
                    out.push('}');
                }
            }
            '}' => {
                if chars.peek() == Some(&'}') {
                    chars.next();
                    out.push_str("}}");
                } else {
                    out.push('}');
                }
            }
            _ => out.push(c),
        }
    }
    Ok(std::mem::take(&mut *out))
}

/// Escape braces in a resolved REF value so `parse_sequence` treats it as
/// literal text rather than placeholders or special keys.
fn escape_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '{' => out.push_str("{{"),
            '}' => out.push_str("}}"),
            _ => out.push(c),
        }
    }
    out
}

/// Parse the inner text of a `{REF:...}` placeholder (`<Field>@<Search>:<Text>`).
///
/// The target `Field` accepts the standard codes (`T`/`U`/`P`/`A`/`N`/`I`)
/// or any non-empty custom string field name, mirroring KeePass. Names
/// containing `@` or `:` cannot be expressed in this syntax (same as the
/// official client).
pub(crate) fn parse_ref(rest: &str) -> Result<RefSpec<'_>, AutotypeError> {
    let invalid = || AutotypeError::InvalidRef(rest.to_owned());
    let (field, after_at) = rest.split_once('@').ok_or_else(invalid)?;
    let (search, text) = after_at.split_once(':').ok_or_else(invalid)?;
    let is_code = |code: &str, valid: &str| {
        let code = code.to_ascii_uppercase();
        code.len() == 1 && valid.contains(&code)
    };
    if field.is_empty() {
        return Err(invalid());
    }
    if !is_code(field, REF_FIELDS) && is_code(field, REF_SEARCH_FIELDS) {
        // A bare search-in code that is not a target code (e.g. `O`) would
        // otherwise silently resolve to a custom field named "o"; keep the
        // standard codes unambiguous.
        return Err(invalid());
    }
    if !is_code(search, REF_SEARCH_FIELDS) {
        return Err(invalid());
    }
    Ok(RefSpec {
        field,
        search,
        text,
    })
}

impl SpecialKey {
    /// Map a `{NAME}` token to a special key. Returns `None` for unknown
    /// names so the caller can report a placeholder error.
    fn from_name(name: &str) -> Option<SpecialKey> {
        Some(match name.to_ascii_uppercase().as_str() {
            "TAB" => SpecialKey::Tab,
            "ENTER" => SpecialKey::Enter,
            "SPACE" => SpecialKey::Space,
            "BACKSPACE" | "BKSP" | "BS" => SpecialKey::Backspace,
            "DELETE" | "DEL" => SpecialKey::Delete,
            "ESC" | "ESCAPE" => SpecialKey::Escape,
            "UP" => SpecialKey::Up,
            "DOWN" => SpecialKey::Down,
            "LEFT" => SpecialKey::Left,
            "RIGHT" => SpecialKey::Right,
            "HOME" => SpecialKey::Home,
            "END" => SpecialKey::End,
            "PAGEUP" | "PGUP" => SpecialKey::PageUp,
            "PAGEDOWN" | "PGDN" => SpecialKey::PageDown,
            "INSERT" | "INS" => SpecialKey::Insert,
            "BREAK" => SpecialKey::Break,
            "CAPSLOCK" => SpecialKey::CapsLock,
            "CLEAR" => SpecialKey::Clear,
            "WIN" | "LWIN" => SpecialKey::LeftWindows,
            "RWIN" => SpecialKey::RightWindows,
            "APPS" => SpecialKey::Apps,
            "HELP" => SpecialKey::Help,
            "NUMLOCK" => SpecialKey::NumLock,
            "PRTSC" => SpecialKey::PrintScreen,
            "SCROLLLOCK" => SpecialKey::ScrollLock,
            "F1" => SpecialKey::F1,
            "F2" => SpecialKey::F2,
            "F3" => SpecialKey::F3,
            "F4" => SpecialKey::F4,
            "F5" => SpecialKey::F5,
            "F6" => SpecialKey::F6,
            "F7" => SpecialKey::F7,
            "F8" => SpecialKey::F8,
            "F9" => SpecialKey::F9,
            "F10" => SpecialKey::F10,
            "F11" => SpecialKey::F11,
            "F12" => SpecialKey::F12,
            "F13" => SpecialKey::F13,
            "F14" => SpecialKey::F14,
            "F15" => SpecialKey::F15,
            "F16" => SpecialKey::F16,
            "F17" => SpecialKey::F17,
            "F18" => SpecialKey::F18,
            "F19" => SpecialKey::F19,
            "F20" => SpecialKey::F20,
            "F21" => SpecialKey::F21,
            "F22" => SpecialKey::F22,
            "F23" => SpecialKey::F23,
            "F24" => SpecialKey::F24,
            "ADD" => SpecialKey::Add,
            "SUBTRACT" => SpecialKey::Subtract,
            "MULTIPLY" => SpecialKey::Multiply,
            "DIVIDE" => SpecialKey::Divide,
            "NUMPAD0" => SpecialKey::Numpad0,
            "NUMPAD1" => SpecialKey::Numpad1,
            "NUMPAD2" => SpecialKey::Numpad2,
            "NUMPAD3" => SpecialKey::Numpad3,
            "NUMPAD4" => SpecialKey::Numpad4,
            "NUMPAD5" => SpecialKey::Numpad5,
            "NUMPAD6" => SpecialKey::Numpad6,
            "NUMPAD7" => SpecialKey::Numpad7,
            "NUMPAD8" => SpecialKey::Numpad8,
            "NUMPAD9" => SpecialKey::Numpad9,
            _ => return None,
        })
    }

    /// Refuse unavailable platform keys while the complete sequence is planned,
    /// before an earlier literal or special key can be sent.
    fn ensure_supported(self) -> Result<(), AutotypeError> {
        #[cfg(not(any(target_os = "windows", all(unix, not(target_os = "macos")))))]
        if matches!(
            self,
                SpecialKey::Insert
                | SpecialKey::Break
                | SpecialKey::Clear
                | SpecialKey::LeftWindows
                | SpecialKey::RightWindows
                | SpecialKey::Apps
                | SpecialKey::NumLock
                | SpecialKey::PrintScreen
                | SpecialKey::ScrollLock
                | SpecialKey::F21
                | SpecialKey::F22
                | SpecialKey::F23
                | SpecialKey::F24
        ) {
            return Err(AutotypeError::Policy("AUTOTYPE_KEY_UNSUPPORTED".into()));
        }
        Ok(())
    }

    /// Map to the locked enigo key. Linux raw values are X11 Super_R and Menu.
    #[cfg(desktop)]
    fn to_enigo(self) -> Result<Key, AutotypeError> {
        self.ensure_supported()?;
        Ok(match self {
            SpecialKey::Tab => Key::Tab,
            SpecialKey::Enter => Key::Return,
            SpecialKey::Space => Key::Space,
            SpecialKey::Backspace => Key::Backspace,
            SpecialKey::Delete => Key::Delete,
            SpecialKey::Escape => Key::Escape,
            SpecialKey::Up => Key::UpArrow,
            SpecialKey::Down => Key::DownArrow,
            SpecialKey::Left => Key::LeftArrow,
            SpecialKey::Right => Key::RightArrow,
            SpecialKey::Home => Key::Home,
            SpecialKey::End => Key::End,
            SpecialKey::PageUp => Key::PageUp,
            SpecialKey::PageDown => Key::PageDown,
            SpecialKey::CapsLock => Key::CapsLock,
            SpecialKey::Help => Key::Help,
            SpecialKey::F1 => Key::F1,
            SpecialKey::F2 => Key::F2,
            SpecialKey::F3 => Key::F3,
            SpecialKey::F4 => Key::F4,
            SpecialKey::F5 => Key::F5,
            SpecialKey::F6 => Key::F6,
            SpecialKey::F7 => Key::F7,
            SpecialKey::F8 => Key::F8,
            SpecialKey::F9 => Key::F9,
            SpecialKey::F10 => Key::F10,
            SpecialKey::F11 => Key::F11,
            SpecialKey::F12 => Key::F12,
            SpecialKey::F13 => Key::F13,
            SpecialKey::F14 => Key::F14,
            SpecialKey::F15 => Key::F15,
            SpecialKey::F16 => Key::F16,
            SpecialKey::F17 => Key::F17,
            SpecialKey::F18 => Key::F18,
            SpecialKey::F19 => Key::F19,
            SpecialKey::F20 => Key::F20,
            SpecialKey::Add => Key::Add,
            SpecialKey::Subtract => Key::Subtract,
            SpecialKey::Multiply => Key::Multiply,
            SpecialKey::Divide => Key::Divide,
            SpecialKey::Numpad0 => Key::Numpad0,
            SpecialKey::Numpad1 => Key::Numpad1,
            SpecialKey::Numpad2 => Key::Numpad2,
            SpecialKey::Numpad3 => Key::Numpad3,
            SpecialKey::Numpad4 => Key::Numpad4,
            SpecialKey::Numpad5 => Key::Numpad5,
            SpecialKey::Numpad6 => Key::Numpad6,
            SpecialKey::Numpad7 => Key::Numpad7,
            SpecialKey::Numpad8 => Key::Numpad8,
            SpecialKey::Numpad9 => Key::Numpad9,
            #[cfg(any(target_os = "windows", all(unix, not(target_os = "macos"))))]
            SpecialKey::Insert => Key::Insert,
            #[cfg(any(target_os = "windows", all(unix, not(target_os = "macos"))))]
            SpecialKey::Break => Key::Cancel,
            #[cfg(any(target_os = "windows", all(unix, not(target_os = "macos"))))]
            SpecialKey::Clear => Key::Clear,
            #[cfg(any(target_os = "windows", all(unix, not(target_os = "macos"))))]
            SpecialKey::NumLock => Key::Numlock,
            #[cfg(any(target_os = "windows", all(unix, not(target_os = "macos"))))]
            SpecialKey::PrintScreen => Key::PrintScr,
            #[cfg(any(target_os = "windows", all(unix, not(target_os = "macos"))))]
            SpecialKey::F21 => Key::F21,
            #[cfg(any(target_os = "windows", all(unix, not(target_os = "macos"))))]
            SpecialKey::F22 => Key::F22,
            #[cfg(any(target_os = "windows", all(unix, not(target_os = "macos"))))]
            SpecialKey::F23 => Key::F23,
            #[cfg(any(target_os = "windows", all(unix, not(target_os = "macos"))))]
            SpecialKey::F24 => Key::F24,
            #[cfg(target_os = "windows")]
            SpecialKey::LeftWindows => Key::LWin,
            #[cfg(target_os = "windows")]
            SpecialKey::RightWindows => Key::RWin,
            #[cfg(target_os = "windows")]
            SpecialKey::Apps => Key::Apps,
            #[cfg(target_os = "windows")]
            SpecialKey::ScrollLock => Key::Scroll,
            #[cfg(all(unix, not(target_os = "macos")))]
            SpecialKey::LeftWindows => Key::Meta,
            #[cfg(all(unix, not(target_os = "macos")))]
            SpecialKey::RightWindows => Key::Other(0xffec),
            #[cfg(all(unix, not(target_os = "macos")))]
            SpecialKey::Apps => Key::Other(0xff67),
            #[cfg(all(unix, not(target_os = "macos")))]
            SpecialKey::ScrollLock => Key::ScrollLock,
            #[cfg(not(any(target_os = "windows", all(unix, not(target_os = "macos")))))]
            SpecialKey::Insert
            | SpecialKey::Break
            | SpecialKey::Clear
            | SpecialKey::LeftWindows
            | SpecialKey::RightWindows
            | SpecialKey::Apps
            | SpecialKey::NumLock
            | SpecialKey::PrintScreen
            | SpecialKey::ScrollLock
            | SpecialKey::F21
            | SpecialKey::F22
            | SpecialKey::F23
            | SpecialKey::F24 => {
                return Err(AutotypeError::Policy("AUTOTYPE_KEY_UNSUPPORTED".into()));
            }
        })
    }
}

/// Resolve `{PLACEHOLDER}` tokens against the context, producing the token
/// stream to execute. Pure logic — no I/O.
pub fn parse_sequence(
    sequence: &str,
    ctx: &AutotypeContext,
) -> Result<Vec<AutotypeToken>, AutotypeError> {
    if sequence.len() > 256 * 1024 {
        return Err(AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into()));
    }
    let filtered = zeroize::Zeroizing::new(comments::split_sequence_comments(sequence, false)?.0);
    let sequence = filtered.as_str();
    let mut tokens: Vec<AutotypeToken> = Vec::new();
    let mut literal = zeroize::Zeroizing::new(String::new());
    let mut key_events = 0usize;
    let mut placeholders = 0usize;

    fn flush_literal(tokens: &mut Vec<AutotypeToken>, literal: &mut String) {
        if !literal.is_empty() {
            tokens.push(AutotypeToken::Text(std::mem::take(literal)));
        }
    }

    let mut chars = sequence.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => {
                if chars.peek() == Some(&'{') {
                    chars.next();
                    literal.push('{');
                    continue;
                }
                placeholders += 1;
                if placeholders > 1024 {
                    return Err(AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into()));
                }
                let mut name = String::new();
                let mut closed = false;
                for inner in chars.by_ref() {
                    if inner == '}' {
                        closed = true;
                        break;
                    }
                    name.push(inner);
                }
                if !closed {
                    return Err(AutotypeError::UnclosedPlaceholder);
                }
                let resolved = if picking::is_internal(&name) {
                    // Validation of an interactive token does not select or expose
                    // its source. Replay resolves the complete plan before input.
                    let _spec = picking::decode(&name)?;
                    Some(AutotypeToken::Text(String::new()))
                } else if let Some(delay) = timing::parse_token(&name)? {
                    Some(delay)
                } else if let Some((key, count)) = keys::parse_key(&name)? {
                    flush_literal(&mut tokens, &mut literal);
                    keys::append_keys(&mut tokens, key, count, &mut key_events)?;
                    continue;
                } else {
                    match name.to_ascii_uppercase().as_str() {
                        "USERNAME" | "USER" => Some(AutotypeToken::Text(ctx.username.clone())),
                        "PASSWORD" | "PASS" => Some(AutotypeToken::Text(ctx.password.clone())),
                        "TITLE" => Some(AutotypeToken::Text(ctx.title.clone())),
                        "URL" => Some(AutotypeToken::Text(ctx.url.clone())),
                        "NOTES" => Some(AutotypeToken::Text(ctx.notes.clone())),
                        _ => None,
                    }
                };
                match resolved {
                    Some(token) => {
                        flush_literal(&mut tokens, &mut literal);
                        tokens.push(token);
                    }
                    None => return Err(AutotypeError::UnknownPlaceholder(name)),
                }
            }
            '}' => {
                if chars.peek() == Some(&'}') {
                    chars.next();
                }
                literal.push('}');
            }
            _ => literal.push(c),
        }
    }

    flush_literal(&mut tokens, &mut literal);
    Ok(tokens)
}

/// One admitted input operation, shared by keyboard replay and TCATO. Policy
/// refresh never clones remote credentials; cancellation stays local and sticky.
#[cfg(desktop)]
pub(crate) struct ReplaySession {
    app: tauri::AppHandle,
    permit: replay::ReplayPermit,
    safety: safety::SafetyGuard,
    source: Option<(uuid::Uuid, u64)>,
    source_cancelled: bool,
    window: Option<window::ReplayWindow>,
    window_prepared: bool,
    initial_focus: Option<crate::platform::focus::EntryMenuFocus>,
    initial_context: Option<window::Context>,
    password_reference_used: bool,
    password_reference_approved: bool,
}

#[cfg(desktop)]
impl ReplaySession {
    pub(crate) fn new(app: &tauri::AppHandle) -> Result<Self, AutotypeError> {
        let config = app.state::<crate::config::ConfigStore>();
        let (_, policy, _) = config
            .autotype_policy_after(None)
            .map_err(AutotypeError::Policy)?
            .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_POLICY_UNAVAILABLE".into()))?;
        policy
            .validate_abort_windows()
            .map_err(AutotypeError::Policy)?;
        let permit = replay::coordinator()
            .admit(policy.allow_interleaved)
            .map_err(AutotypeError::Policy)?;
        Ok(Self {
            app: app.clone(),
            permit,
            safety: safety::SafetyGuard::new(safety::foreground_snapshot()),
            source: None,
            source_cancelled: false,
            window: None,
            window_prepared: false,
            initial_focus: crate::platform::focus::EntryMenuFocus::capture(),
            initial_context: window::Context::capture(app).ok(),
            password_reference_used: false,
            password_reference_approved: false,
        })
    }

    /// Bind while the preparation's active/registry locks still own this vault.
    pub(crate) fn bind_source(&mut self, origin: (uuid::Uuid, u64)) {
        if let Some(context) = self.initial_context.as_mut() {
            context.bind_source(origin);
        }
        self.source = Some(origin);
    }

    pub(crate) fn is_current(&mut self) -> bool {
        if self.source_cancelled
            || !self.permit.current()
            || self
                .window
                .as_ref()
                .is_some_and(|window| !window.context_current())
        {
            return false;
        }
        if let Some(origin) = self.source {
            let current = self
                .initial_context
                .as_ref()
                .is_some_and(|context| context.current(&self.app, origin));
            if !current {
                self.source_cancelled = true;
                return false;
            }
        }
        self.permit.current()
    }

    /// Windows follows official previous-window handoff, without pre-minimize.
    /// Other adapters retain their existing minimize fallback and advertise no
    /// support for the new post-replay setting.
    pub(crate) fn prepare_window(
        &mut self,
        main: &tauri::WebviewWindow,
    ) -> Result<(), AutotypeError> {
        if self.window_prepared {
            return Ok(());
        }
        if main.label() != "main" || !self.is_current() {
            return Err(AutotypeError::Policy("AUTOTYPE_WINDOW_UNAVAILABLE".into()));
        }
        #[cfg(target_os = "windows")]
        {
            if let Some(focus) = self.initial_focus.clone() {
                // Admission already captured the external target. Never adopt
                // a different foreground after entry preparation finishes.
                let topmost = Some(window::TopmostGuard::prepare(main)?);
                if !focus.is_current() {
                    return Err(AutotypeError::Policy("AUTOTYPE_WINDOW_UNAVAILABLE".into()));
                }
                self.window = Some(window::ReplayWindow::prepare(
                    main,
                    &self.app,
                    self.source,
                    self.initial_context.clone(),
                    focus,
                    self.permit.cancellation_probe(),
                    topmost,
                )?);
            } else {
                let mut topmost = Some(window::TopmostGuard::prepare(main)?);
                let app = self.app.clone();
                let source = self.source;
                let context = self.initial_context.clone();
                let live = self.permit.cancellation_probe();
                let mut prepared = None;
                let current = || {
                    live()
                        && !app.state::<crate::vault::VaultSessions>().is_closing()
                        && source.is_none_or(|origin| {
                            context
                                .as_ref()
                                .is_some_and(|context| context.current(&app, origin))
                        })
                };
                let target =
                    crate::platform::focus::EntryMenuFocus::handoff_from(main, current, |focus| {
                        match window::ReplayWindow::prepare(
                            main,
                            &app,
                            source,
                            context.clone(),
                            focus.clone(),
                            std::sync::Arc::clone(&live),
                            topmost.take(),
                        ) {
                            Ok(window) => {
                                prepared = Some(window);
                                true
                            }
                            Err(_) => false,
                        }
                    })
                    .map_err(AutotypeError::Policy)?;
                if target.is_none() {
                    return Err(AutotypeError::Policy("AUTOTYPE_WINDOW_UNAVAILABLE".into()));
                }
                self.initial_focus = target;
                self.window = prepared;
            }
            if !self.destination_current() || !self.is_current() {
                self.window = None;
                return Err(AutotypeError::Policy("AUTOTYPE_WINDOW_UNAVAILABLE".into()));
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            crate::system_lock::minimize_automatically(main)
                .map_err(|_| AutotypeError::Policy("AUTOTYPE_WINDOW_UNAVAILABLE".into()))?;
        }
        self.window_prepared = true;
        self.begin();
        Ok(())
    }

    /// Matching may use only the title captured with this admitted destination.
    pub(crate) fn captured_window_title(&self) -> Option<&str> {
        self.initial_focus
            .as_ref()
            .map(|focus| focus.title.as_str())
    }
    fn destination_current(&self) -> bool {
        self.window
            .as_ref()
            .is_none_or(|window| window.destination_current())
    }
    fn finish_window(&self) {
        if let Some(window) = self.window.as_ref() {
            window.finish();
        }
    }

    /// Official adjustment is read at every input boundary. Enigo still maps
    /// named keys using the target layout whether adjustment is on or off.
    fn sync_keyboard_layout(
        &mut self,
        layout: &mut layout::LayoutGuard,
        current: &impl Fn() -> bool,
    ) -> Result<bool, AutotypeError> {
        if !current() || !self.check()? {
            return Ok(false);
        }
        let adjust = self
            .app
            .state::<crate::config::ConfigStore>()
            .autotype_adjust_keyboard_layout()
            .map_err(AutotypeError::Policy)?;
        if layout.prepare(adjust, self.initial_focus.as_ref())?
            && !self.wait_guarded(Duration::from_millis(1), current)?
        {
            return Ok(false);
        }
        if !layout.current(self.initial_focus.as_ref()) {
            return Ok(false);
        }
        Ok(current() && self.check()?)
    }

    /// A nonsecret scalar snapshot; saved changes apply to the next replay.
    pub(crate) fn replay_clock(&self) -> Result<timing::ReplayClock, AutotypeError> {
        let value = self
            .app
            .state::<crate::config::ConfigStore>()
            .autotype_inter_key_delay()
            .map_err(AutotypeError::Policy)?;
        Ok(timing::ReplayClock::new(value))
    }

    /// Bounded waits retain source/foreground/policy guards. Explicit cancel
    /// wakes immediately, without keeping the coordinator lock during input.
    fn wait_guarded(
        &mut self,
        delay: Duration,
        current: &impl Fn() -> bool,
    ) -> Result<bool, AutotypeError> {
        let started = std::time::Instant::now();
        loop {
            if !current() || !self.check()? {
                return Ok(false);
            }
            let remaining = delay.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                return Ok(true);
            }
            if !self.permit.wait(remaining.min(Duration::from_millis(50))) {
                return Ok(false);
            }
        }
    }

    #[cfg(target_os = "windows")]
    pub(crate) fn wait_destination(
        &mut self,
        delay: Duration,
        handle: usize,
        current: &impl Fn() -> bool,
    ) -> Result<bool, AutotypeError> {
        let started = std::time::Instant::now();
        loop {
            if !current() || !self.check_destination(handle)? {
                return Ok(false);
            }
            let remaining = delay.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                return Ok(true);
            }
            if !self.permit.wait(remaining.min(Duration::from_millis(50))) {
                return Ok(false);
            }
        }
    }

    fn begin(&mut self) {
        self.safety = safety::SafetyGuard::new(safety::foreground_snapshot());
    }

    pub(crate) fn check(&mut self) -> Result<bool, AutotypeError> {
        if !self.is_current() || !self.destination_current() {
            return Ok(false);
        }
        if picking::prompt::supported()
            && self.password_reference_used
            && !self.password_reference_approved
            && self
                .app
                .state::<crate::config::ConfigStore>()
                .password_reference_confirmation()
                .map_err(AutotypeError::Policy)?
        {
            return Ok(false);
        }
        self.safety
            .check(&self.app.state::<crate::config::ConfigStore>())
            .map_err(AutotypeError::Policy)
    }

    #[cfg(target_os = "windows")]
    pub(crate) fn check_destination(&mut self, handle: usize) -> Result<bool, AutotypeError> {
        if !self.is_current() {
            return Ok(false);
        }
        self.safety
            .check_destination(
                &self.app.state::<crate::config::ConfigStore>(),
                Some(handle),
            )
            .map_err(AutotypeError::Policy)
    }
}

#[cfg(desktop)]
pub fn execute_tokens(
    app: &tauri::AppHandle,
    tokens: &[AutotypeToken],
) -> Result<(), AutotypeError> {
    execute_tokens_admitted(tokens, &mut ReplaySession::new(app)?)
}

#[cfg(desktop)]
pub(crate) fn execute_tokens_admitted(
    tokens: &[AutotypeToken],
    session: &mut ReplaySession,
) -> Result<(), AutotypeError> {
    execute_tokens_guarded(tokens, session, || true).map(|_| ())
}

#[cfg(desktop)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReplayOutcome {
    Completed,
    Cancelled,
}

#[cfg(desktop)]
fn execute_tokens_guarded(
    tokens: &[AutotypeToken],
    session: &mut ReplaySession,
    current: impl Fn() -> bool,
) -> Result<ReplayOutcome, AutotypeError> {
    if !current() || !session.check()? {
        return Ok(ReplayOutcome::Cancelled);
    }
    keys::validate_tokens(tokens)?;
    let mut clock = session.replay_clock()?;
    let mut layout = layout::LayoutGuard::new()?;
    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|_| AutotypeError::Input("AUTOTYPE_INPUT_UNAVAILABLE".into()))?;
    for token in tokens {
        if !current() || !session.check()? {
            return Ok(ReplayOutcome::Cancelled);
        }
        match token {
            AutotypeToken::Text(text) => {
                // Keep each Unicode scalar (and its UTF-16 pair) together.
                let mut chars = text.char_indices().peekable();
                while let Some((start, scalar)) = chars.next() {
                    if let Some(delay) = clock.before_input() {
                        if !session.wait_guarded(clock.remaining(delay), &current)? {
                            return Ok(ReplayOutcome::Cancelled);
                        }
                        clock.mark_delay();
                    }
                    if !current() || !session.check()? {
                        return Ok(ReplayOutcome::Cancelled);
                    }
                    if !session.sync_keyboard_layout(&mut layout, &current)? {
                        return Ok(ReplayOutcome::Cancelled);
                    }
                    let end = chars.peek().map_or(text.len(), |(end, _)| *end);
                    clock.mark_input();
                    enigo
                        .text(&text[start..end])
                        .map_err(|_| AutotypeError::Input("AUTOTYPE_INPUT_FAILED".into()))?;
                    if scalar == '\t' {
                        if let Some(delay) = clock.after_tab() {
                            if !session.wait_guarded(clock.remaining(delay), &current)? {
                                return Ok(ReplayOutcome::Cancelled);
                            }
                            clock.mark_delay();
                        }
                    }
                }
            }
            AutotypeToken::Key(key) => {
                if let Some(delay) = clock.before_input() {
                    if !session.wait_guarded(clock.remaining(delay), &current)? {
                        return Ok(ReplayOutcome::Cancelled);
                    }
                    clock.mark_delay();
                }
                if !current() || !session.check()? {
                    return Ok(ReplayOutcome::Cancelled);
                }
                if !session.sync_keyboard_layout(&mut layout, &current)? {
                    return Ok(ReplayOutcome::Cancelled);
                }
                clock.mark_input();
                enigo
                    .key(key.to_enigo()?, Direction::Click)
                    .map_err(|_| AutotypeError::Input("AUTOTYPE_INPUT_FAILED".into()))?;
                if *key == SpecialKey::Tab {
                    if let Some(delay) = clock.after_tab() {
                        if !session.wait_guarded(clock.remaining(delay), &current)? {
                            return Ok(ReplayOutcome::Cancelled);
                        }
                        clock.mark_delay();
                    }
                }
            }
            AutotypeToken::Delay(ms) => {
                let delay = Duration::from_millis(u64::from(*ms));
                if !session.wait_guarded(clock.remaining(delay), &current)? {
                    return Ok(ReplayOutcome::Cancelled);
                }
                clock.mark_delay();
            }
            AutotypeToken::SetDelay(ms) => clock.set_delay(*ms),
        }
    }
    Ok(ReplayOutcome::Completed)
}

#[cfg(desktop)]
pub fn run_sequence(
    app: &tauri::AppHandle,
    sequence: &str,
    ctx: &AutotypeContext,
) -> Result<(), AutotypeError> {
    run_sequence_guarded(app, sequence, ctx, || true)
}

/// Entry-menu source/destination guards participate before each Unicode scalar
/// alongside the global policy; the permit covers the existing startup delay.
#[cfg(desktop)]
pub(crate) fn run_sequence_guarded(
    app: &tauri::AppHandle,
    sequence: &str,
    ctx: &AutotypeContext,
    current: impl Fn() -> bool + Send + 'static,
) -> Result<(), AutotypeError> {
    run_sequence_admitted(sequence, ctx, ReplaySession::new(app)?, current)
}

/// Credential-producing callers admit before preparation, then transfer that
/// exact permit here. A close between preparation and spawn cannot re-admit it.
#[cfg(desktop)]
pub(crate) fn run_sequence_admitted(
    sequence: &str,
    ctx: &AutotypeContext,
    session: ReplaySession,
    current: impl Fn() -> bool + Send + 'static,
) -> Result<(), AutotypeError> {
    run_sequence_admitted_with_prompt_guard(sequence, ctx, session, current, || true)
}

/// Native menu callers keep their action/expiry guard active while the picker
/// temporarily owns focus; the destination guard resumes before every input.
#[cfg(desktop)]
pub(crate) fn run_sequence_admitted_with_prompt_guard(
    sequence: &str,
    ctx: &AutotypeContext,
    mut session: ReplaySession,
    current: impl Fn() -> bool + Send + 'static,
    prompt_current: impl Fn() -> bool + Send + 'static,
) -> Result<(), AutotypeError> {
    if !session.is_current() || !current() || !prompt_current() {
        return Ok(());
    }
    let plan = zeroize::Zeroizing::new(picking::plan(sequence, ctx)?);
    session.password_reference_used = ctx.password_reference_used;
    if !session.window_prepared {
        let main = session
            .app
            .get_webview_window("main")
            .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_WINDOW_UNAVAILABLE".into()))?;
        session.prepare_window(&main)?;
    }
    std::thread::Builder::new()
        .name("autotype-replay".into())
        .spawn(move || {
            if !session.permit.wait(Duration::from_millis(1500))
                || !session.is_current()
                || !session.destination_current()
                || !current()
            {
                return;
            }
            // KeePass captures expected focus when replay actually begins.
            session.begin();
            let mut picker = picking::prompt::PickerSession::new(&session.app, session.source);
            if picking::prompt::supported() && session.password_reference_used {
                let confirmation = session
                    .app
                    .state::<crate::config::ConfigStore>()
                    .password_reference_confirmation();
                match confirmation {
                    Ok(true) => {
                        match picker
                            .confirm_password_reference(|| session.is_current() && prompt_current())
                        {
                            Ok(true) => session.password_reference_approved = true,
                            _ => return,
                        }
                    }
                    Ok(false) => {}
                    Err(_) => return,
                }
            }
            let result = picking::resolve(&plan, |spec| {
                picker.choose(spec, || session.is_current() && prompt_current())
            });
            let tokens = match result {
                Ok(Some(tokens)) => zeroize::Zeroizing::new(tokens),
                Ok(None) => return,
                Err(_) => {
                    eprintln!("auto-type character selection failed");
                    return;
                }
            };
            if !picker.restore(|| session.is_current() && prompt_current()) || !current() {
                return;
            }
            match execute_tokens_guarded(&tokens, &mut session, || {
                current() && picker.destination_current()
            }) {
                Ok(ReplayOutcome::Completed) => {
                    if current() && picker.destination_current() && session.check().unwrap_or(false)
                    {
                        session.finish_window();
                    }
                }
                Ok(ReplayOutcome::Cancelled) => {}
                Err(_) => eprintln!("auto-type replay failed"),
            }
        })
        .map_err(|_| AutotypeError::Input("AUTOTYPE_THREAD_UNAVAILABLE".into()))?;
    Ok(())
}

#[cfg(test)]
mod text_transform_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> AutotypeContext {
        AutotypeContext {
            username: "alice".to_owned(),
            password: "s3cret!".to_owned(),
            title: "GitHub".to_owned(),
            url: "https://github.com".to_owned(),
            notes: "primary account".to_owned(),
            password_reference_used: false,
        }
    }

    #[test]
    fn resolves_standard_login_sequence() {
        let tokens = parse_sequence("{USERNAME}{TAB}{PASSWORD}{ENTER}", &ctx()).expect("parse");
        assert_eq!(
            tokens,
            vec![
                AutotypeToken::Text("alice".to_owned()),
                AutotypeToken::Key(SpecialKey::Tab),
                AutotypeToken::Text("s3cret!".to_owned()),
                AutotypeToken::Key(SpecialKey::Enter),
            ]
        );
    }

    #[test]
    fn mixed_literal_and_placeholder_text() {
        let tokens = parse_sequence("site: {TITLE} user {USERNAME}", &ctx()).expect("parse");
        let combined: String = tokens
            .iter()
            .map(|t| match t {
                AutotypeToken::Text(s) => s.clone(),
                AutotypeToken::Key(k) => format!("[{k:?}]"),
                AutotypeToken::Delay(ms) => format!("[DELAY {ms}]"),
                AutotypeToken::SetDelay(ms) => format!("[DELAY={ms}]"),
            })
            .collect();
        assert_eq!(combined, "site: GitHub user alice");
    }

    #[test]
    fn all_special_keys_parse() {
        let seq = "{TAB}{ENTER}{SPACE}{BACKSPACE}{DELETE}{ESC}{UP}{DOWN}{LEFT}{RIGHT}{HOME}{END}{PAGEUP}{PAGEDOWN}";
        let tokens = parse_sequence(seq, &ctx()).expect("parse");
        assert_eq!(tokens.len(), 14, "every special key becomes one token");
        assert!(matches!(tokens[0], AutotypeToken::Key(SpecialKey::Tab)));
        assert!(matches!(
            tokens[13],
            AutotypeToken::Key(SpecialKey::PageDown)
        ));
    }

    #[test]
    fn unknown_placeholder_is_rejected() {
        let err = parse_sequence("{NOPE}", &ctx()).expect_err("unknown placeholder");
        assert!(matches!(err, AutotypeError::UnknownPlaceholder(_)));
        assert!(format!("{err}").contains("NOPE"));
    }

    #[test]
    fn unclosed_brace_is_rejected() {
        let err = parse_sequence("abc{USERNAME", &ctx()).expect_err("unclosed brace");
        assert!(matches!(err, AutotypeError::UnclosedPlaceholder));
    }

    #[test]
    fn doubled_braces_are_literal() {
        let tokens = parse_sequence("{{USERNAME}}", &ctx()).expect("parse");
        assert_eq!(tokens, vec![AutotypeToken::Text("{USERNAME}".to_owned())]);
    }

    #[test]
    fn empty_and_plain_text_sequences() {
        assert_eq!(parse_sequence("", &ctx()).expect("empty"), vec![]);
        assert_eq!(
            parse_sequence("just text", &ctx()).expect("plain"),
            vec![AutotypeToken::Text("just text".to_owned())]
        );
    }

    #[test]
    fn expand_refs_resolves_and_preserves_other_placeholders() {
        let resolve = |spec: RefSpec<'_>| match spec.search.to_ascii_uppercase().as_str() {
            "I" => Some(format!("ref-{}", spec.text)),
            "O" => Some("attr-value".to_owned()),
            _ => None,
        };
        assert_eq!(
            expand_refs(
                "user: {REF:U@I:46C9B1FFBD4ABC4BBB260C6190BAD20C} on {USERNAME}",
                resolve,
            )
            .expect("expand"),
            "user: ref-46C9B1FFBD4ABC4BBB260C6190BAD20C on {USERNAME}"
        );
        // O as search field, custom-attribute name as text.
        assert_eq!(
            expand_refs("{REF:P@O:Banking Pin}", resolve).expect("expand"),
            "attr-value"
        );
        // Doubled braces stay literal for parse_sequence; non-REF placeholders
        // are preserved so parse_sequence resolves them later.
        assert_eq!(
            expand_refs("{{REF:U@I:X}} and {TAB}", resolve).expect("expand"),
            "{{REF:U@I:X}} and {TAB}"
        );
    }

    #[test]
    fn expand_refs_escapes_resolved_values() {
        let resolve = |_: RefSpec<'_>| Some("a{TAB}b}c{".to_owned());
        assert_eq!(
            expand_refs("{REF:U@I:1}", resolve).expect("expand"),
            "a{{TAB}}b}}c{{"
        );
        // Plain values pass through unchanged.
        let plain = |_: RefSpec<'_>| Some("ref-value".to_owned());
        assert_eq!(
            expand_refs("{REF:U@I:1}", plain).expect("expand"),
            "ref-value"
        );
    }

    #[test]
    fn expand_then_parse_never_reinterprets_escaped_values() {
        let resolve = |_: RefSpec<'_>| Some("{TAB}{USERNAME}}".to_owned());
        let expanded = expand_refs("{{TAB}}{REF:U@I:1}", resolve).expect("expand");
        let tokens = parse_sequence(&expanded, &ctx()).expect("parse");
        assert_eq!(
            tokens,
            vec![AutotypeToken::Text("{TAB}{TAB}{USERNAME}}".to_owned())],
            "escaped braces must stay literal text, never become keys"
        );
    }

    #[test]
    fn expand_refs_case_insensitive_and_field_codes() {
        let resolve = |spec: RefSpec<'_>| {
            assert!(REF_FIELDS.contains(&spec.field.to_ascii_uppercase()));
            assert!(REF_SEARCH_FIELDS.contains(&spec.search.to_ascii_uppercase()));
            // Placeholder names are case-insensitive but the search text is preserved.
            Some(format!("{}@{}:{}", spec.field, spec.search, spec.text))
        };
        assert_eq!(
            expand_refs("{ref:u@i:abc}", resolve).expect("expand"),
            "u@i:abc"
        );
        assert_eq!(
            expand_refs("{REF:N@T:Notes here}", resolve).expect("expand"),
            "N@T:Notes here"
        );
    }

    #[test]
    fn expand_refs_rejects_malformed_or_unresolved() {
        let never = |_: RefSpec<'_>| None::<String>;
        for bad in ["{REF:U}", "{REF:@I:1}", "{REF:O@I:1}", "{REF:U@X:1}"] {
            let err = expand_refs(bad, never).expect_err("invalid");
            assert!(matches!(err, AutotypeError::InvalidRef(_)), "{bad}");
        }
        // Empty search text is syntactically valid but matches nothing here.
        let err = expand_refs("{REF:U@I:}", never).expect_err("not found");
        assert!(matches!(err, AutotypeError::RefNotFound(_)));
        let err = expand_refs("{REF:P@I:0000}", never).expect_err("not found");
        assert!(matches!(err, AutotypeError::RefNotFound(_)));
        let err = expand_refs("{REF:U@I:1", never).expect_err("unclosed");
        assert!(matches!(err, AutotypeError::UnclosedPlaceholder));
    }

    #[test]
    fn expand_refs_accepts_custom_string_field_names() {
        // Any non-empty target that is not a standard code names a custom
        // string field; the resolver decides whether it exists.
        let resolve = |spec: RefSpec<'_>| match spec.field {
            "PIN" => Some("9999".to_owned()),
            _ => None,
        };
        assert_eq!(
            expand_refs("{REF:PIN@T:Bank}", resolve).expect("expand"),
            "9999"
        );
        // Case-insensitive target codes still parse; unknown custom names
        // surface as RefNotFound, not InvalidRef.
        let err = expand_refs("{REF:Missing@I:46C9}", resolve).expect_err("not found");
        assert!(matches!(err, AutotypeError::RefNotFound(_)));
    }
}
