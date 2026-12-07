# rr-value

[![CI](https://github.com/Davidblkx/runtime_rust_value/actions/workflows/ci.yml/badge.svg)](https://github.com/Davidblkx/runtime_rust_value/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/rr-value.svg)](https://crates.io/crates/rr-value)
[![docs.rs](https://docs.rs/rr-value/badge.svg)](https://docs.rs/rr-value)
[![License](https://img.shields.io/crates/l/rr-value.svg)](#license)

A recursive, dynamically typed runtime value for Rust, with a Serde serializer and
deserializer that convert your own types to and from it directly, with no JSON in between.

`RRValue` is useful when the shape of the data is only known at runtime: scripting and
configuration layers, game state, plugin boundaries, templating, or anywhere you would
otherwise reach for `serde_json::Value` without needing JSON at all.

```rust ignore
pub enum RRValue {
    None,
    Bool(bool),
    String(RRStr), // immutable, shared: cloning never copies the text
    Int(i64),
    Float(f64), // always finite: NaN and infinity are rejected
    Array(Vec<RRValue>),
    Map(BTreeMap<String, RRValue>),
}
```

## Installation

```sh
cargo add rr-value
```

The minimum supported Rust version is **1.88**.

## Usage

### Building values

The `rr_value!` macro builds values with a JSON-like syntax. Keys can be identifiers or
string literals, and values can be any Rust expression.

```rust
use rr_value::prelude::*;

let level = 3;
let player = rr_value!({
    name: "Ana",
    hp: 100,
    "max speed": 2.5,
    inventory: ["sword", "shield"],
    stats: { level: level, xp: level * 150 },
});

assert_eq!(player.get("name").and_then(RRValue::as_str), Some("Ana"));
assert_eq!(player.value_path::<i64>("stats.xp"), Some(450));
```

Strings are stored as `RRStr`, an immutable string whose clones share the same text, so
cloning a value never copies its strings. `RRStr` dereferences to `str` and compares with
`&str` and `String`.

Plain conversions work too: `RRValue::from(10)`, `RRValue::from("text")`,
`RRValue::from(vec![1, 2, 3])`, and `TryFrom` for floats, `u64` and `usize`, which can fail.

### Reading and writing by path

Paths separate segments with `.`; array elements are addressed by index and keys with special
characters are quoted.

```rust
use rr_value::prelude::*;

let mut config = rr_value!({ servers: [{ host: "a.local" }], "my.key": 1 });

assert_eq!(config.get_path("servers.0.host"), Some(&RRValue::from("a.local")));
assert_eq!(config.value_path::<i64>("\"my.key\""), Some(1));

// Missing maps along the way are created.
config.set_path("limits.cpu", 4).unwrap();
assert_eq!(config.value_path::<i64>("limits.cpu"), Some(4));
```

### Converting to and from your own types

`to_value` and `from_value` go through Serde, so any type that derives `Serialize` or
`Deserialize` works. Errors carry the path to the offending field.

```rust
use rr_value::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Player {
    name: String,
    hp: i32,
}

let value = to_value(Player { name: "Ana".into(), hp: 100 }).unwrap();
assert_eq!(value, rr_value!({ name: "Ana", hp: 100 }));

let player: Player = from_value(value).unwrap();
assert_eq!(player.hp, 100);

let err = from_value::<Player>(rr_value!({ name: "Ana", hp: "lots" })).unwrap_err();
assert_eq!(err.to_string(), "hp: expected integer, found string");
```

`RRValue` itself also implements `Serialize` and `Deserialize`, so it can be read from or
written to any Serde format, such as JSON, TOML or YAML.

### Combining values

```rust
use rr_value::prelude::*;

// `merge` overlays one value on another, recursing into maps.
let defaults = rr_value!({ volume: 5, video: { fps: 60, vsync: true } });
let user = rr_value!({ video: { fps: 144 } });
assert_eq!(
    defaults.merge(user),
    rr_value!({ volume: 5, video: { fps: 144, vsync: true } }),
);

// `+` combines values: numbers add, strings and arrays concatenate, maps add per key.
assert_eq!(rr_value!({ hp: 10 }) + rr_value!({ hp: 5 }), rr_value!({ hp: 15 }));
assert_eq!(rr_value!("a") + rr_value!(1), rr_value!("a1"));

// The other operators are checked and report errors instead of panicking.
assert!(rr_value!(1).checked_div(&rr_value!(0)).is_err());
assert_eq!(rr_value!(7).checked_int_div(&rr_value!(2)).unwrap(), rr_value!(3));
```

### Comparing values

- `==` (`PartialEq`) is strict: `Int(1) != Float(1.0)`.
- `loose_eq` treats integers and floats with the same value as equal, also inside arrays and maps.
- `compare` orders numbers with numbers and strings with strings, and returns an error otherwise.
- `is_truthy` treats `None`, `false`, `0`, `0.0`, `""`, `[]` and `{}` as false.

## License

Licensed under the [MIT license](LICENSE).
