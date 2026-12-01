//! KeePass delay commands and per-replay pacing; no credentials or UI APIs.
use super::{AutotypeError, AutotypeToken};

/// The official global sentinel selects 35ms; its explicit zero means 1ms.
pub(crate) fn default_interval(value: i32) -> u32 {
    if value < 0 {
        35
    } else {
        (value as u32).max(1)
    }
}

/// Parse the two distinct official delay commands before any input begins.
/// Parameter errors are static categories, never source/credential payloads.
pub(crate) fn parse_token(name: &str) -> Result<Option<AutotypeToken>, AutotypeError> {
    let name = name.trim_start();
    let boundary = name.find(char::is_whitespace).unwrap_or(name.len());
    let (command, parameters) = name.split_at(boundary);
    let parse = |value: &str| {
        value
            .trim()
            .parse::<u32>()
            .map_err(|_| AutotypeError::Policy("AUTOTYPE_DELAY_INVALID".into()))
    };
    if command.eq_ignore_ascii_case("DELAY") {
        return Ok(Some(AutotypeToken::Delay(parse(parameters)?)));
    }
    if command
        .get(..6)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("DELAY="))
    {
        // KeePass parses the value in the command name, ignoring extra parameters.
        return Ok(Some(AutotypeToken::SetDelay(parse(&command[6..])?)));
    }
    Ok(None)
}

#[cfg(desktop)]
pub(crate) struct ReplayClock {
    interval: std::time::Duration,
    last_event: Option<std::time::Instant>,
    first_input: bool,
}

#[cfg(desktop)]
impl ReplayClock {
    pub(crate) fn new(value: i32) -> Self {
        Self {
            interval: std::time::Duration::from_millis(u64::from(default_interval(value))),
            last_event: None,
            first_input: true,
        }
    }
    pub(crate) fn set_delay(&mut self, value: u32) {
        // Unlike global zero, the inline command permits a true zero interval.
        self.interval = std::time::Duration::from_millis(u64::from(value));
    }
    pub(crate) fn before_input(&self) -> Option<std::time::Duration> {
        (!self.first_input).then_some(self.interval)
    }
    pub(crate) fn after_tab(&self) -> Option<std::time::Duration> {
        (self.interval < std::time::Duration::from_millis(100)).then_some(self.interval)
    }
    pub(crate) fn remaining(&self, delay: std::time::Duration) -> std::time::Duration {
        delay.saturating_sub(
            self.last_event
                .map_or(std::time::Duration::ZERO, |event| event.elapsed()),
        )
    }
    pub(crate) fn mark_input(&mut self) {
        self.first_input = false;
        self.mark_delay();
    }
    pub(crate) fn mark_delay(&mut self) {
        self.last_event = Some(std::time::Instant::now());
    }
}
