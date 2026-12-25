//! A line of text being edited.

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Input {
    pub(crate) text: String,
    /// The cursor, in bytes; always on a character boundary.
    pub(crate) at: usize,
}

/// Never the text: it may be a password.
impl std::fmt::Debug for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Input({} bytes)", self.text.len())
    }
}

impl<T: Into<String>> From<T> for Input {
    fn from(text: T) -> Self {
        let text = text.into();
        Self {
            at: text.len(),
            text,
        }
    }
}

impl Input {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// The text before and after the cursor.
    pub fn parts(&self) -> (&str, &str) {
        self.text.split_at(self.at)
    }

    pub fn insert(&mut self, text: &str) {
        for c in text.chars().filter(|c| !c.is_control()) {
            self.text.insert(self.at, c);
            self.at += c.len_utf8();
        }
    }

    pub(crate) fn left(&self) -> usize {
        let before = self.text[..self.at].chars().next_back();
        self.at - before.map_or(0, char::len_utf8)
    }
}
