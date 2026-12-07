use std::fmt::Display;

use super::RRValue;

impl Display for RRValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RRValue::None => Ok(()),
            RRValue::Bool(b) => write!(f, "{}", b),
            RRValue::String(s) => write!(f, "{}", s),
            RRValue::Int(i) => write!(f, "{}", i),
            RRValue::Float(v) => write!(f, "{:?}", v),
            RRValue::Array(a) => {
                write!(f, "[")?;
                for (i, item) in a.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", item)?;
                }
                write!(f, "]")
            }
            RRValue::Map(m) => {
                write!(f, "{{")?;
                for (i, (key, value)) in m.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}: {}", key, value)?;
                }
                write!(f, "}}")
            }
        }
    }
}

impl RRValue {
    /// Renders the value for authors, in the IDE and logs.
    ///
    /// Unlike [`Display`], which is meant for players, strings are quoted and `None` is spelled out,
    /// so `["a, b", "c"]` stays unambiguous.
    pub fn to_debug_text(&self) -> String {
        match self {
            RRValue::None => "None".to_string(),
            RRValue::String(s) => format!("{:?}", s.as_ref()),
            RRValue::Array(a) => {
                let items: Vec<String> = a.iter().map(RRValue::to_debug_text).collect();
                format!("[{}]", items.join(", "))
            }
            RRValue::Map(m) => {
                let items: Vec<String> = m
                    .iter()
                    .map(|(k, v)| format!("{k:?}: {}", v.to_debug_text()))
                    .collect();
                format!("{{{}}}", items.join(", "))
            }
            other => other.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    #[test]
    fn player_text() {
        let cases = [
            (RRValue::None, ""),
            (RRValue::Bool(false), "false"),
            (RRValue::Int(1), "1"),
            (RRValue::Float(1.0), "1.0"),
            (RRValue::Float(2.5), "2.5"),
            (RRValue::Float(-0.5), "-0.5"),
            (RRValue::from("Olá"), "Olá"),
            (rr_value!(["a, b", "c"]), "[a, b, c]"),
            (rr_value!({a: 1.0, b: [1, 2]}), "{a: 1.0, b: [1, 2]}"),
        ];
        for (v, expected) in cases {
            assert_eq!(v.to_string(), expected);
            assert_eq!(&*v.to_text(), expected);
        }
    }

    #[test]
    fn author_text() {
        let cases = [
            (RRValue::None, "None"),
            (RRValue::Int(1), "1"),
            (RRValue::Float(1.0), "1.0"),
            (RRValue::from("a\"b"), "\"a\\\"b\""),
            (rr_value!(["a, b", "c"]), "[\"a, b\", \"c\"]"),
            (
                rr_value!({a: RRValue::None, "b c": [true]}),
                "{\"a\": None, \"b c\": [true]}",
            ),
        ];
        for (v, expected) in cases {
            assert_eq!(v.to_debug_text(), expected);
        }
    }

    #[test]
    fn string_len_counts_chars() {
        assert_eq!(RRValue::from("Olá").len(), 3);
        assert_eq!(RRValue::from("日本").len(), 2);
        assert!(RRValue::from("").is_empty());
    }
}
