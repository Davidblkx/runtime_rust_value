//! Checked arithmetic for the script operators `-`, `*`, `/`, `//`, `%` and unary `-`.
//!
//! Unlike `+` (see [`std::ops::Add`] on [`RRValue`]), these operators are strictly numeric:
//! any non-numeric operand is a [`RRValueError::TypeMismatch`], and a float result that is not
//! finite is a [`RRValueError::NonFinite`] error instead of being saturated.

use crate::RRValue;
use crate::error::RRValueError;

/// `2^63` as a float: the smallest float that does not fit in an `i64`.
const TWO_POW_63: f64 = 9_223_372_036_854_775_808.0;

/// A numeric operand.
#[derive(Clone, Copy)]
enum Num {
    Int(i64),
    Float(f64),
}

impl Num {
    fn of(value: &RRValue) -> Result<Num, RRValueError> {
        match value {
            RRValue::Int(i) => Ok(Num::Int(*i)),
            RRValue::Float(f) => Ok(Num::Float(*f)),
            other => Err(RRValueError::mismatch("number", other)),
        }
    }

    fn as_f64(self) -> f64 {
        match self {
            Num::Int(i) => i as f64,
            Num::Float(f) => f,
        }
    }

    fn is_zero(self) -> bool {
        match self {
            Num::Int(i) => i == 0,
            Num::Float(f) => f == 0.0,
        }
    }
}

/// Reads both operands as numbers, reporting the left one first.
fn nums(lhs: &RRValue, rhs: &RRValue) -> Result<(Num, Num), RRValueError> {
    Ok((Num::of(lhs)?, Num::of(rhs)?))
}

/// Wraps a float result, rejecting NaN and infinity.
fn finite(f: f64) -> Result<RRValue, RRValueError> {
    if f.is_finite() {
        Ok(RRValue::Float(f))
    } else {
        Err(RRValueError::NonFinite(f))
    }
}

/// Floor division of two integers, assuming `b != 0` and not `i64::MIN / -1`.
fn floor_div(a: i64, b: i64) -> i64 {
    let q = a / b;
    if a % b != 0 && ((a < 0) != (b < 0)) {
        q - 1
    } else {
        q
    }
}

impl RRValue {
    /// The script `-` operator.
    ///
    /// `Int - Int` saturates at the `i64` limits; if either side is a float, the result is a
    /// float.
    ///
    /// # Errors
    ///
    /// [`RRValueError::TypeMismatch`] if either side is not a number, and
    /// [`RRValueError::NonFinite`] if a float result overflows.
    pub fn checked_sub(&self, rhs: &RRValue) -> Result<RRValue, RRValueError> {
        match nums(self, rhs)? {
            (Num::Int(a), Num::Int(b)) => Ok(RRValue::Int(a.saturating_sub(b))),
            (a, b) => finite(a.as_f64() - b.as_f64()),
        }
    }

    /// The script `*` operator.
    ///
    /// `Int * Int` saturates at the `i64` limits; if either side is a float, the result is a
    /// float.
    ///
    /// # Errors
    ///
    /// [`RRValueError::TypeMismatch`] if either side is not a number, and
    /// [`RRValueError::NonFinite`] if a float result overflows.
    pub fn checked_mul(&self, rhs: &RRValue) -> Result<RRValue, RRValueError> {
        match nums(self, rhs)? {
            (Num::Int(a), Num::Int(b)) => Ok(RRValue::Int(a.saturating_mul(b))),
            (a, b) => finite(a.as_f64() * b.as_f64()),
        }
    }

    /// The script `/` operator: float division for any pair of numbers.
    ///
    /// The result is always a float, so `5 / 2` is `2.5` and `4 / 2` is `2.0`. Use
    /// [`checked_int_div`](Self::checked_int_div) for integer division.
    ///
    /// # Errors
    ///
    /// [`RRValueError::TypeMismatch`] if either side is not a number,
    /// [`RRValueError::DivisionByZero`] if the divisor is `0` or `0.0`, and
    /// [`RRValueError::NonFinite`] if the result overflows.
    pub fn checked_div(&self, rhs: &RRValue) -> Result<RRValue, RRValueError> {
        let (a, b) = nums(self, rhs)?;
        if b.is_zero() {
            return Err(RRValueError::DivisionByZero);
        }
        finite(a.as_f64() / b.as_f64())
    }

    /// The script `//` operator: division rounded down to an integer.
    ///
    /// The result is always an integer and rounds towards negative infinity, so `5 // 2` is `2`,
    /// `-5 // 2` is `-3` and `5.5 // 2` is `2`. `i64::MIN // -1` saturates to `i64::MAX`.
    ///
    /// # Errors
    ///
    /// [`RRValueError::TypeMismatch`] if either side is not a number,
    /// [`RRValueError::DivisionByZero`] if the divisor is `0` or `0.0`,
    /// [`RRValueError::NonFinite`] if a float quotient overflows, and
    /// [`RRValueError::IntegerOverflow`] if a float quotient does not fit in an `i64`.
    pub fn checked_int_div(&self, rhs: &RRValue) -> Result<RRValue, RRValueError> {
        let (a, b) = nums(self, rhs)?;
        if b.is_zero() {
            return Err(RRValueError::DivisionByZero);
        }
        match (a, b) {
            (Num::Int(i64::MIN), Num::Int(-1)) => Ok(RRValue::Int(i64::MAX)),
            (Num::Int(a), Num::Int(b)) => Ok(RRValue::Int(floor_div(a, b))),
            (a, b) => {
                let q = (a.as_f64() / b.as_f64()).floor();
                if !q.is_finite() {
                    Err(RRValueError::NonFinite(q))
                } else if !(-TWO_POW_63..TWO_POW_63).contains(&q) {
                    Err(RRValueError::IntegerOverflow(q))
                } else {
                    Ok(RRValue::Int(q as i64))
                }
            }
        }
    }

    /// The script `%` operator: the remainder of a division.
    ///
    /// The remainder takes the sign of the left side, like Rust's `%`: `7 % 3` is `1` and
    /// `-7 % 3` is `-1`. `Int % Int` is an integer (`i64::MIN % -1` is `0`); if either side is a
    /// float, the result is a float.
    ///
    /// # Errors
    ///
    /// [`RRValueError::TypeMismatch`] if either side is not a number, and
    /// [`RRValueError::DivisionByZero`] if the divisor is `0` or `0.0`.
    pub fn checked_rem(&self, rhs: &RRValue) -> Result<RRValue, RRValueError> {
        let (a, b) = nums(self, rhs)?;
        if b.is_zero() {
            return Err(RRValueError::DivisionByZero);
        }
        match (a, b) {
            (Num::Int(a), Num::Int(b)) => Ok(RRValue::Int(a.wrapping_rem(b))),
            (a, b) => finite(a.as_f64() % b.as_f64()),
        }
    }

    /// The script unary `-` operator.
    ///
    /// Integers saturate, so `-i64::MIN` is `i64::MAX`.
    ///
    /// # Errors
    ///
    /// [`RRValueError::TypeMismatch`] if the value is not a number.
    pub fn checked_neg(&self) -> Result<RRValue, RRValueError> {
        match Num::of(self)? {
            Num::Int(i) => Ok(RRValue::Int(i.saturating_neg())),
            Num::Float(f) => Ok(RRValue::Float(-f)),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    fn i(n: i64) -> RRValue {
        RRValue::Int(n)
    }

    fn f(n: f64) -> RRValue {
        RRValue::Float(n)
    }

    type Op = fn(&RRValue, &RRValue) -> Result<RRValue, RRValueError>;

    const OPS: [(&str, Op); 5] = [
        ("-", RRValue::checked_sub),
        ("*", RRValue::checked_mul),
        ("/", RRValue::checked_div),
        ("//", RRValue::checked_int_div),
        ("%", RRValue::checked_rem),
    ];

    fn check(op: Op, a: RRValue, b: RRValue, expected: RRValue) {
        let got = op(&a, &b).unwrap_or_else(|e| panic!("{a:?} op {b:?}: {e}"));
        assert_eq!(got, expected, "{a:?} op {b:?}");
    }

    #[test]
    fn subtraction() {
        let op: Op = RRValue::checked_sub;
        check(op, i(5), i(3), i(2));
        check(op, i(3), i(5), i(-2));
        check(op, i(5), f(0.5), f(4.5));
        check(op, f(5.5), i(1), f(4.5));
        check(op, f(1.5), f(0.25), f(1.25));
        check(op, i(i64::MIN), i(1), i(i64::MIN));
        check(op, i(i64::MAX), i(-1), i(i64::MAX));
        assert_eq!(
            f(-f64::MAX).checked_sub(&f(f64::MAX)),
            Err(RRValueError::NonFinite(f64::NEG_INFINITY))
        );
    }

    #[test]
    fn multiplication() {
        let op: Op = RRValue::checked_mul;
        check(op, i(6), i(7), i(42));
        check(op, i(-6), i(7), i(-42));
        check(op, i(2), f(1.5), f(3.0));
        check(op, f(1.5), i(-2), f(-3.0));
        check(op, f(0.5), f(0.5), f(0.25));
        check(op, i(i64::MAX), i(2), i(i64::MAX));
        check(op, i(i64::MIN), i(2), i(i64::MIN));
        check(op, i(i64::MIN), i(-1), i(i64::MAX));
        assert_eq!(
            f(1e300).checked_mul(&f(1e300)),
            Err(RRValueError::NonFinite(f64::INFINITY))
        );
        assert_eq!(
            i(i64::MAX).checked_mul(&f(f64::MAX)),
            Err(RRValueError::NonFinite(f64::INFINITY))
        );
    }

    #[test]
    fn division() {
        let op: Op = RRValue::checked_div;
        check(op, i(5), i(2), f(2.5));
        check(op, i(4), i(2), f(2.0));
        check(op, i(-5), i(2), f(-2.5));
        check(op, i(5), f(0.5), f(10.0));
        check(op, f(5.0), i(4), f(1.25));
        check(op, f(1.0), f(4.0), f(0.25));
        assert_eq!(
            f(f64::MAX).checked_div(&f(0.5)),
            Err(RRValueError::NonFinite(f64::INFINITY))
        );
    }

    #[test]
    fn floor_division() {
        let op: Op = RRValue::checked_int_div;
        check(op, i(5), i(2), i(2));
        check(op, i(-5), i(2), i(-3));
        check(op, i(5), i(-2), i(-3));
        check(op, i(-5), i(-2), i(2));
        check(op, i(4), i(2), i(2));
        check(op, i(-4), i(2), i(-2));
        check(op, f(5.5), i(2), i(2));
        check(op, f(-5.5), i(2), i(-3));
        check(op, i(7), f(2.0), i(3));
        check(op, f(7.5), f(2.5), i(3));
        check(op, i(i64::MIN), i(-1), i(i64::MAX));
        check(op, i(i64::MIN), i(1), i(i64::MIN));
        check(op, i(i64::MIN), i(2), i(i64::MIN / 2));
        check(op, f(-9_223_372_036_854_775_808.0), i(1), i(i64::MIN));
        assert_eq!(
            f(1e300).checked_int_div(&i(1)),
            Err(RRValueError::IntegerOverflow(1e300))
        );
        assert_eq!(
            f(9_223_372_036_854_775_808.0).checked_int_div(&i(1)),
            Err(RRValueError::IntegerOverflow(9_223_372_036_854_775_808.0))
        );
        assert_eq!(
            f(f64::MAX).checked_int_div(&f(0.5)),
            Err(RRValueError::NonFinite(f64::INFINITY))
        );
    }

    #[test]
    fn remainder() {
        let op: Op = RRValue::checked_rem;
        check(op, i(7), i(3), i(1));
        check(op, i(-7), i(3), i(-1));
        check(op, i(7), i(-3), i(1));
        check(op, i(6), i(3), i(0));
        check(op, i(i64::MIN), i(-1), i(0));
        check(op, f(7.5), i(2), f(1.5));
        check(op, i(7), f(2.5), f(2.0));
        check(op, f(-7.5), f(2.0), f(-1.5));
    }

    #[test]
    fn negation() {
        assert_eq!(i(5).checked_neg(), Ok(i(-5)));
        assert_eq!(i(-5).checked_neg(), Ok(i(5)));
        assert_eq!(i(0).checked_neg(), Ok(i(0)));
        assert_eq!(i(i64::MIN).checked_neg(), Ok(i(i64::MAX)));
        assert_eq!(i(i64::MAX).checked_neg(), Ok(i(-i64::MAX)));
        assert_eq!(f(1.5).checked_neg(), Ok(f(-1.5)));
        assert_eq!(f(f64::MAX).checked_neg(), Ok(f(-f64::MAX)));
        for v in [RRValue::None, RRValue::Bool(true), RRValue::from("1")] {
            assert!(
                matches!(v.checked_neg(), Err(RRValueError::TypeMismatch { .. })),
                "{v:?}"
            );
        }
        assert_eq!(
            RRValue::from("x").checked_neg().unwrap_err().to_string(),
            "expected number, found string"
        );
    }

    #[test]
    fn division_by_zero() {
        let divisions = &OPS[2..];
        for (name, op) in divisions {
            for a in [i(5), i(0), f(5.0), f(-0.0)] {
                for b in [i(0), f(0.0), f(-0.0)] {
                    assert_eq!(
                        op(&a, &b),
                        Err(RRValueError::DivisionByZero),
                        "{a:?} {name} {b:?}"
                    );
                }
            }
        }
        assert_eq!(RRValueError::DivisionByZero.to_string(), "division by zero");
    }

    #[test]
    fn non_numeric_operands() {
        let others = [
            RRValue::None,
            RRValue::Bool(true),
            RRValue::from("1"),
            rr_value!([1]),
            rr_value!({a: 1}),
        ];
        for (name, op) in OPS {
            for other in &others {
                for (a, b) in [(other, &i(1)), (&i(1), other), (other, other)] {
                    let err = op(a, b).unwrap_err();
                    assert_eq!(
                        err,
                        RRValueError::TypeMismatch {
                            expected: "number",
                            found: other.type_name(),
                        },
                        "{a:?} {name} {b:?}"
                    );
                }
            }
        }
        // The left side is reported first.
        assert_eq!(
            RRValue::Bool(true).checked_sub(&RRValue::from("x")),
            Err(RRValueError::mismatch("number", &RRValue::Bool(true)))
        );
        // A non-numeric dividend is reported before a zero divisor.
        assert!(matches!(
            RRValue::None.checked_div(&i(0)),
            Err(RRValueError::TypeMismatch { .. })
        ));
    }

    mod props {
        use crate::prelude::*;
        use proptest::prelude::*;

        fn arb_num() -> impl Strategy<Value = RRValue> {
            prop_oneof![
                any::<i64>().prop_map(RRValue::Int),
                prop_oneof![
                    Just(i64::MIN),
                    Just(i64::MAX),
                    Just(-1i64),
                    Just(0i64),
                    Just(1i64),
                ]
                .prop_map(RRValue::Int),
                any::<f64>()
                    .prop_filter("finite", |f| f.is_finite())
                    .prop_map(RRValue::Float),
                prop_oneof![
                    Just(f64::MAX),
                    Just(f64::MIN),
                    Just(f64::MIN_POSITIVE),
                    Just(-0.0),
                    Just(0.0),
                    Just(1e-300),
                ]
                .prop_map(RRValue::Float),
            ]
        }

        fn assert_finite(result: Result<RRValue, RRValueError>) -> Result<(), TestCaseError> {
            if let Ok(RRValue::Float(f)) = result {
                prop_assert!(f.is_finite(), "non-finite result {f}");
            }
            Ok(())
        }

        proptest! {
            #[test]
            fn results_are_always_finite(a in arb_num(), b in arb_num()) {
                assert_finite(a.checked_sub(&b))?;
                assert_finite(a.checked_mul(&b))?;
                assert_finite(a.checked_div(&b))?;
                assert_finite(a.checked_int_div(&b))?;
                assert_finite(a.checked_rem(&b))?;
                assert_finite(a.checked_neg())?;
            }

            #[test]
            fn int_results_stay_ints(a in any::<i64>(), b in any::<i64>()) {
                let (a, b) = (RRValue::Int(a), RRValue::Int(b));
                prop_assert!(matches!(a.checked_sub(&b), Ok(RRValue::Int(_))));
                prop_assert!(matches!(a.checked_mul(&b), Ok(RRValue::Int(_))));
                prop_assert!(matches!(a.checked_neg(), Ok(RRValue::Int(_))));
                if b != RRValue::Int(0) {
                    prop_assert!(matches!(a.checked_int_div(&b), Ok(RRValue::Int(_))));
                    prop_assert!(matches!(a.checked_rem(&b), Ok(RRValue::Int(_))));
                    prop_assert!(matches!(a.checked_div(&b), Ok(RRValue::Float(_))));
                }
            }

            #[test]
            fn floor_division_matches_floor(a in -1_000_000i64..1_000_000, b in -1_000i64..1_000) {
                prop_assume!(b != 0);
                let q = RRValue::Int(a).checked_int_div(&RRValue::Int(b)).unwrap();
                prop_assert_eq!(q, RRValue::Int((a as f64 / b as f64).floor() as i64));
            }
        }
    }
}
