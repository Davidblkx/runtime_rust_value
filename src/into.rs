use super::{RRStr, RRValue};
use crate::error::RRValueError;
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
};

impl From<()> for RRValue {
    fn from(_: ()) -> Self {
        RRValue::None
    }
}

impl From<bool> for RRValue {
    fn from(value: bool) -> Self {
        RRValue::Bool(value)
    }
}

impl From<RRStr> for RRValue {
    fn from(value: RRStr) -> Self {
        RRValue::String(value)
    }
}

impl From<String> for RRValue {
    fn from(value: String) -> Self {
        RRValue::String(RRStr::from(value))
    }
}

impl From<&str> for RRValue {
    fn from(value: &str) -> Self {
        RRValue::String(RRStr::new(value))
    }
}

impl From<Cow<'_, str>> for RRValue {
    fn from(value: Cow<'_, str>) -> Self {
        RRValue::String(RRStr::from(value))
    }
}

macro_rules! impl_from_int {
    ($($t:ty),*) => {
        $(
            impl From<$t> for RRValue {
                fn from(value: $t) -> Self {
                    RRValue::Int(value as i64)
                }
            }
        )*
    };
}

impl_from_int!(i8, i16, i32, i64, isize, u8, u16, u32);

macro_rules! impl_try_from_wide_int {
    ($($t:ty),*) => {
        $(
            impl TryFrom<$t> for RRValue {
                type Error = RRValueError;
                fn try_from(value: $t) -> Result<Self, Self::Error> {
                    i64::try_from(value)
                        .map(RRValue::Int)
                        .map_err(|_| RRValueError::OutOfRange {
                            value: value as i128,
                            target: "i64",
                        })
                }
            }
        )*
    };
}

impl_try_from_wide_int!(u64, usize);

macro_rules! impl_try_from_float {
    ($($t:ty),*) => {
        $(
            impl TryFrom<$t> for RRValue {
                type Error = RRValueError;
                fn try_from(value: $t) -> Result<Self, Self::Error> {
                    let value = value as f64;
                    if value.is_finite() {
                        Ok(RRValue::Float(value))
                    } else {
                        Err(RRValueError::NonFinite(value))
                    }
                }
            }
        )*
    };
}

impl_try_from_float!(f32, f64);

impl<T: Into<RRValue>> From<Vec<T>> for RRValue {
    fn from(value: Vec<T>) -> Self {
        RRValue::Array(value.into_iter().map(Into::into).collect())
    }
}

impl From<BTreeMap<String, RRValue>> for RRValue {
    fn from(value: BTreeMap<String, RRValue>) -> Self {
        RRValue::Map(value)
    }
}

impl From<HashMap<String, RRValue>> for RRValue {
    fn from(value: HashMap<String, RRValue>) -> Self {
        RRValue::Map(value.into_iter().collect())
    }
}

impl From<Option<RRValue>> for RRValue {
    fn from(value: Option<RRValue>) -> Self {
        match value {
            Some(value) => value,
            None => RRValue::None,
        }
    }
}
