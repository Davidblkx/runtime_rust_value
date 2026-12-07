use super::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct TestPlayer {
    hp: i32,
    name: String,
    inventory: Vec<String>,
}

#[test]
fn test_serde_roundtrip() {
    let player = TestPlayer {
        hp: 100,
        name: "David".into(),
        inventory: vec!["Sword".into(), "Shield".into()],
    };

    let val = ser::to_value(&player).unwrap();

    // Ensure it correctly bypassed json and went straight to RRValue!
    if let RRValue::Map(m) = &val {
        assert_eq!(m.get("hp").unwrap().clone().value_or(0), 100);
        assert_eq!(
            m.get("name").unwrap().clone().value_or("".to_string()),
            "David".to_string()
        );
    } else {
        panic!("Expected Map");
    }

    let decoded: TestPlayer = de::from_value(val).unwrap();
    assert_eq!(player, decoded);
}

#[test]
fn test_map_btree_ordering() {
    let val = rr_value! {
        z: 1,
        a: 2,
        m: 3
    };

    if let RRValue::Map(m) = &val {
        let keys: Vec<&String> = m.keys().collect();
        assert_eq!(keys, vec!["a", "m", "z"]);
    } else {
        panic!("Expected Map");
    }

    assert_eq!(val.to_string(), "{a: 2, m: 3, z: 1}");
}

#[derive(Debug, Deserialize)]
struct Inner {
    #[allow(dead_code)]
    hp: i32,
}

#[derive(Debug, Deserialize)]
struct Outer {
    #[allow(dead_code)]
    inner: Inner,
    #[allow(dead_code)]
    items: Vec<Inner>,
}

#[test]
fn test_nested_type_mismatch_message() {
    let v = rr_value!({inner: {hp: "full"}, items: []});
    let err = de::from_value::<Outer>(v).unwrap_err();
    assert_eq!(err.to_string(), "inner.hp: expected integer, found string");
}

#[test]
fn test_array_index_in_path() {
    let v = rr_value!({inner: {hp: 1}, items: [{hp: 1}, {hp: true}]});
    let err = de::from_value::<Outer>(v).unwrap_err();
    assert_eq!(err.to_string(), "items[1].hp: expected integer, found bool");
}

#[test]
fn test_out_of_range_message() {
    let err = u8::try_from(RRValue::Int(300)).unwrap_err();
    assert_eq!(err.to_string(), "integer 300 out of range for u8");
    let err = bool::try_from(RRValue::Int(1)).unwrap_err();
    assert_eq!(err.to_string(), "expected bool, found integer");
}

#[test]
fn test_integer_bounds_agree() {
    macro_rules! check {
        ($($t:ty),*) => {$(
            for v in [<$t>::MIN, <$t>::MAX] {
                let pv = RRValue::try_from(v).unwrap();
                assert_eq!(ser::to_value(v).unwrap(), pv);
                assert_eq!(de::from_value::<$t>(pv.clone()).unwrap(), v);
                assert_eq!(<$t>::try_from(pv).unwrap(), v);
            }
        )*};
    }
    check!(i8, i16, i32, i64, u8, u16, u32);

    // 64-bit wide types: lower bound fits, upper bound of u64 does not.
    assert_eq!(RRValue::try_from(0u64).unwrap(), RRValue::Int(0));
    assert_eq!(
        RRValue::try_from(i64::MAX as u64).unwrap(),
        RRValue::Int(i64::MAX)
    );
    assert!(RRValue::try_from(u64::MAX).is_err());
    assert!(RRValue::try_from(i64::MAX as usize + 1).is_err() || usize::BITS < 64);
    assert!(ser::to_value(u64::MAX).is_err());
    assert_eq!(
        ser::to_value(i64::MAX as u64).unwrap(),
        RRValue::Int(i64::MAX)
    );
    assert_eq!(
        de::from_value::<u64>(RRValue::Int(i64::MAX)).unwrap(),
        i64::MAX as u64
    );
}

#[test]
fn test_out_of_range_rejected() {
    macro_rules! reject {
        ($($t:ty),*) => {$(
            for v in [i64::from(<$t>::MIN) - 1, i64::from(<$t>::MAX) + 1] {
                assert!(de::from_value::<$t>(RRValue::Int(v)).is_err(), "{} {v}", stringify!($t));
                assert!(<$t>::try_from(RRValue::Int(v)).is_err());
            }
        )*};
    }
    reject!(i8, i16, i32, u8, u16, u32);
    let err = de::from_value::<u8>(RRValue::Int(300)).unwrap_err();
    assert_eq!(err.to_string(), "integer 300 out of range for u8");
    assert!(de::from_value::<u64>(RRValue::Int(-1)).is_err());
    assert!(u64::try_from(RRValue::Int(-1)).is_err());
}

mod fidelity {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn map_keys_round_trip() {
        macro_rules! rt {
            ($k:ty, $($key:expr),*) => {{
                let map: BTreeMap<$k, i32> = BTreeMap::from([$(($key, 1)),*]);
                let v = ser::to_value(&map).unwrap();
                assert_eq!(de::from_value::<BTreeMap<$k, i32>>(v).unwrap(), map);
            }};
        }
        rt!(u8, 0, 255);
        rt!(u32, 1, 70000);
        rt!(i64, -5, 5);
        rt!(i8, -128, 127);
        rt!(bool, true, false);
        rt!(String, "a".to_string());
        rt!(char, 'x');
        let map: BTreeMap<u32, i32> = BTreeMap::from([(1, 1)]);
        assert!(de::from_value::<BTreeMap<u32, i32>>(rr_value!({x: 1})).is_err());
        assert_eq!(ser::to_value(&map).unwrap(), rr_value!({"1": 1}));
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    enum E {
        A(i32),
        B(i32),
        U,
    }

    #[test]
    fn enum_requires_one_key() {
        assert!(de::from_value::<E>(rr_value!({A: 1, B: 2})).is_err());
        assert!(de::from_value::<E>(rr_value!({})).is_err());
        assert_eq!(de::from_value::<E>(rr_value!({A: 1})).unwrap(), E::A(1));
    }

    #[test]
    fn unit_variant_in_map_form() {
        assert_eq!(de::from_value::<E>(rr_value!({U: None})).unwrap(), E::U);
        assert!(de::from_value::<E>(rr_value!({U: 1})).is_err());
        assert_eq!(de::from_value::<E>(rr_value!("U")).unwrap(), E::U);
    }

    #[test]
    fn deserialize_rr_value_visitor() {
        let json = r#"{"a":[1,2.5,"x",null,true],"b":{"c":-3}}"#;
        let v: RRValue = serde_json::from_str(json).unwrap();
        assert_eq!(
            v,
            rr_value!({a: [1, 2.5, "x", RRValue::None, true], b: {c: -3}})
        );
        assert_eq!(serde_json::to_string(&v).unwrap(), json);
    }

    #[test]
    fn big_integers_rejected() {
        let ok: RRValue = serde_json::from_str("9223372036854775807").unwrap();
        assert_eq!(ok, RRValue::Int(i64::MAX));
        let err = serde_json::from_str::<RRValue>("18446744073709551615").unwrap_err();
        assert!(err.to_string().contains("fits in i64"), "{err}");
    }

    #[test]
    fn deep_nesting_is_fast_enough() {
        let mut v = RRValue::Int(1);
        for _ in 0..500 {
            v = RRValue::Array(vec![v]);
        }
        let start = std::time::Instant::now();
        let back = de::from_value::<RRValue>(v.clone()).unwrap();
        assert_eq!(back, v);
        assert!(start.elapsed().as_millis() < 200);
        std::mem::forget(back);
        std::mem::forget(v);
    }

    #[test]
    fn public_deserializer_constructor() {
        use serde::de::IntoDeserializer;
        let n = i32::deserialize(RRValue::Int(3).into_deserializer()).unwrap();
        assert_eq!(n, 3);
        let n = i32::deserialize(de::Deserializer::new(RRValue::Int(4))).unwrap();
        assert_eq!(n, 4);
    }
}

mod coverage {
    use super::*;
    use proptest::prelude::*;

    fn arb_value() -> impl Strategy<Value = RRValue> {
        let leaf = prop_oneof![
            Just(RRValue::None),
            any::<bool>().prop_map(RRValue::Bool),
            any::<i64>().prop_map(RRValue::Int),
            // NaN and infinity are not allowed in a `RRValue`.
            any::<f64>()
                .prop_filter("finite", |f| f.is_finite())
                .prop_map(RRValue::Float),
            ".{0,8}".prop_map(|s| RRValue::String(s.into())),
        ];
        leaf.prop_recursive(4, 64, 6, |inner| {
            prop_oneof![
                prop::collection::vec(inner.clone(), 0..6).prop_map(RRValue::Array),
                prop::collection::btree_map(".{0,6}", inner, 0..6).prop_map(RRValue::Map),
            ]
        })
    }

    proptest! {
        #[test]
        fn round_trip(v in arb_value()) {
            let back: RRValue = de::from_value(ser::to_value(&v).unwrap()).unwrap();
            prop_assert_eq!(back, v);
        }
    }

    #[test]
    fn display_table() {
        let cases = [
            (RRValue::None, ""),
            (RRValue::Bool(true), "true"),
            (RRValue::Int(-3), "-3"),
            (RRValue::Float(1.5), "1.5"),
            (RRValue::from("hi"), "hi"),
            (rr_value!([1, "a", [2]]), "[1, a, [2]]"),
            (rr_value!({a: 1, b: {c: true}}), "{a: 1, b: {c: true}}"),
            (RRValue::Array(vec![]), "[]"),
            (RRValue::empty_map(), "{}"),
        ];
        for (v, expected) in cases {
            assert_eq!(v.to_string(), expected);
        }
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Opt {
        a: Option<i32>,
        b: Option<String>,
    }

    #[test]
    fn option_fields() {
        for o in [
            Opt {
                a: Some(1),
                b: None,
            },
            Opt {
                a: None,
                b: Some("x".into()),
            },
            Opt { a: None, b: None },
        ] {
            let v = ser::to_value(&o).unwrap();
            assert_eq!(de::from_value::<Opt>(v).unwrap(), o);
        }
        let o = de::from_value::<Opt>(rr_value!({a: None, b: "x"})).unwrap();
        assert_eq!(
            o,
            Opt {
                a: None,
                b: Some("x".into())
            }
        );
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    enum Shape {
        Unit,
        Newtype(i32),
        Tuple(i32, String),
        Struct { x: i32, y: Option<bool> },
    }

    #[test]
    fn enum_shapes() {
        let cases = [
            (Shape::Unit, rr_value!("Unit")),
            (Shape::Newtype(3), rr_value!({Newtype: 3})),
            (Shape::Tuple(1, "a".into()), rr_value!({Tuple: [1, "a"]})),
            (
                Shape::Struct {
                    x: 1,
                    y: Some(true),
                },
                rr_value!({Struct: {x: 1, y: true}}),
            ),
        ];
        for (shape, expected) in cases {
            let v = ser::to_value(&shape).unwrap();
            assert_eq!(v, expected);
            assert_eq!(de::from_value::<Shape>(v).unwrap(), shape);
        }
        assert!(de::from_value::<Shape>(rr_value!("Nope")).is_err());
        assert!(de::from_value::<Shape>(rr_value!({Tuple: [1]})).is_err());
    }

    /// Serializes `value`, checks the result against `expected`, then reads it back.
    fn check_enum<T>(value: T, expected: RRValue)
    where
        T: Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let v = ser::to_value(&value).unwrap();
        assert_eq!(v, expected, "serializing {value:?}");
        assert_eq!(de::from_value::<T>(v).unwrap(), value);
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Inner {
        a: String,
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(tag = "type")]
    enum Internal {
        Unit,
        Newtype(Inner),
        Struct { x: i32 },
    }

    #[test]
    fn enum_internally_tagged() {
        check_enum(Internal::Unit, rr_value!({type: "Unit"}));
        check_enum(
            Internal::Newtype(Inner { a: "z".into() }),
            rr_value!({type: "Newtype", a: "z"}),
        );
        check_enum(Internal::Struct { x: 1 }, rr_value!({type: "Struct", x: 1}));
        assert!(de::from_value::<Internal>(rr_value!({type: "Nope"})).is_err());
        assert!(de::from_value::<Internal>(rr_value!({x: 1})).is_err());
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(tag = "t", content = "c")]
    enum Adjacent {
        Unit,
        Newtype(i32),
        Tuple(i32, i32),
        Struct { x: i32 },
    }

    #[test]
    fn enum_adjacently_tagged() {
        check_enum(Adjacent::Unit, rr_value!({t: "Unit"}));
        check_enum(Adjacent::Newtype(1), rr_value!({t: "Newtype", c: 1}));
        check_enum(Adjacent::Tuple(1, 2), rr_value!({t: "Tuple", c: [1, 2]}));
        check_enum(
            Adjacent::Struct { x: 1 },
            rr_value!({t: "Struct", c: {x: 1}}),
        );
        assert!(de::from_value::<Adjacent>(rr_value!({t: "Newtype", c: "x"})).is_err());
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(untagged)]
    enum Untagged {
        Num(i64),
        Text(String),
        List(Vec<i64>),
        Obj { x: i32 },
    }

    #[test]
    fn enum_untagged() {
        check_enum(Untagged::Num(1), rr_value!(1));
        check_enum(Untagged::Text("a".into()), rr_value!("a"));
        check_enum(Untagged::List(vec![1, 2]), rr_value!([1, 2]));
        check_enum(Untagged::Obj { x: 1 }, rr_value!({x: 1}));
        assert!(de::from_value::<Untagged>(rr_value!(true)).is_err());
    }

    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum Spell {
        FireBall,
        IceWall,
        #[serde(rename = "zap!")]
        Zap,
    }

    #[test]
    fn enum_renamed_and_as_map_key() {
        check_enum(Spell::FireBall, rr_value!("fire_ball"));
        check_enum(Spell::Zap, rr_value!("zap!"));
        assert!(de::from_value::<Spell>(rr_value!("FireBall")).is_err());

        let costs = std::collections::BTreeMap::from([(Spell::IceWall, 3), (Spell::FireBall, 5)]);
        check_enum(costs, rr_value!({ice_wall: 3, fire_ball: 5}));
    }

    #[test]
    fn enum_nested_in_containers() {
        check_enum(Some(Shape::Newtype(3)), rr_value!({Newtype: 3}));
        check_enum(None::<Shape>, RRValue::None);
        check_enum(
            vec![Shape::Unit, Shape::Newtype(2)],
            rr_value!(["Unit", {Newtype: 2}]),
        );
        check_enum(
            vec![Internal::Unit, Internal::Struct { x: 2 }],
            rr_value!([{type: "Unit"}, {type: "Struct", x: 2}]),
        );
    }

    #[derive(Debug, PartialEq, Deserialize)]
    struct Defaults {
        #[serde(default)]
        n: i32,
        #[serde(default = "name")]
        name: String,
    }

    fn name() -> String {
        "anon".into()
    }

    #[test]
    fn serde_default() {
        let d = de::from_value::<Defaults>(rr_value!({})).unwrap();
        assert_eq!(
            d,
            Defaults {
                n: 0,
                name: "anon".into()
            }
        );
        let d = de::from_value::<Defaults>(rr_value!({n: 2, name: "x"})).unwrap();
        assert_eq!(
            d,
            Defaults {
                n: 2,
                name: "x".into()
            }
        );
    }
}
