use crate::RRValue;
use crate::error::RRValueError;

/// One parsed segment of a path.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Segment {
    text: String,
    /// Quoted segments are always map keys, never array indices.
    quoted: bool,
}

impl Segment {
    fn index(&self) -> Option<usize> {
        if self.quoted || self.text.is_empty() || !self.text.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        self.text.parse().ok()
    }

    fn render(&self) -> String {
        if self.quoted {
            format!("{:?}", self.text)
        } else {
            self.text.clone()
        }
    }
}

fn invalid(path: &str, reason: &'static str) -> RRValueError {
    RRValueError::InvalidPath {
        path: path.to_string(),
        reason,
    }
}

/// Parses a path such as `a.list.0."my.key"` into segments.
fn parse(path: &str) -> Result<Vec<Segment>, RRValueError> {
    let mut segments = Vec::new();
    let mut chars = path.chars().peekable();

    loop {
        let mut text = String::new();
        let quoted = chars.peek() == Some(&'"');
        if quoted {
            chars.next();
            loop {
                match chars.next() {
                    None => return Err(invalid(path, "unterminated quote")),
                    Some('"') => break,
                    Some('\\') => match chars.next() {
                        Some(c @ ('"' | '\\')) => text.push(c),
                        _ => return Err(invalid(path, "unknown escape in quoted segment")),
                    },
                    Some(c) => text.push(c),
                }
            }
            if !matches!(chars.peek(), None | Some('.')) {
                return Err(invalid(path, "expected `.` after a quoted segment"));
            }
        } else {
            while let Some(&c) = chars.peek() {
                if c == '.' {
                    break;
                }
                if c == '"' {
                    return Err(invalid(path, "quote inside an unquoted segment"));
                }
                text.push(c);
                chars.next();
            }
            if text.is_empty() {
                return Err(invalid(path, "empty segment"));
            }
        }
        segments.push(Segment { text, quoted });
        match chars.next() {
            None => return Ok(segments),
            Some('.') => {}
            Some(_) => unreachable!("segments end at `.` or the end of the path"),
        }
    }
}

fn located(prefix: &[Segment], source: RRValueError) -> RRValueError {
    if prefix.is_empty() {
        return source;
    }
    let path = prefix
        .iter()
        .map(Segment::render)
        .collect::<Vec<_>>()
        .join(".");
    RRValueError::At {
        path,
        source: Box::new(source),
    }
}

impl RRValue {
    /// Returns the value at `path`, if it exists.
    ///
    /// # Path syntax
    ///
    /// Segments are separated by `.`. On a map a segment is a key; on an array it is a
    /// zero-based index, so `list.0` is the first element. A segment containing a dot or other
    /// special characters is quoted, as in `a."my.key".b`, and a quoted segment is always a key,
    /// never an index. The empty key is `""`. Empty segments (`""` or `a..b`) are invalid
    /// paths, which return `None` here and an error from [`set_path`](Self::set_path).
    pub fn get_path(&self, path: &str) -> Option<&RRValue> {
        let mut current = self;
        for segment in parse(path).ok()? {
            current = match current {
                RRValue::Map(map) => map.get(&segment.text)?,
                RRValue::Array(array) => array.get(segment.index()?)?,
                _ => return None,
            };
        }
        Some(current)
    }

    /// Returns a mutable reference to the value at `path`, using the syntax of
    /// [`get_path`](Self::get_path).
    pub fn get_path_mut(&mut self, path: &str) -> Option<&mut RRValue> {
        let mut current = self;
        for segment in parse(path).ok()? {
            current = match current {
                RRValue::Map(map) => map.get_mut(&segment.text)?,
                RRValue::Array(array) => array.get_mut(segment.index()?)?,
                _ => return None,
            };
        }
        Some(current)
    }

    /// Sets the value at `path`, using the syntax of [`get_path`](Self::get_path).
    ///
    /// Missing maps along the way are created, and `None` counts as missing, so it is replaced by
    /// a map. Array indices must already exist: an array is never extended.
    ///
    /// # Errors
    ///
    /// Returns [`RRValueError::InvalidPath`] for a malformed path. Otherwise the error is
    /// located at the offending segment: [`RRValueError::TypeMismatch`] if a scalar is in the
    /// way, or [`RRValueError::IndexOutOfRange`] if an index does not exist.
    pub fn set_path<T: Into<RRValue>>(&mut self, path: &str, value: T) -> Result<(), RRValueError> {
        let segments = parse(path)?;
        let mut current = self;
        for (i, segment) in segments.iter().enumerate() {
            let before = &segments[..i];
            if current.is_none() {
                *current = RRValue::empty_map();
            }
            let is_last = i + 1 == segments.len();
            let next = match current {
                RRValue::Map(map) => {
                    if is_last {
                        map.insert(segment.text.clone(), value.into());
                        return Ok(());
                    }
                    map.entry(segment.text.clone()).or_insert(RRValue::None)
                }
                RRValue::Array(array) => {
                    let len = array.len();
                    let index = segment.index().ok_or_else(|| {
                        located(
                            before,
                            RRValueError::TypeMismatch {
                                expected: "map",
                                found: "array",
                            },
                        )
                    })?;
                    let slot = array.get_mut(index).ok_or_else(|| {
                        located(before, RRValueError::IndexOutOfRange { index, len })
                    })?;
                    if is_last {
                        *slot = value.into();
                        return Ok(());
                    }
                    slot
                }
                other => {
                    return Err(located(
                        before,
                        RRValueError::mismatch("map or array", other),
                    ));
                }
            };
            current = next;
        }
        unreachable!("parse returns at least one segment")
    }
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    #[test]
    fn get_nested_and_arrays() {
        let v = rr_value!({a: {b: [10, {c: 3}]}, "x.y": 1, "0": "zero", "": "empty"});
        assert_eq!(v.get_path("a.b.0"), Some(&RRValue::Int(10)));
        assert_eq!(v.get_path("a.b.1.c"), Some(&RRValue::Int(3)));
        assert_eq!(v.get_path("a.b.2"), None);
        assert_eq!(v.get_path("a.b.-1"), None);
        assert_eq!(v.get_path("a.b.x"), None);
        // numeric map keys are still keys
        assert_eq!(v.get_path("0"), Some(&RRValue::from("zero")));
        // quoted segments
        assert_eq!(v.get_path("\"x.y\""), Some(&RRValue::Int(1)));
        assert_eq!(v.get_path("\"\""), Some(&RRValue::from("empty")));
        // a quoted segment is never an index
        assert_eq!(v.get_path("a.b.\"0\""), None);
        // scalar in the way
        assert_eq!(v.get_path("x.y"), None);
    }

    #[test]
    fn invalid_paths() {
        let v = rr_value!({a: 1, "": 2});
        for p in ["", "a..b", ".a", "a.", "\"a", "a\"b", "\"a\"b", "\"a\\q\""] {
            assert_eq!(v.get_path(p), None, "{p:?}");
            assert!(
                matches!(
                    RRValue::empty_map().set_path(p, 1),
                    Err(RRValueError::InvalidPath { .. })
                ),
                "{p:?}"
            );
        }
        assert_eq!(v.get_path("\"\""), Some(&RRValue::Int(2)));
    }

    #[test]
    fn quoted_escapes() {
        let mut v = RRValue::empty_map();
        v.set_path("\"a\\\"b\".\"c\\\\d\"", 1).unwrap();
        assert_eq!(v.get_path("\"a\\\"b\".\"c\\\\d\""), Some(&RRValue::Int(1)));
        assert_eq!(
            v.get("a\"b").and_then(|m| m.get("c\\d")),
            Some(&RRValue::Int(1))
        );
    }

    #[test]
    fn set_creates_and_replaces_none() {
        let mut v = rr_value!({a: RRValue::None});
        v.set_path("a.b", 1).unwrap();
        assert_eq!(v, rr_value!({a: {b: 1}}));
        v.set_path("x.y.z", true).unwrap();
        assert_eq!(v.get_path("x.y.z"), Some(&RRValue::Bool(true)));
        v.set_path("\"k.1\".n", 2).unwrap();
        assert_eq!(v.get_path("\"k.1\".n"), Some(&RRValue::Int(2)));
        let mut root = RRValue::None;
        root.set_path("a", 1).unwrap();
        assert_eq!(root, rr_value!({a: 1}));
    }

    #[test]
    fn set_into_arrays() {
        let mut v = rr_value!({list: [1, {n: 1}, RRValue::None]});
        v.set_path("list.0", 5).unwrap();
        v.set_path("list.1.n", 6).unwrap();
        v.set_path("list.2.k", 7).unwrap();
        assert_eq!(v, rr_value!({list: [5, {n: 6}, {k: 7}]}));
    }

    #[test]
    fn set_errors() {
        let mut v = rr_value!({a: 1, list: [1]});
        let err = v.set_path("a.b", 1).unwrap_err();
        assert_eq!(err.to_string(), "a: expected map or array, found integer");
        let err = v.set_path("list.3", 1).unwrap_err();
        assert_eq!(
            err.to_string(),
            "list: index 3 out of range for array of length 1"
        );
        let err = v.set_path("list.x.y", 1).unwrap_err();
        assert_eq!(err.to_string(), "list: expected map, found array");
        let err = v.set_path("a..b", 1).unwrap_err();
        assert_eq!(err.to_string(), "invalid path `a..b`: empty segment");
        let err = RRValue::Int(1).set_path("a", 1).unwrap_err();
        assert_eq!(err.to_string(), "expected map or array, found integer");
        // nothing was changed by the failures
        assert_eq!(v, rr_value!({a: 1, list: [1]}));
    }

    #[test]
    fn get_path_mut_works() {
        let mut v = rr_value!({a: [1, 2]});
        *v.get_path_mut("a.1").unwrap() = RRValue::Int(9);
        assert_eq!(v, rr_value!({a: [1, 9]}));
        assert!(v.get_path_mut("a.5").is_none());
    }
}
