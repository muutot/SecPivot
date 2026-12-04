//! SecPivot's bounded pattern estimate; this is not KeePass's quality algorithm.
//! Password units and dynamic-programming buffers wipe before release.
use super::quick_find::Budget;
use zeroize::Zeroizing;

const MAX_UNITS: usize = 256;
// A small, independently maintained policy list. No external corpus is shipped.
// Position encodes this model's guess ordering, not measured population frequency.
const COMMON: &[&str] = &[
    "password",
    "123456",
    "qwerty",
    "admin",
    "welcome",
    "letmein",
    "login",
    "secret",
    "passw0rd",
    "iloveyou",
    "abc123",
    "monkey",
    "dragon",
    "master",
    "hello",
    "test",
    "guest",
    "root",
    "user",
    "default",
    "changeme",
    "trustno1",
    "sunshine",
    "football",
    "baseball",
    "princess",
    "superman",
    "computer",
    "internet",
    "security",
    "access",
    "freedom",
    "whatever",
    "love",
    "summer",
    "winter",
    "spring",
    "autumn",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
    "january",
    "february",
    "march",
    "april",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];
const KEY_ROWS: &[&[u8]] = &[b"1234567890", b"qwertyuiop", b"asdfghjkl", b"zxcvbnm"];

fn category(unit: u16) -> u8 {
    match unit {
        97..=122 => 1,
        65..=90 => 2,
        48..=57 => 4,
        32..=126 => 8,
        _ => 16,
    }
}
fn alphabet(mask: u8) -> f64 {
    let mut size = 0u32;
    for (flag, count) in [(1, 26), (2, 26), (4, 10), (8, 33), (16, 65_441)] {
        if mask & flag != 0 {
            size += count;
        }
    }
    f64::from(size.max(1))
}
fn fold(unit: u16) -> u16 {
    match unit {
        65..=90 => unit + 32,
        48 => 111,      // 0 -> o
        49 | 33 => 105, // 1 / ! -> i
        51 => 101,      // 3 -> e
        52 | 64 => 97,  // 4 / @ -> a
        53 | 36 => 115, // 5 / $ -> s
        55 => 116,      // 7 -> t
        _ => unit,
    }
}

/// Match one exact ASCII word, with explicit case/leet costs; no copies.
fn variant_cost(
    units: &[u16],
    word: &str,
    rank: usize,
    budget: &mut Budget<'_>,
) -> Result<Option<f64>, String> {
    budget.step(0)?;
    if units.len() != word.len() {
        return Ok(None);
    }
    let mut upper = 0usize;
    let mut leet = 0usize;
    for (&unit, &expected) in units.iter().zip(word.as_bytes()) {
        budget.step(0)?;
        if unit == u16::from(expected) {
            continue;
        }
        if (65..=90).contains(&unit) && unit + 32 == u16::from(expected) {
            upper += 1;
        } else if fold(unit) == u16::from(expected) {
            leet += 1;
        } else {
            return Ok(None);
        }
    }
    let casing = if upper == 0 {
        0.0
    } else if upper == units.len() || (upper == 1 && (65..=90).contains(&units[0])) {
        1.0
    } else {
        (units.len() as f64).log2() + upper as f64
    };
    Ok(Some(
        ((rank + 2) as f64).log2() + casing + leet as f64 * 1.5,
    ))
}
fn word_cost(units: &[u16], budget: &mut Budget<'_>) -> Result<Option<f64>, String> {
    let mut best: Option<f64> = None;
    for (rank, word) in COMMON.iter().enumerate() {
        if let Some(cost) = variant_cost(units, word, rank, budget)? {
            best = Some(best.map_or(cost, |previous| previous.min(cost)));
        }
    }
    Ok(best)
}

fn intrinsic_cost(units: &[u16], budget: &mut Budget<'_>) -> Result<f64, String> {
    let mut mask = 0;
    for &unit in units {
        budget.step(0)?;
        mask |= category(unit);
    }
    let mut cost = units.len() as f64 * alphabet(mask).log2();
    if let Some(word) = word_cost(units, budget)? {
        cost = cost.min(word);
    }
    if units.len() >= 3 {
        let delta = i32::from(units[1]) - i32::from(units[0]);
        let mut sequence = true;
        for pair in units.windows(2) {
            budget.step(0)?;
            if i32::from(pair[1]) - i32::from(pair[0]) != delta {
                sequence = false;
                break;
            }
        }
        if sequence {
            cost = cost.min(
                alphabet(category(units[0])).log2()
                    + (units.len() as f64).log2()
                    + (f64::from(delta.unsigned_abs()) + 1.0).log2()
                    + 1.0,
            );
        }
        let mut number = 0.0;
        let mut zeros = 0usize;
        let mut numeric = true;
        for &unit in units {
            budget.step(0)?;
            if !(48..=57).contains(&unit) {
                numeric = false;
                break;
            }
            if number == 0.0 && unit == 48 {
                zeros += 1;
            }
            number = number * 10.0 + f64::from(unit - 48);
        }
        if numeric {
            cost = cost.min((number + 1.0).log2() + ((zeros + 1) as f64).log2() + 2.0);
        }
    }
    Ok(cost)
}

/// Minimum-cost segmentation of this model's literal and pattern alternatives.
/// The result is a heuristic bit estimate; it is not a cracking-time promise.
pub(super) fn estimate_quality(password: &str, budget: &mut Budget<'_>) -> Result<u32, String> {
    let mut units = Zeroizing::new(Vec::with_capacity(MAX_UNITS));
    let mut mask = 0u8;
    for unit in password.encode_utf16() {
        budget.step(2)?;
        if units.len() == MAX_UNITS {
            return Err("PASSWORD_QUALITY_FIND_LIMIT".into());
        }
        units.push(unit);
        mask |= category(unit);
    }
    if units.is_empty() {
        return Ok(0);
    }
    let literal = alphabet(mask).log2();
    let mut costs = Zeroizing::new(vec![f64::INFINITY; units.len() + 1]);
    costs[0] = 0.0;
    for start in 0..units.len() {
        budget.step(0)?;
        let before = costs[start];
        costs[start + 1] = costs[start + 1].min(before + literal);
        // Exact word candidates do not need to scan every possible substring.
        for (rank, word) in COMMON.iter().enumerate() {
            let end = start + word.len();
            budget.step(0)?;
            if end > units.len() {
                continue;
            }
            // Ordinary exact matching is also retained for words containing digits.
            if let Some(cost) = variant_cost(&units[start..end], word, rank, budget)? {
                costs[end] = costs[end].min(before + cost + 2.0);
            }
        }
        // Every constant-difference prefix is an alternative, including repeats.
        if start + 2 < units.len() {
            let delta = i32::from(units[start + 1]) - i32::from(units[start]);
            for end in start + 3..=units.len() {
                budget.step(0)?;
                if i32::from(units[end - 1]) - i32::from(units[end - 2]) != delta {
                    break;
                }
                let cost = alphabet(category(units[start])).log2()
                    + ((end - start) as f64).log2()
                    + (f64::from(delta.unsigned_abs()) + 1.0).log2()
                    + 1.0;
                costs[end] = costs[end].min(before + cost + 2.0);
            }
        }
        // Decimal runs use magnitude and leading zeros, never formatted values.
        let mut number = 0.0;
        let mut zeros = 0usize;
        for end in start + 1..=units.len() {
            budget.step(0)?;
            let unit = units[end - 1];
            if !(48..=57).contains(&unit) {
                break;
            }
            if number == 0.0 && unit == 48 {
                zeros += 1;
            }
            number = number * 10.0 + f64::from(unit - 48);
            if end - start >= 3 {
                let cost = (number + 1.0).log2() + ((zeros + 1) as f64).log2() + 2.0;
                costs[end] = costs[end].min(before + cost + 2.0);
            }
        }
        // Contiguous keyboard rows, either direction, including case variants.
        for row in KEY_ROWS {
            for index in 0..row.len() {
                for reverse in [false, true] {
                    let mut uppercase = 0usize;
                    for offset in 0..row.len() {
                        budget.step(0)?;
                        let target = if reverse {
                            index.checked_sub(offset)
                        } else {
                            index.checked_add(offset).filter(|&i| i < row.len())
                        };
                        let Some(target) = target else { break };
                        let Some(&unit) = units.get(start + offset) else {
                            break;
                        };
                        let lower = if (65..=90).contains(&unit) {
                            uppercase += 1;
                            unit + 32
                        } else {
                            unit
                        };
                        if lower != u16::from(row[target]) {
                            break;
                        }
                        if offset >= 2 {
                            let cost = (row.len() as f64).log2()
                                + ((offset + 1) as f64).log2()
                                + 2.0
                                + if uppercase == 0 { 0.0 } else { 1.0 };
                            let end = start + offset + 1;
                            costs[end] = costs[end].min(before + cost + 2.0);
                        }
                    }
                }
            }
        }
        // Repeated substrings use a bounded intrinsic base cost and count cost.
        for period in 1..=(units.len() - start) / 2 {
            let mut end = start + period;
            while end < units.len() {
                budget.step(0)?;
                if units[end] != units[start + (end - start) % period] {
                    break;
                }
                end += 1;
            }
            let repeats = (end - start) / period;
            if repeats < 2 {
                continue;
            }
            let base = intrinsic_cost(&units[start..start + period], budget)?;
            for count in 2..=repeats {
                budget.step(0)?;
                let end = start + period * count;
                costs[end] = costs[end].min(before + base + (count as f64).log2() + 4.0);
            }
        }
    }
    budget.step(0)?;
    let cost = costs[units.len()].min(units.len() as f64 * literal);
    if !cost.is_finite() || !(0.0..=4096.0).contains(&cost) {
        return Err("PASSWORD_QUALITY_FIND_UNAVAILABLE".into());
    }
    Ok(cost.ceil() as u32)
}
