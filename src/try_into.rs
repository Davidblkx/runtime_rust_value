use super::RRValue;
use crate::RRStr;
use crate::error::RRValueError;
use std::collections::{BTreeMap, HashMap};

impl TryFrom<RRValue> for () {
    type Error = RRValueError;
    fn try_from(value: RRValue) -> Result<Self, Self::Error> {
        match value {
            RRValue::None => Ok(()),
            other => Err(RRValueError::mismatch("none", &other)),
        }
    }
}

impl TryFrom<RRValue> for bool {
    type Error = RRValueError;
    fn try_from(value: RRValue) -> Result<Self, Self::Error> {
        match value {
            RRValue::Bool(b) => Ok(b),
            other => Err(RRValueError::mismatch("bool", &other)),
        }
    }
}

impl TryFrom<RRValue> for String {
    type Error = RRValueError;
    fn try_from(value: RRValue) -> Result<Self, Self::Error> {
        match value {
            RRValue::String(s) => Ok(s.into()),
            other => Err(RRValueError::mismatch("string", &other)),
        }
    }
}

impl TryFrom<RRValue> for RRStr {
    type Error = RRValueError;
    fn try_from(value: RRValue) -> Result<Self, Self::Error> {
        match value {
            RRValue::String(s) => Ok(s),
            other => Err(RRValueError::mismatch("string", &other)),
        }
    }
}

macro_rules! impl_try_from_int {
    ($($t:ty),*) => {
        $(
            impl TryFrom<RRValue> for $t {
                type Error = RRValueError;
                fn try_from(value: RRValue) -> Result<Self, Self::Error> {
                    match value {
                        RRValue::Int(n) => n.try_into().map_err(|_| RRValueError::OutOfRange { value: n as i128, target: stringify!($t) }),
                        other => Err(RRValueError::mismatch("integer", &other)),
                    }
                }
            }
        )*
    };
}

impl_try_from_int!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

macro_rules! impl_try_from_float {
    ($($t:ty),*) => {
        $(
            impl TryFrom<RRValue> for $t {
                type Error = RRValueError;
                fn try_from(value: RRValue) -> Result<Self, Self::Error> {
                    match value {
                        RRValue::Float(n) => {
                            let n = n as $t;
                            if n.is_finite() {
                                Ok(n)
                            } else {
                                Err(RRValueError::NonFinite(n as f64))
                            }
                        }
                        // Also allow casting from Int to Float since scripts often treat them interchangeably
                        RRValue::Int(n) => Ok(n as $t),
                        other => Err(RRValueError::mismatch("float", &other)),
                    }
                }
            }
        )*
    };
}

impl_try_from_float!(f32, f64);

impl<T: TryFrom<RRValue, Error = RRValueError>> TryFrom<RRValue> for Vec<T> {
    type Error = RRValueError;
    fn try_from(value: RRValue) -> Result<Self, Self::Error> {
        match value {
            RRValue::Array(a) => a
                .into_iter()
                .enumerate()
                .map(|(i, v)| T::try_from(v).map_err(|e| e.at_index(i)))
                .collect(),
            other => Err(RRValueError::mismatch("array", &other)),
        }
    }
}

impl TryFrom<RRValue> for BTreeMap<String, RRValue> {
    type Error = RRValueError;
    fn try_from(value: RRValue) -> Result<Self, Self::Error> {
        match value {
            RRValue::Map(m) => Ok(m),
            other => Err(RRValueError::mismatch("map", &other)),
        }
    }
}

impl TryFrom<RRValue> for HashMap<String, RRValue> {
    type Error = RRValueError;
    fn try_from(value: RRValue) -> Result<Self, Self::Error> {
        match value {
            RRValue::Map(m) => Ok(m.into_iter().collect()),
            other => Err(RRValueError::mismatch("map", &other)),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    #[test]
    fn test_vec_conversions() {
        let v: RRValue = vec![1i32, 2, 3].into();
        assert_eq!(v, rr_value!([1, 2, 3]));
        assert_eq!(v.value::<Vec<i32>>(), Some(vec![1, 2, 3]));

        let nested = vec![vec!["a".to_string()], vec![]];
        let v: RRValue = nested.clone().into();
        assert_eq!(v.value::<Vec<Vec<String>>>(), Some(nested));
    }

    #[test]
    fn test_vec_conversion_error_path() {
        let v = rr_value!([1, "x"]);
        let err = Vec::<i32>::try_from(v).unwrap_err();
        assert_eq!(err.to_string(), "[1]: expected integer, found string");
    }

    #[test]
    fn test_isize_and_none() {
        assert_eq!(RRValue::from(-3isize), RRValue::Int(-3));
        assert_eq!(RRValue::Int(-3).value::<isize>(), Some(-3));
        assert_eq!(rr_value!(None), RRValue::None);
        assert_eq!(rr_value!(vec![1, 2]), rr_value!([1, 2]));
    }
}
