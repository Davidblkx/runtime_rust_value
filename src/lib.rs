//! A recursive, dynamically typed runtime value for Rust, with a direct Serde bridge.
//!
//! This crate provides [`RRValue`], a dynamically typed value (none, bool, string, integer,
//! float, array or map), along with a custom Serde serializer and deserializer that convert
//! strongly typed Rust values to and from `RRValue` without an intermediate format such as JSON.
//!
//! ```
//! use rr_value::prelude::*;
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Debug, PartialEq, Serialize, Deserialize)]
//! struct Player {
//!     name: String,
//!     hp: i32,
//! }
//!
//! let value = rr_value!({ name: "Ana", hp: 100 });
//! assert_eq!(value.value_path::<i64>("hp"), Some(100));
//!
//! let player: Player = from_value(value.clone()).unwrap();
//! assert_eq!(player, Player { name: "Ana".into(), hp: 100 });
//! assert_eq!(to_value(&player).unwrap(), value);
//! ```

#![warn(missing_docs)]

#[cfg(test)]
mod test_serde;

/// Runs the README examples as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

mod arith;
mod compare;
mod display;
mod into;
mod macros;
mod map;
mod merge;
mod path;
mod rr_str;
mod semantics;
mod str;
mod try_into;
mod value;

pub use rr_str::RRStr;
pub use value::*;

/// Deserialization for `RRValue`.
pub mod de;
/// Error types for `RRValue` operations.
pub mod error;
/// Serialization for `RRValue`.
pub mod ser;

pub use de::from_value;
pub use error::RRValueError;
pub use ser::to_value;

/// Commonly used types, traits, and macros for working with `RRValue`.
pub mod prelude {
    pub use crate::de::from_value;
    pub use crate::error::RRValueError;
    pub use crate::rr_str::RRStr;
    pub use crate::ser::to_value;
    pub use crate::value::RRValue;
    pub use crate::{rr_value, rr_value_key};
}

#[doc(hidden)]
pub mod __private {
    use crate::RRValue;

    /// Conversion used by `rr_value!`, which panics on non-finite floats.
    pub trait MacroInto {
        fn into_rr_value(self) -> RRValue;
    }

    impl<T: Into<RRValue>> MacroInto for T {
        fn into_rr_value(self) -> RRValue {
            self.into()
        }
    }

    impl MacroInto for f64 {
        fn into_rr_value(self) -> RRValue {
            RRValue::try_from(self).expect("rr_value! does not accept NaN or infinity")
        }
    }

    impl MacroInto for f32 {
        fn into_rr_value(self) -> RRValue {
            RRValue::try_from(self).expect("rr_value! does not accept NaN or infinity")
        }
    }
}
