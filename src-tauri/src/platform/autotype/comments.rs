//! Sequence comments are syntax, never commands or credential references.

use super::AutotypeError;

/// KeePass {C:...} comments allow balanced nested braces. Doubled opening
/// braces retain literal text, including escaped values produced by REF.
pub(crate) fn split_sequence_comments(
    input: &str,
    collect: bool,
) -> Result<(String, Vec<String>), AutotypeError> {
    let bytes = input.as_bytes();
    let mut output = String::with_capacity(input.len());
    let mut comments = Vec::new();
    let mut copied = 0;
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'{' && bytes.get(index + 1) == Some(&b'{') {
            index += 2;
            continue;
        }
        if bytes[index] == b'{'
            && matches!(bytes.get(index + 1), Some(b'C' | b'c'))
            && bytes.get(index + 2) == Some(&b':')
        {
            let body = index + 3;
            let mut end = body;
            let mut depth = 1usize;
            while end < bytes.len() {
                match bytes[end] {
                    b'{' => depth += 1,
                    b'}' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                end += 1;
            }
            if depth != 0 {
                return Err(AutotypeError::UnclosedPlaceholder);
            }
            output.push_str(&input[copied..index]);
            if collect {
                comments.push(input[body..end].to_owned());
            }
            index = end + 1;
            copied = index;
        } else {
            index += 1;
        }
    }
    output.push_str(&input[copied..]);
    Ok((output, comments))
}

/// KeePass shows important (!-prefixed) comments when any exist; otherwise all.
/// Display remains raw and does not resolve REF or read entry fields.
pub(crate) fn preferred_comments(comments: &[String]) -> String {
    let important = comments.iter().any(|comment| comment.starts_with('!'));
    comments
        .iter()
        .filter_map(|comment| {
            if important {
                comment.strip_prefix('!')
            } else {
                Some(comment.as_str())
            }
        })
        .collect::<Vec<_>>()
        .join(" - ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_comments_are_case_insensitive_raw_and_never_commands() {
        for (input, stripped, comments) in [
            (
                "{USERNAME}{C:plain}{TAB}{PASSWORD}",
                "{USERNAME}{TAB}{PASSWORD}",
                vec!["plain"],
            ),
            (
                "a{c:nested {REF:P@I:invalid} {ENTER}}b",
                "ab",
                vec!["nested {REF:P@I:invalid} {ENTER}"],
            ),
            (
                "{C:}{C:!important}{C:other}",
                "",
                vec!["", "!important", "other"],
            ),
            ("界{C:中😀文}終", "界終", vec!["中😀文"]),
            ("a{C:outer {C:inner}}b", "ab", vec!["outer {C:inner}"]),
        ] {
            let (actual, found) = split_sequence_comments(input, true).unwrap();
            assert_eq!(actual, stripped);
            assert_eq!(found, comments);
            assert_eq!(
                split_sequence_comments(input, false).unwrap(),
                (stripped.into(), vec![])
            );
        }
    }

    #[test]
    fn comments_preserve_literal_doubled_braces_and_refuse_unclosed_input() {
        for input in [
            "{{C:literal}}",
            "{{C:{REF:P@I:invalid}}}",
            "text{{C:literal}}rest",
        ] {
            assert_eq!(
                split_sequence_comments(input, true).unwrap(),
                (input.into(), vec![])
            );
        }
        for input in ["{C:", "a{C:unfinished", "{C:outer {nested}", "{C:ok}{C:bad"] {
            assert!(matches!(
                split_sequence_comments(input, true),
                Err(AutotypeError::UnclosedPlaceholder)
            ));
        }
    }

    #[test]
    fn important_comments_replace_ordinary_comments_without_expansion() {
        for (comments, expected) in [
            (vec![], ""),
            (vec!["one", "two"], "one - two"),
            (
                vec!["ordinary", "!first", "!!second", "!"],
                "first - !second - ",
            ),
            (
                vec![" !ordinary", "{REF:P@I:invalid}"],
                " !ordinary - {REF:P@I:invalid}",
            ),
        ] {
            assert_eq!(
                preferred_comments(&comments.into_iter().map(str::to_owned).collect::<Vec<_>>()),
                expected
            );
        }
    }

    #[test]
    fn raw_comment_subset_matches_the_exact_official_remove_comments_body() {
        let oracle: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../tests/fixtures/otp-comments-oracle.json"
        ))
        .unwrap();
        let mut compatible = 0;
        for row in oracle["comments"].as_array().unwrap() {
            if row["compatible"] != true {
                continue;
            }
            let (sequence, found) =
                split_sequence_comments(row["input"].as_str().unwrap(), true).unwrap();
            assert_eq!(sequence, row["stripped"].as_str().unwrap());
            assert_eq!(serde_json::to_value(&found).unwrap(), row["comments"]);
            assert_eq!(preferred_comments(&found), row["display"].as_str().unwrap());
            compatible += 1;
        }
        assert_eq!(compatible, 11);
        assert_eq!(oracle["contextCompilation"], false);
    }
}
