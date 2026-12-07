use crate::RRValue;

impl RRValue {
    /// Returns `true` if this value is structurally equal to `value` after converting it into a
    /// [`RRValue`].
    ///
    /// This is strict Rust equality (`==`), not script equality: `1` does not match `1.0`, and
    /// truthiness is not considered. See [`RRValue::loose_eq`] for script semantics.
    pub fn is_value(&self, value: impl Into<RRValue>) -> bool {
        self.is(&value.into())
    }

    /// Returns `true` if this value is structurally equal to `value`.
    ///
    /// Same as `self == value`; see [`RRValue::is_value`].
    pub fn is(&self, value: &RRValue) -> bool {
        self == value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_value() {
        let value = RRValue::String("hello".into());
        assert!(value.is_value("hello"));

        let value = RRValue::Bool(true);
        assert!(value.is_value(true));
    }
}
