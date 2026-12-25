//! What is typed or received and must not get into logs or `Debug` output.

/// A password, key or code. Its `Debug` says nothing about it.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Secret(pub String);

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// An error as it may be shown: without tokens, and without what was typed.
pub fn safe(error: impl std::fmt::Display, typed: &[&str]) -> String {
    let mut text = rmlib::extra::instances::crash::mask(&error.to_string());
    for secret in typed.iter().filter(|s| !s.is_empty()) {
        text = text.replace(*secret, "<hidden>");
    }
    let text: String = crate::shared::text::clean(&text)
        .chars()
        .take(300)
        .collect();
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_stay_out_of_debug_and_errors() {
        let secret = Secret("hunter2-hunter2".into());
        assert!(!format!("{secret:?}").contains("hunter2"));
        let error = r#"bad {"refresh_token":"M.C123_abcdefghijklmnopqrstuvwxyz"} for hunter2"#;
        let shown = safe(error, &["hunter2"]);
        assert!(!shown.contains("hunter2") && !shown.contains("abcdefghij"));
    }
}
