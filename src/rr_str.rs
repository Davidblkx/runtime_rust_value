use std::borrow::{Borrow, Cow};
use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// An immutable, cheaply clonable string, used by [`RRValue::String`](crate::RRValue::String).
///
/// Cloning an `RRStr` never copies the text, so values holding strings can be cloned and passed
/// around freely. It dereferences to [`str`], so every `&str` method is available, and it
/// compares, orders and hashes by its contents, like [`String`].
///
/// The internal representation is private and may change in a minor release.
///
/// ```
/// use rr_value::RRStr;
///
/// let s = RRStr::from("hello");
/// let t = s.clone();
/// assert_eq!(t, "hello");
/// assert_eq!(s.len(), 5);
/// assert!(s.starts_with("he"));
/// ```
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RRStr(Arc<str>);

impl RRStr {
    /// Creates a string by copying `s`.
    pub fn new(s: &str) -> Self {
        RRStr(Arc::from(s))
    }

    /// Borrows the text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns whether both strings share the same storage, which means one is a clone of the
    /// other. Equal strings created separately return `false`.
    pub fn ptr_eq(this: &Self, other: &Self) -> bool {
        Arc::ptr_eq(&this.0, &other.0)
    }
}

impl Default for RRStr {
    fn default() -> Self {
        RRStr::new("")
    }
}

impl Deref for RRStr {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for RRStr {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Borrow<str> for RRStr {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RRStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&*self.0, f)
    }
}

impl fmt::Debug for RRStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&*self.0, f)
    }
}

impl From<&str> for RRStr {
    fn from(value: &str) -> Self {
        RRStr::new(value)
    }
}

impl From<&String> for RRStr {
    fn from(value: &String) -> Self {
        RRStr::new(value)
    }
}

impl From<String> for RRStr {
    fn from(value: String) -> Self {
        RRStr(Arc::from(value))
    }
}

impl From<Box<str>> for RRStr {
    fn from(value: Box<str>) -> Self {
        RRStr(Arc::from(value))
    }
}

impl From<Cow<'_, str>> for RRStr {
    fn from(value: Cow<'_, str>) -> Self {
        RRStr::new(&value)
    }
}

impl From<char> for RRStr {
    fn from(value: char) -> Self {
        RRStr::new(value.encode_utf8(&mut [0; 4]))
    }
}

impl From<RRStr> for String {
    fn from(value: RRStr) -> Self {
        value.0.to_string()
    }
}

impl PartialEq<str> for RRStr {
    fn eq(&self, other: &str) -> bool {
        &*self.0 == other
    }
}

impl PartialEq<&str> for RRStr {
    fn eq(&self, other: &&str) -> bool {
        &*self.0 == *other
    }
}

impl PartialEq<String> for RRStr {
    fn eq(&self, other: &String) -> bool {
        *self.0 == **other
    }
}

impl PartialEq<RRStr> for str {
    fn eq(&self, other: &RRStr) -> bool {
        self == &*other.0
    }
}

impl PartialEq<RRStr> for &str {
    fn eq(&self, other: &RRStr) -> bool {
        *self == &*other.0
    }
}

impl PartialEq<RRStr> for String {
    fn eq(&self, other: &RRStr) -> bool {
        **self == *other.0
    }
}

impl Serialize for RRStr {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for RRStr {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RRStrVisitor;

        impl serde::de::Visitor<'_> for RRStrVisitor {
            type Value = RRStr;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a string")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<RRStr, E> {
                Ok(RRStr::new(v))
            }

            fn visit_string<E: serde::de::Error>(self, v: String) -> Result<RRStr, E> {
                Ok(RRStr::from(v))
            }
        }

        deserializer.deserialize_str(RRStrVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::RRStr;
    use std::collections::{BTreeMap, HashMap};

    #[test]
    fn clone_shares_storage() {
        let a = RRStr::from(String::from("abc"));
        let b = a.clone();
        assert!(RRStr::ptr_eq(&a, &b));
        assert!(!RRStr::ptr_eq(&a, &RRStr::from("abc")));
        assert_eq!(a, RRStr::from("abc"));
    }

    #[test]
    fn compares_with_strings() {
        let s = RRStr::from("b");
        assert_eq!(s, "b");
        assert_eq!("b", s);
        assert_eq!(s, String::from("b"));
        assert_eq!(String::from("b"), s);
        let a = RRStr::from("a");
        assert!(a < s);
        assert_eq!(RRStr::default(), "");
        assert_eq!(RRStr::from('é'), "é");
    }

    #[test]
    fn looks_up_by_str() {
        let map = BTreeMap::from([(RRStr::from("k"), 1)]);
        assert_eq!(map.get("k"), Some(&1));
        let map = HashMap::from([(RRStr::from("k"), 1)]);
        assert_eq!(map.get("k"), Some(&1));
    }

    #[test]
    fn formats_like_str() {
        let s = RRStr::from("a\"b");
        assert_eq!(s.to_string(), "a\"b");
        assert_eq!(format!("{s:?}"), "\"a\\\"b\"");
    }

    #[test]
    fn serde_round_trip() {
        let s = RRStr::from("hi");
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(json, "\"hi\"");
        assert_eq!(serde_json::from_str::<RRStr>(&json).unwrap(), s);
        assert_eq!(serde_json::from_str::<RRStr>("\"a\\nb\"").unwrap(), "a\nb");
    }
}
