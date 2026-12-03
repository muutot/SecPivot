//! Bounded special-key repetitions, planned completely before native input.
use super::{AutotypeError, AutotypeToken, SpecialKey};

pub(crate) const MAX_KEY_REPETITIONS: usize = 4096;
pub(crate) const MAX_SEQUENCE_KEY_EVENTS: usize = 16_384;

/// Recognize only fixed key names. Field placeholders remain terminal values;
/// their parameters cannot become a repetition count or a native key command.
pub(crate) fn parse_key(name: &str) -> Result<Option<(SpecialKey, usize)>, AutotypeError> {
    let name = name.trim_start();
    let boundary = name.find(char::is_whitespace).unwrap_or(name.len());
    let (command, parameters) = name.split_at(boundary);
    let Some(key) = SpecialKey::from_name(command) else {
        return Ok(None);
    };
    let parameters = parameters.trim();
    let count = if parameters.is_empty() {
        1
    } else {
        parameters
            .parse::<u32>()
            .map_err(|_| AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_INVALID".into()))?
            as usize
    };
    if count > MAX_KEY_REPETITIONS {
        return Err(AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_LIMIT".into()));
    }
    // Zero repetitions still require a supported command on this platform.
    key.ensure_supported()?;
    Ok(Some((key, count)))
}

pub(crate) fn append_keys(
    tokens: &mut Vec<AutotypeToken>,
    key: SpecialKey,
    count: usize,
    key_events: &mut usize,
) -> Result<(), AutotypeError> {
    let total = key_events
        .checked_add(count)
        .filter(|total| *total <= MAX_SEQUENCE_KEY_EVENTS)
        .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_LIMIT".into()))?;
    tokens
        .try_reserve(count)
        .map_err(|_| AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_LIMIT".into()))?;
    tokens.extend((0..count).map(|_| AutotypeToken::Key(key)));
    *key_events = total;
    Ok(())
}

/// Direct token callers cannot bypass the planner's complete key budget or
/// platform checks. This runs before constructing any native input object.
#[cfg(desktop)]
pub(crate) fn validate_tokens(tokens: &[AutotypeToken]) -> Result<(), AutotypeError> {
    let mut key_events = 0usize;
    for token in tokens {
        if let AutotypeToken::Key(key) = token {
            key.ensure_supported()?;
            key_events += 1;
            if key_events > MAX_SEQUENCE_KEY_EVENTS {
                return Err(AutotypeError::Policy("AUTOTYPE_KEY_REPEAT_LIMIT".into()));
            }
        }
    }
    Ok(())
}
