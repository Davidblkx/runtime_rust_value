use super::{RRStr, RRValue};

impl RRValue {
    /// Converts the value to text, the same as [`Display`](std::fmt::Display).
    ///
    /// For a string this is a clone that shares the text instead of copying it.
    pub fn to_text(&self) -> RRStr {
        match self {
            RRValue::String(s) => s.clone(),
            _ => RRStr::from(self.to_string()),
        }
    }
}
