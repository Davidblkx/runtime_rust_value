/// Converts an identifier or literal to a [`String`] key for use in [`RRValue::Map`](crate::RRValue::Map).
#[macro_export]
macro_rules! rr_value_key {
    ($ident:ident) => {
        ::std::string::ToString::to_string(::core::stringify!($ident))
    };
    ($literal:literal) => {
        ::std::string::ToString::to_string(&$literal)
    };
}

/// Creates an [`RRValue`](crate::RRValue) from a value.
///
/// Values go through [`Into`], so `u64` and `usize` are not accepted because they may not fit
/// in an `i64`. Convert them with [`TryFrom`] first. A NaN or infinite float panics, because
/// `RRValue` does not allow them.
///
/// # Examples
///
/// ```
/// use rr_value::{RRValue, rr_value};
/// use rr_value::RRStr;
///
/// let n = rr_value!(10);
/// assert_eq!(RRValue::Int(10), n);
///
/// let n = rr_value!(10, 20, "ola");
/// assert_eq!(
///     RRValue::Array(vec![
///         RRValue::Int(10),
///         RRValue::Int(20),
///         RRValue::String(RRStr::from("ola"))
///     ]),
///     n
/// );
///
/// let n = rr_value! {a: 10, b: "ola"};
/// assert_eq!(
///     RRValue::Map(std::collections::BTreeMap::from([
///         ("a".to_string(), RRValue::Int(10)),
///         ("b".to_string(), RRValue::String(RRStr::from("ola"))),
///     ])),
///     n
/// );
///
/// // Other examples
/// let n = rr_value! {
///   "my name": {
///     is: [1,2,3]
///   }
/// };
/// assert_eq!(
///     n.get("my name").and_then(|v| v.get("is")),
///     Some(&RRValue::Array(vec![RRValue::Int(1), RRValue::Int(2), RRValue::Int(3)]))
/// );
///
/// // Values can be arbitrary expressions
/// let x = 4;
/// assert_eq!(rr_value!({hp: -5, x: x + 1}), rr_value!({hp: -5i32, x: 5}));
/// ```
#[macro_export]
macro_rules! rr_value {
    // Internal: fill a map. Nested containers are matched before `expr`,
    // because `[..]` and `{..}` would otherwise parse as Rust expressions.
    (@map $m:ident) => {};
    (@map $m:ident $k:tt : [$($v:tt)*] $(, $($rest:tt)*)?) => {
        $m.insert($crate::rr_value_key!($k), $crate::rr_value!([$($v)*]));
        $crate::rr_value!(@map $m $($($rest)*)?);
    };
    (@map $m:ident $k:tt : {$($v:tt)*} $(, $($rest:tt)*)?) => {
        $m.insert($crate::rr_value_key!($k), $crate::rr_value!({$($v)*}));
        $crate::rr_value!(@map $m $($($rest)*)?);
    };
    (@map $m:ident $k:tt : $v:expr $(, $($rest:tt)*)?) => {
        $m.insert($crate::rr_value_key!($k), $crate::rr_value!($v));
        $crate::rr_value!(@map $m $($($rest)*)?);
    };
    // Internal: fill an array.
    (@arr $a:ident) => {};
    (@arr $a:ident [$($v:tt)*] $(, $($rest:tt)*)?) => {
        $a.push($crate::rr_value!([$($v)*]));
        $crate::rr_value!(@arr $a $($($rest)*)?);
    };
    (@arr $a:ident {$($v:tt)*} $(, $($rest:tt)*)?) => {
        $a.push($crate::rr_value!({$($v)*}));
        $crate::rr_value!(@arr $a $($($rest)*)?);
    };
    (@arr $a:ident $v:expr $(, $($rest:tt)*)?) => {
        $a.push($crate::rr_value!($v));
        $crate::rr_value!(@arr $a $($($rest)*)?);
    };

    () => {
        $crate::RRValue::default()
    };
    ([ $($tt:tt)* ]) => {{
        #[allow(unused_mut)]
        let mut array = ::std::vec::Vec::new();
        $crate::rr_value!(@arr array $($tt)*);
        $crate::RRValue::Array(array)
    }};
    ({ $($tt:tt)* }) => {{
        #[allow(unused_mut)]
        let mut map = ::std::collections::BTreeMap::new();
        $crate::rr_value!(@map map $($tt)*);
        $crate::RRValue::Map(map)
    }};
    // A map without the outer braces: `rr_value!(a: 10, b: 20)`.
    ($k:tt : $($tt:tt)+) => {
        $crate::rr_value!({ $k : $($tt)+ })
    };
    // A list without the outer brackets: `rr_value!(10, 20)`.
    ($first:tt , $($rest:tt)+) => {
        $crate::rr_value!([ $first , $($rest)+ ])
    };
    ($first:expr , $($rest:tt)+) => {
        $crate::rr_value!([ $first , $($rest)+ ])
    };
    ($value:expr $(,)?) => {
        $crate::__private::MacroInto::into_rr_value($value)
    };
}

#[cfg(test)]
mod tests {
    use crate::{RRStr, RRValue};

    #[test]
    fn test_rr_value() {
        let n = rr_value!(10);
        assert_eq!(RRValue::Int(10), n);
    }

    #[test]
    fn test_rr_value_array() {
        let n = rr_value!(10, 20, "ola");
        assert_eq!(
            RRValue::Array(vec![
                RRValue::Int(10),
                RRValue::Int(20),
                RRValue::String(RRStr::from("ola"))
            ]),
            n
        );
    }

    #[test]
    fn test_rr_value_map() {
        let n = rr_value! {a: 10, b: "ola"};
        assert_eq!(
            RRValue::Map(std::collections::BTreeMap::from([
                ("a".to_string(), RRValue::Int(10)),
                ("b".to_string(), RRValue::String(RRStr::from("ola"))),
            ])),
            n
        );
    }

    #[test]
    fn test_expressions() {
        fn f(n: i32) -> i32 {
            n * 2
        }
        let x = 4;
        assert_eq!(rr_value!(-1), RRValue::Int(-1));
        assert_eq!(rr_value!([-1]), RRValue::Array(vec![RRValue::Int(-1)]));
        assert_eq!(rr_value!([-1, x + 1, f(x)]), rr_value!([-1, 5, 8]));
        assert_eq!(rr_value!(-1, x + 1, f(x)), rr_value!([-1, 5, 8]));
        assert_eq!(rr_value!({hp: -5}).get("hp"), Some(&RRValue::Int(-5)));
        assert_eq!(rr_value!({hp: x + 1}).get("hp"), Some(&RRValue::Int(5)));
        assert_eq!(
            rr_value!(hp: f(x), name: "a").get("hp"),
            Some(&RRValue::Int(8))
        );
        assert_eq!(rr_value!(1 + 2), RRValue::Int(3));
    }

    #[test]
    fn test_nested_and_empty() {
        assert_eq!(rr_value!(), RRValue::None);
        assert_eq!(rr_value!([]), RRValue::Array(vec![]));
        assert_eq!(rr_value!({}), RRValue::empty_map());
        let v = rr_value!({a: [1, {b: [2, 3]}], c: {}, d: []});
        assert_eq!(
            v.get_path("a").and_then(RRValue::as_array).map(Vec::len),
            Some(2)
        );
        assert_eq!(v.get("c"), Some(&RRValue::empty_map()));
        assert_eq!(v.get("d"), Some(&RRValue::Array(vec![])));
        assert_eq!(
            rr_value!([1], [2]),
            RRValue::Array(vec![rr_value!([1]), rr_value!([2])])
        );
        assert_eq!(rr_value!({a: 1}, {b: 2}).len(), 2);
    }

    #[test]
    fn test_trailing_commas() {
        assert_eq!(rr_value!(1,), RRValue::Int(1));
        assert_eq!(rr_value!(1, 2,), rr_value!([1, 2]));
        assert_eq!(rr_value!([1, 2,]), rr_value!([1, 2]));
        assert_eq!(rr_value!([1, [2,],]).len(), 2);
        assert_eq!(rr_value!({a: 1,}), rr_value!(a: 1));
        assert_eq!(rr_value!(a: 1, b: -2,).len(), 2);
        assert_eq!(rr_value!({a: [1,], b: {c: 1,},}).len(), 2);
    }
}
