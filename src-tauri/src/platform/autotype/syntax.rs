//! One bounded parser for validation and complete interactive sequence plans.
use super::modifiers::ModifierState;
use super::picking::ReplayStep;
use super::{AutotypeContext, AutotypeError, AutotypeToken};
use zeroize::Zeroizing;

const MAX_TEXT_BYTES: usize = 256 * 1024;
pub(crate) const MAX_TOKEN_EVENTS: usize = 65_536;
const MAX_GROUP_DEPTH: usize = 64;

fn invalid() -> AutotypeError {
    AutotypeError::Policy("AUTOTYPE_MODIFIER_SYNTAX".into())
}
fn limit() -> AutotypeError {
    AutotypeError::Policy("AUTOTYPE_SEQUENCE_LIMIT".into())
}

/// Escapes emitted by the value compiler do not consume the source's
/// placeholder budget. They remain literal even inside modifier groups.
pub(crate) fn is_literal_escape(name: &str) -> bool {
    matches!(name, "^" | "+" | "%" | "~" | "(" | ")" | "{" | "}")
}

struct Planner<'a> {
    context: &'a AutotypeContext,
    interactive: bool,
    steps: Vec<ReplayStep>,
    groups: Vec<ModifierState>,
    emitted_modifiers: ModifierState,
    text_bytes: usize,
    token_events: usize,
    key_events: usize,
    placeholders: usize,
    merge_text: bool,
}

impl Planner<'_> {
    fn reserve_events(&mut self, count: usize) -> Result<(), AutotypeError> {
        self.token_events = self
            .token_events
            .checked_add(count)
            .filter(|total| *total <= MAX_TOKEN_EVENTS)
            .ok_or_else(limit)?;
        Ok(())
    }

    fn tokens(&mut self) -> &mut Vec<AutotypeToken> {
        if !matches!(self.steps.last(), Some(ReplayStep::Tokens(_))) {
            self.steps.push(ReplayStep::Tokens(Vec::new()));
        }
        match self.steps.last_mut().expect("added token step") {
            ReplayStep::Tokens(tokens) => tokens,
            ReplayStep::Pick(_, _) => unreachable!("token step"),
        }
    }

    fn push(&mut self, token: AutotypeToken) -> Result<(), AutotypeError> {
        self.reserve_events(1)?;
        self.tokens().push(token);
        self.merge_text = false;
        Ok(())
    }

    fn effective_modifiers(&self) -> ModifierState {
        self.groups
            .iter()
            .fold(ModifierState::NONE, |state, next| state.combine(*next))
    }

    fn begin_atom(&mut self) -> Result<(), AutotypeError> {
        let required = self.effective_modifiers();
        self.set_modifiers(required)
    }

    fn set_modifiers(&mut self, required: ModifierState) -> Result<(), AutotypeError> {
        if required != self.emitted_modifiers {
            self.push(AutotypeToken::Modifiers(required))?;
            self.emitted_modifiers = required;
        }
        Ok(())
    }

    fn end_atom(&mut self) {
        *self.groups.last_mut().expect("root modifier scope") = ModifierState::NONE;
    }

    fn append_scalar(&mut self, scalar: char) -> Result<(), AutotypeError> {
        if scalar == '\0' {
            return Err(invalid());
        }
        self.text_bytes = self
            .text_bytes
            .checked_add(scalar.len_utf8())
            .filter(|total| *total <= MAX_TEXT_BYTES)
            .ok_or_else(limit)?;
        if self.merge_text {
            if let Some(AutotypeToken::Text(text)) = self.tokens().last_mut() {
                text.push(scalar);
                return Ok(());
            }
        }
        self.push(AutotypeToken::Text(scalar.to_string()))?;
        self.merge_text = true;
        Ok(())
    }

    fn scalar(&mut self, scalar: char) -> Result<(), AutotypeError> {
        self.begin_atom()?;
        self.append_scalar(scalar)?;
        self.end_atom();
        Ok(())
    }

    fn key(&mut self, key: super::SpecialKey, count: usize) -> Result<(), AutotypeError> {
        if count != 0 {
            self.begin_atom()?;
            self.reserve_events(count)?;
            let mut keys = Vec::new();
            super::keys::append_keys(&mut keys, key, count, &mut self.key_events)?;
            self.tokens().append(&mut keys);
            self.merge_text = false;
        }
        self.end_atom();
        Ok(())
    }

    fn placeholder(&mut self, name: &str) -> Result<(), AutotypeError> {
        if name.eq_ignore_ascii_case("CLEARFIELD") {
            // Match SprEngine's fixed {HOME}+({END}){BKSP}{DELAY 50}
            // replacement inside this planner, retaining the surrounding
            // scopes and budgets. Never reinterpret a returned field value.
            self.placeholder("HOME")?;
            let pending = self.groups.last_mut().expect("root modifier scope");
            *pending = pending.combine(ModifierState::SHIFT);
            if self.groups.len() > MAX_GROUP_DEPTH {
                return Err(limit());
            }
            self.groups.push(ModifierState::NONE);
            self.placeholder("END")?;
            self.groups.pop();
            self.end_atom();
            self.placeholder("BKSP")?;
            self.placeholder("DELAY 50")?;
            return Ok(());
        }
        if !is_literal_escape(name) {
            self.placeholders += 1;
            if self.placeholders > 1024 {
                return Err(limit());
            }
        }
        if super::picking::is_internal(name) {
            let spec = super::picking::decode(name)?;
            self.begin_atom()?;
            let before = self.effective_modifiers();
            self.end_atom();
            let following = self.effective_modifiers();
            if self.interactive {
                self.reserve_events(1)?;
                let change = (before != following).then_some(following);
                self.steps.push(ReplayStep::Pick(spec, change));
                if change.is_some() {
                    self.reserve_events(1)?;
                    self.emitted_modifiers = following;
                }
                self.merge_text = false;
            } else {
                // Validation never obtains a selection or reveals its source.
                self.push(AutotypeToken::Text(String::new()))?;
                self.set_modifiers(following)?;
            }
            return Ok(());
        }
        if let Some(delay) = super::timing::parse_token(name)? {
            self.begin_atom()?;
            self.push(delay)?;
            self.end_atom();
            return Ok(());
        }
        if let Some((key, count)) = super::keys::parse_key(name)? {
            return self.key(key, count);
        }
        let context = self.context;
        let value = match name.to_ascii_uppercase().as_str() {
            "USERNAME" | "USER" => Some(context.username.as_str()),
            "PASSWORD" | "PASS" => Some(context.password.as_str()),
            "TITLE" => Some(context.title.as_str()),
            "URL" => Some(context.url.as_str()),
            "NOTES" => Some(context.notes.as_str()),
            _ => None,
        };
        if let Some(value) = value {
            // Context values are already terminal text. A prefix outside a
            // group affects their first scalar, exactly as prior expansion.
            if value.contains('\0') {
                return Err(invalid());
            }
            self.text_bytes = self
                .text_bytes
                .checked_add(value.len())
                .filter(|total| *total <= MAX_TEXT_BYTES)
                .ok_or_else(limit)?;
            self.begin_atom()?;
            let first_modifiers = self.effective_modifiers();
            self.end_atom();
            if first_modifiers == self.effective_modifiers() || value.is_empty() {
                self.push(AutotypeToken::Text(value.to_owned()))?;
            } else if let Some(first) = value.chars().next() {
                self.push(AutotypeToken::Text(first.to_string()))?;
                self.begin_atom()?;
                if first.len_utf8() < value.len() {
                    self.push(AutotypeToken::Text(value[first.len_utf8()..].to_owned()))?;
                }
            }
            return Ok(());
        }
        let name = name.trim_start();
        let boundary = name.find(char::is_whitespace).unwrap_or(name.len());
        let (command, parameter) = name.split_at(boundary);
        let mut characters = command.chars();
        let Some(scalar) = characters.next().filter(|_| characters.next().is_none()) else {
            return Err(AutotypeError::UnknownPlaceholder(name.to_owned()));
        };
        let parameter = parameter.trim();
        let count = if parameter.is_empty() {
            1
        } else {
            parameter
                .parse::<u32>()
                .map_err(|_| AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_INVALID".into()))?
                as usize
        };
        if count > super::keys::MAX_KEY_REPETITIONS {
            return Err(AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_LIMIT".into()));
        }
        if count != 0 {
            self.begin_atom()?;
            for _ in 0..count {
                self.append_scalar(scalar)?;
            }
        }
        self.end_atom();
        Ok(())
    }
}

pub(crate) fn plan(
    sequence: &str,
    context: &AutotypeContext,
    interactive: bool,
) -> Result<Vec<ReplayStep>, AutotypeError> {
    if sequence.len() > MAX_TEXT_BYTES {
        return Err(limit());
    }
    let filtered = Zeroizing::new(super::comments::split_sequence_comments(sequence, false)?.0);
    let mut planner = Planner {
        context,
        interactive,
        steps: Vec::new(),
        groups: vec![ModifierState::NONE],
        emitted_modifiers: ModifierState::NONE,
        text_bytes: 0,
        token_events: 0,
        key_events: 0,
        placeholders: 0,
        merge_text: false,
    };
    let mut chars = filtered.chars().peekable();
    while let Some(scalar) = chars.next() {
        match scalar {
            '^' | '+' | '%' => {
                let flag = match scalar {
                    '^' => ModifierState::CONTROL,
                    '+' => ModifierState::SHIFT,
                    _ => ModifierState::ALT,
                };
                let current = planner.groups.last_mut().expect("root scope");
                *current = current.combine(flag);
            }
            '(' => {
                if planner.groups.len() > MAX_GROUP_DEPTH {
                    return Err(limit());
                }
                planner.groups.push(ModifierState::NONE);
            }
            ')' => {
                if planner.groups.len() == 1 || !planner.groups.last().expect("scope").is_empty() {
                    return Err(invalid());
                }
                planner.groups.pop();
                planner.end_atom();
            }
            '~' => planner.key(super::SpecialKey::Enter, 1)?,
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                // Keep doubled braces and additionally accept official {{ }.
                if chars.peek() == Some(&'}') {
                    chars.next();
                }
                planner.scalar('{')?;
            }
            '{' => {
                // The first inner char is part of the name, including '}' in
                // the official literal closing-brace escape {}}.
                let first = chars.next().ok_or(AutotypeError::UnclosedPlaceholder)?;
                if first == '}' && chars.peek() != Some(&'}') {
                    planner.placeholder("")?;
                    continue;
                }
                let mut name = Zeroizing::new(first.to_string());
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
                planner.placeholder(&name)?;
            }
            '}' => {
                if chars.peek() == Some(&'}') {
                    chars.next();
                }
                planner.scalar('}')?;
            }
            _ => planner.scalar(scalar)?,
        }
    }
    if planner.groups.len() != 1 || !planner.groups[0].is_empty() {
        return Err(invalid());
    }
    planner.set_modifiers(ModifierState::NONE)?;
    if planner.steps.len() > 2048 {
        return Err(limit());
    }
    Ok(planner.steps)
}

#[cfg(test)]
#[path = "syntax_batch_tests.rs"]
mod tests;
