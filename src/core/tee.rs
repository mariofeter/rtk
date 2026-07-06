//! Output-recovery hints over the recall store.

use crate::core::retriever::{self, Stored, MIN_FAILURE_BYTES};

const RECALL_UNAVAILABLE_HINT: &str =
    "[recall unavailable — rtk proxy <command> to bypass filtering]";

pub fn tee_and_hint(raw: &str, command_slug: &str, exit_code: i32) -> Option<String> {
    if exit_code == 0 || raw.len() < MIN_FAILURE_BYTES {
        return None;
    }
    match retriever::store(raw.as_bytes(), command_slug, exit_code, 1) {
        Stored::Saved(s) => Some(format!("[full output: rtk recall {}]", s.hash)),
        Stored::Unavailable => Some(RECALL_UNAVAILABLE_HINT.to_string()),
        Stored::Empty => None,
    }
}

pub fn force_tee_hint(content: &str, command_slug: &str) -> Option<String> {
    match retriever::store(content.as_bytes(), command_slug, 0, 1) {
        Stored::Saved(s) => Some(format!("[full output: rtk recall {}]", s.hash)),
        Stored::Unavailable => Some(RECALL_UNAVAILABLE_HINT.to_string()),
        Stored::Empty => None,
    }
}

pub fn force_tee_tail_hint(
    content: &str,
    command_slug: &str,
    line_offset: usize,
) -> Option<String> {
    match retriever::store(content.as_bytes(), command_slug, 0, line_offset) {
        Stored::Saved(s) => Some(format!(
            "[+{} hidden: rtk recall {}]",
            s.hidden_lines, s.hash
        )),
        Stored::Unavailable => Some(RECALL_UNAVAILABLE_HINT.to_string()),
        Stored::Empty => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tee_and_hint_skips_success() {
        let big = "x".repeat(1000);
        assert!(tee_and_hint(&big, "cmd", 0).is_none());
    }

    #[test]
    fn test_tee_and_hint_skips_tiny_failure() {
        assert!(tee_and_hint("tiny", "cmd", 1).is_none());
    }

    #[test]
    fn test_force_tee_hint_skips_empty() {
        assert!(force_tee_hint("", "cmd").is_none());
    }

    #[test]
    fn test_force_tee_tail_hint_skips_empty() {
        assert!(force_tee_tail_hint("", "cmd", 5).is_none());
    }
}
