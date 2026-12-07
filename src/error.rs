use serde::{de, ser};
use std::fmt::Display;

/// Errors that can occur during `RRValue` operations.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum RRValueError {
    /// A generic message error.
    #[error("{0}")]
    Message(String),
    /// Error indicating an unsupported type was encountered.
    #[error("Unsupported type: {0}")]
    UnsupportedType(&'static str),
    /// A value had a different type than the one required.
    #[error("expected {expected}, found {found}")]
    TypeMismatch {
        /// Name of the type that was required.
        expected: &'static str,
        /// Name of the type that was found, see [`RRValue::type_name`](crate::RRValue::type_name).
        found: &'static str,
    },
    /// An integer does not fit in the target type.
    #[error("integer {value} out of range for {target}")]
    OutOfRange {
        /// The offending value.
        value: i128,
        /// Name of the target type.
        target: &'static str,
    },
    /// A division, floor division or remainder had a divisor of `0` or `0.0`.
    #[error("division by zero")]
    DivisionByZero,
    /// A float does not fit in an `i64`, for example the result of `1e300 // 1`.
    #[error("float {0} out of range for integer")]
    IntegerOverflow(f64),
    /// A float is NaN or infinite, which `RRValue` does not allow.
    #[error("non-finite float {0} is not allowed")]
    NonFinite(f64),
    /// Two values cannot be ordered, for example a string and a number.
    #[error("cannot compare {left} with {right}")]
    NotComparable {
        /// Type of the left value.
        left: &'static str,
        /// Type of the right value.
        right: &'static str,
    },
    /// A path string is not valid, see [`RRValue::get_path`](crate::RRValue::get_path).
    #[error("invalid path `{path}`: {reason}")]
    InvalidPath {
        /// The path as written.
        path: String,
        /// What is wrong with it.
        reason: &'static str,
    },
    /// An array index is beyond the end of the array.
    #[error("index {index} out of range for array of length {len}")]
    IndexOutOfRange {
        /// The requested index.
        index: usize,
        /// The length of the array.
        len: usize,
    },
    /// An error located at a path inside a nested value, such as `inner.hp` or `items[2]`.
    #[error("{path}: {source}")]
    At {
        /// Path to the failing value.
        path: String,
        /// The underlying error.
        source: Box<RRValueError>,
    },
}

impl RRValueError {
    /// Builds a [`TypeMismatch`](Self::TypeMismatch) from the value found.
    pub fn mismatch(expected: &'static str, found: &crate::RRValue) -> Self {
        RRValueError::TypeMismatch {
            expected,
            found: found.type_name(),
        }
    }

    /// Prefixes the error's path with a map key.
    pub(crate) fn at_key(self, key: &str) -> Self {
        self.at(key.to_string())
    }

    /// Prefixes the error's path with an array index.
    pub(crate) fn at_index(self, index: usize) -> Self {
        self.at(format!("[{index}]"))
    }

    fn at(self, segment: String) -> Self {
        match self {
            RRValueError::At { path, source } => {
                let sep = if path.starts_with('[') { "" } else { "." };
                RRValueError::At {
                    path: format!("{segment}{sep}{path}"),
                    source,
                }
            }
            other => RRValueError::At {
                path: segment,
                source: Box::new(other),
            },
        }
    }
}

impl ser::Error for RRValueError {
    fn custom<T: Display>(msg: T) -> Self {
        RRValueError::Message(msg.to_string())
    }
}

impl de::Error for RRValueError {
    fn custom<T: Display>(msg: T) -> Self {
        RRValueError::Message(msg.to_string())
    }
}
