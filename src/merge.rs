use std::collections::BTreeMap;

use crate::{RRStr, RRValue};

/// Combine two RRValues with `+` semantics
fn add(a: RRValue, b: RRValue) -> RRValue {
    match a {
        RRValue::None => b,
        _ if b.is_none() => a,
        RRValue::Bool(a) => add_bool(a, b),
        RRValue::String(a) => add_string(a, b),
        RRValue::Int(a) => add_int(a, b),
        RRValue::Float(a) => add_float(a, b),
        RRValue::Array(a_arr) => add_array(a_arr, b),
        RRValue::Map(a_map) => add_map(a_map, b),
    }
}

/// Merge an RRValue into a Vec<RRValue>.
/// If `b` is an array, its elements are merged into `a`; otherwise, `b` is pushed onto `a`.
fn add_array(mut a: Vec<RRValue>, b: RRValue) -> RRValue {
    match b {
        RRValue::Array(b_arr) => {
            a.extend(b_arr);
            RRValue::Array(a)
        }
        _ => {
            a.push(b);
            RRValue::Array(a)
        }
    }
}

/// Builds a float, saturating at the largest finite values instead of overflowing to infinity.
fn float_sat(value: f64) -> RRValue {
    RRValue::Float(value.clamp(f64::MIN, f64::MAX))
}

fn add_bool(a: bool, b: RRValue) -> RRValue {
    match b {
        RRValue::Bool(b_bool) => RRValue::Bool(a || b_bool),
        _ => RRValue::Bool(a),
    }
}

fn add_string(a: RRStr, b: RRValue) -> RRValue {
    RRValue::String(RRStr::from(format!("{a}{b}")))
}

fn add_int(a: i64, b: RRValue) -> RRValue {
    match b {
        RRValue::Int(b_int) => RRValue::Int(a.saturating_add(b_int)),
        RRValue::Float(b_float) => float_sat(b_float + a as f64),
        _ => RRValue::Int(a),
    }
}

fn add_float(a: f64, b: RRValue) -> RRValue {
    match b {
        RRValue::Float(b_float) => float_sat(a + b_float),
        RRValue::Int(b_int) => float_sat(b_int as f64 + a),
        _ => RRValue::Float(a),
    }
}

fn add_map(a: BTreeMap<String, RRValue>, b: RRValue) -> RRValue {
    match b {
        RRValue::Map(b_map) => add_maps(a, b_map),
        _ => RRValue::Map(a),
    }
}

fn add_maps(mut a: BTreeMap<String, RRValue>, b: BTreeMap<String, RRValue>) -> RRValue {
    for (key, value) in b {
        let merged = match a.remove(&key) {
            Some(a_value) => add(a_value, value),
            None => value,
        };
        a.insert(key, merged);
    }
    RRValue::Map(a)
}

/// Overlay `b` on top of `a`: maps are merged per key, everything else is replaced by `b`.
fn overlay(a: RRValue, b: RRValue) -> RRValue {
    match (a, b) {
        (RRValue::Map(mut a_map), RRValue::Map(b_map)) => {
            for (key, value) in b_map {
                let merged = match a_map.remove(&key) {
                    Some(a_value) => overlay(a_value, value),
                    None => value,
                };
                a_map.insert(key, merged);
            }
            RRValue::Map(a_map)
        }
        (_, b) => b,
    }
}

/// The script `+` operator: combines two values, see the rules below.
///
/// - `b` is `None` => a (and `None` + b => b)
/// - Bool(a) => b is bool ? a or b : a
/// - String(a) => a followed by the text of b
/// - Int(a) => b is int ? a + b (saturating) : b is float ? a + b as float : a
/// - Float(a) => b is int or float ? a + b : a
/// - Array(a) => b is array ? a followed by b : b pushed onto a
/// - Map(a) => b is map ? entries combined per key with `add` : a
impl std::ops::Add for RRValue {
    type Output = RRValue;

    fn add(self, other: RRValue) -> RRValue {
        add(self, other)
    }
}

impl RRValue {
    /// Overlays `other` on top of this value, returning the result.
    ///
    /// Maps are merged recursively, keeping keys present on only one side. Anything else,
    /// including arrays and values of a different type, is replaced by `other`.
    /// An explicit `None` in `other` replaces the value too, which is how a value is unset.
    pub fn merge(self, other: RRValue) -> RRValue {
        overlay(self, other)
    }
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    #[test]
    fn add_table() {
        let cases = [
            (rr_value!(1), rr_value!(2), rr_value!(3)),
            (rr_value!(1), rr_value!(0.5), rr_value!(1.5)),
            (rr_value!(0.5), rr_value!(1), rr_value!(1.5)),
            (rr_value!(0.5), rr_value!(0.25), rr_value!(0.75)),
            (rr_value!(1), rr_value!("x"), rr_value!(1)),
            (rr_value!(true), rr_value!(false), rr_value!(true)),
            (rr_value!(false), rr_value!(false), rr_value!(false)),
            (rr_value!(false), rr_value!(1), rr_value!(false)),
            (rr_value!("a"), rr_value!("b"), rr_value!("ab")),
            (rr_value!("a"), rr_value!(1.0), rr_value!("a1.0")),
            (rr_value!("a"), RRValue::None, rr_value!("a")),
            (RRValue::None, rr_value!(5), rr_value!(5)),
            (rr_value!([1]), rr_value!([2, 3]), rr_value!([1, 2, 3])),
            (rr_value!([1]), rr_value!(2), rr_value!([1, 2])),
            (rr_value!([1]), RRValue::None, rr_value!([1])),
            (
                rr_value!({hp: 10, n: "a"}),
                rr_value!({hp: 5, n: "b", mp: 1}),
                rr_value!({hp: 15, n: "ab", mp: 1}),
            ),
            (rr_value!({a: 1}), rr_value!(3), rr_value!({a: 1})),
        ];
        for (a, b, expected) in cases {
            assert_eq!(a.clone() + b.clone(), expected, "{a} + {b}");
        }
    }

    #[test]
    fn add_float_saturates() {
        assert_eq!(
            RRValue::Float(f64::MAX) + RRValue::Float(f64::MAX),
            RRValue::Float(f64::MAX)
        );
        assert_eq!(
            RRValue::Float(f64::MIN) + RRValue::Int(-1),
            RRValue::Float(f64::MIN)
        );
    }

    #[test]
    fn add_saturates() {
        assert_eq!(
            RRValue::Int(i64::MAX) + RRValue::Int(1),
            RRValue::Int(i64::MAX)
        );
        assert_eq!(
            RRValue::Int(i64::MIN) + RRValue::Int(-1),
            RRValue::Int(i64::MIN)
        );
        assert_eq!(
            RRValue::Int(i64::MAX) + RRValue::Int(i64::MIN),
            RRValue::Int(-1)
        );
    }

    #[test]
    fn merge_table() {
        let cases = [
            (rr_value!({hp: 10}), rr_value!({hp: 5}), rr_value!({hp: 5})),
            (
                rr_value!({hp: 10, mp: 3}),
                rr_value!({hp: 5}),
                rr_value!({hp: 5, mp: 3}),
            ),
            (
                rr_value!({a: {b: 1, c: 2}}),
                rr_value!({a: {c: 3, d: 4}}),
                rr_value!({a: {b: 1, c: 3, d: 4}}),
            ),
            (rr_value!([1, 2]), rr_value!([3]), rr_value!([3])),
            (
                rr_value!({a: [1, 2]}),
                rr_value!({a: [3]}),
                rr_value!({a: [3]}),
            ),
            (rr_value!(1), rr_value!("x"), rr_value!("x")),
            (rr_value!({a: 1}), rr_value!(2), rr_value!(2)),
            (rr_value!(2), rr_value!({a: 1}), rr_value!({a: 1})),
            (
                rr_value!({a: 1}),
                rr_value!({a: RRValue::None}),
                rr_value!({a: RRValue::None}),
            ),
            (rr_value!(1), RRValue::None, RRValue::None),
        ];
        for (a, b, expected) in cases {
            assert_eq!(a.clone().merge(b.clone()), expected, "{a} merge {b}");
        }
    }
}
