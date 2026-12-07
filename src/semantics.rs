use std::cmp::Ordering;

use crate::RRValue;
use crate::error::RRValueError;

const TWO_POW_63: f64 = 9_223_372_036_854_775_808.0;

/// Exact comparison of an integer with a finite float.
fn cmp_int_float(i: i64, f: f64) -> Ordering {
    if f >= TWO_POW_63 {
        return Ordering::Less;
    }
    if f < -TWO_POW_63 {
        return Ordering::Greater;
    }
    match i.cmp(&(f.trunc() as i64)) {
        Ordering::Equal => {
            let fract = f.fract();
            if fract > 0.0 {
                Ordering::Less
            } else if fract < 0.0 {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        }
        other => other,
    }
}

impl RRValue {
    /// Returns whether a script treats this value as true.
    ///
    /// `None`, `false`, `0`, `0.0`, `""`, `[]` and `{}` are false; everything else is true.
    pub fn is_truthy(&self) -> bool {
        match self {
            RRValue::None => false,
            RRValue::Bool(b) => *b,
            RRValue::Int(i) => *i != 0,
            RRValue::Float(f) => *f != 0.0,
            RRValue::String(s) => !s.is_empty(),
            RRValue::Array(a) => !a.is_empty(),
            RRValue::Map(m) => !m.is_empty(),
        }
    }

    /// The equality scripts use: like `==`, but `Int(1)` equals `Float(1.0)`, also inside
    /// arrays and maps.
    ///
    /// `PartialEq` stays strict, so `Int(1) != Float(1.0)` for Rust code.
    pub fn loose_eq(&self, other: &RRValue) -> bool {
        match (self, other) {
            (RRValue::Int(i), RRValue::Float(f)) | (RRValue::Float(f), RRValue::Int(i)) => {
                cmp_int_float(*i, *f) == Ordering::Equal
            }
            (RRValue::Array(a), RRValue::Array(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.loose_eq(y))
            }
            (RRValue::Map(a), RRValue::Map(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .all(|(k, x)| b.get(k).is_some_and(|y| x.loose_eq(y)))
            }
            (a, b) => a == b,
        }
    }

    /// The ordering scripts use for `<`, `>` and friends.
    ///
    /// Integers and floats compare with each other, and strings compare with strings.
    /// Any other pairing, including two booleans, arrays or maps, is an error.
    ///
    /// # Errors
    ///
    /// Returns [`RRValueError::NotComparable`] for pairings that cannot be ordered.
    pub fn compare(&self, other: &RRValue) -> Result<Ordering, RRValueError> {
        match (self, other) {
            (RRValue::Int(a), RRValue::Int(b)) => Ok(a.cmp(b)),
            (RRValue::Float(a), RRValue::Float(b)) => {
                a.partial_cmp(b).ok_or(RRValueError::NonFinite(f64::NAN))
            }
            (RRValue::Int(a), RRValue::Float(b)) => Ok(cmp_int_float(*a, *b)),
            (RRValue::Float(a), RRValue::Int(b)) => Ok(cmp_int_float(*b, *a).reverse()),
            (RRValue::String(a), RRValue::String(b)) => Ok(a.cmp(b)),
            (a, b) => Err(RRValueError::NotComparable {
                left: a.type_name(),
                right: b.type_name(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;
    use std::cmp::Ordering::*;

    #[test]
    fn truthiness_table() {
        let falsy = [
            RRValue::None,
            RRValue::Bool(false),
            RRValue::Int(0),
            RRValue::Float(0.0),
            RRValue::Float(-0.0),
            RRValue::from(""),
            rr_value!([]),
            rr_value!({}),
        ];
        let truthy = [
            RRValue::Bool(true),
            RRValue::Int(-1),
            RRValue::Float(0.1),
            RRValue::from("0"),
            rr_value!([RRValue::None]),
            rr_value!({a: RRValue::None}),
        ];
        for v in falsy {
            assert!(!v.is_truthy(), "{v:?}");
        }
        for v in truthy {
            assert!(v.is_truthy(), "{v:?}");
        }
    }

    #[test]
    fn loose_equality() {
        assert!(RRValue::Int(1).loose_eq(&RRValue::Float(1.0)));
        assert!(RRValue::Float(1.0).loose_eq(&RRValue::Int(1)));
        assert!(RRValue::Int(0).loose_eq(&RRValue::Float(-0.0)));
        assert!(!RRValue::Int(1).loose_eq(&RRValue::Float(1.5)));
        assert!(!RRValue::Int(1).loose_eq(&RRValue::from("1")));
        assert!(!RRValue::Int(1).loose_eq(&RRValue::Bool(true)));
        assert!(rr_value!([1, {a: 2.0}]).loose_eq(&rr_value!([1.0, {a: 2}])));
        assert!(!rr_value!([1]).loose_eq(&rr_value!([1, 2])));
        assert!(!rr_value!({a: 1}).loose_eq(&rr_value!({b: 1})));
        // exact beyond 2^53
        assert!(!RRValue::Int(i64::MAX).loose_eq(&RRValue::Float(9_223_372_036_854_775_808.0)));
        assert!(RRValue::Int(1 << 53).loose_eq(&RRValue::Float(9_007_199_254_740_992.0)));
        // strict equality is unchanged
        assert_ne!(RRValue::Int(1), RRValue::Float(1.0));
    }

    #[test]
    fn ordering() {
        let ok = [
            (RRValue::Int(1), RRValue::Int(2), Less),
            (RRValue::Float(2.5), RRValue::Float(2.5), Equal),
            (RRValue::Int(1), RRValue::Float(1.5), Less),
            (RRValue::Float(1.5), RRValue::Int(1), Greater),
            (RRValue::Int(2), RRValue::Float(2.0), Equal),
            (RRValue::Int(-2), RRValue::Float(-1.5), Less),
            (RRValue::Int(i64::MAX), RRValue::Float(f64::MAX), Less),
            (RRValue::Int(i64::MIN), RRValue::Float(f64::MIN), Greater),
            (RRValue::from("a"), RRValue::from("b"), Less),
            (RRValue::from("b"), RRValue::from("a"), Greater),
        ];
        for (a, b, expected) in ok {
            assert_eq!(a.compare(&b).unwrap(), expected, "{a:?} vs {b:?}");
        }
        let err = [
            (RRValue::from("a"), RRValue::Int(1)),
            (RRValue::Bool(true), RRValue::Bool(false)),
            (RRValue::None, RRValue::None),
            (rr_value!([1]), rr_value!([2])),
            (rr_value!({a: 1}), rr_value!({a: 2})),
        ];
        for (a, b) in err {
            assert!(
                matches!(a.compare(&b), Err(RRValueError::NotComparable { .. })),
                "{a:?} vs {b:?}"
            );
        }
        assert_eq!(
            RRValue::from("a")
                .compare(&RRValue::Int(1))
                .unwrap_err()
                .to_string(),
            "cannot compare string with integer"
        );
    }

    #[test]
    fn non_finite_floats_rejected() {
        for f in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(RRValue::try_from(f).is_err());
            assert!(crate::to_value(f).is_err());
        }
        assert!(RRValue::try_from(f32::NAN).is_err());
        assert!(crate::to_value(f32::INFINITY).is_err());
        assert_eq!(RRValue::try_from(1.5f32).unwrap(), RRValue::Float(1.5));
        // a float that is finite as f64 but not as f32
        assert!(crate::from_value::<f32>(RRValue::Float(1e300)).is_err());
        assert!(f32::try_from(RRValue::Float(1e300)).is_err());
        assert_eq!(f64::try_from(RRValue::Float(1e300)).unwrap(), 1e300);
        assert_eq!(
            RRValue::try_from(f64::NAN).unwrap_err().to_string(),
            "non-finite float NaN is not allowed"
        );
    }

    #[test]
    #[should_panic(expected = "does not accept NaN")]
    fn macro_panics_on_nan() {
        let _ = rr_value!(f64::NAN);
    }
}
