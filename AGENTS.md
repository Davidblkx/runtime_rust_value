# AGENTS.md

Guidance for AI coding agents (and humans) working in this repository.

## Project

`rr-value` is a Rust library crate that provides `RRValue`, a recursive, dynamically typed
runtime value (`None`, `Bool`, `String`, `Int`, `Float`, `Array`, `Map`), plus a custom Serde
serializer/deserializer that converts Rust types to and from `RRValue` directly.

## Layout

```
Cargo.toml                 The crate manifest (single crate, no workspace)
src/lib.rs                 Crate docs, module list, re-exports, `prelude`, README doctests
src/rr_str.rs              `RRStr`, the shared immutable string inside `RRValue::String`
src/value.rs               The `RRValue` enum, generic accessors, `Deserialize` for `RRValue`
src/into.rs                `From`/`TryFrom` conversions into `RRValue`
src/try_into.rs            `TryFrom<RRValue>` conversions out of `RRValue`
src/map.rs                 Map access, `is_*`/`as_*` helpers, `type_name`, `len`
src/path.rs                Path syntax (`a.list.0."my.key"`): `get_path`, `set_path`
src/merge.rs               `+` operator (`Add`) and `merge` (overlay)
src/arith.rs               Checked arithmetic: `checked_sub`, `checked_mul`, `checked_div`, ...
src/semantics.rs           `is_truthy`, `loose_eq`, `compare`
src/compare.rs             `is`, `is_value`
src/display.rs, str.rs     `Display`, `to_text`, `to_debug_text`
src/ser.rs, de.rs          Serde bridge: `to_value`, `from_value`
src/error.rs               `RRValueError`
src/macros.rs              `rr_value!` and `rr_value_key!`
src/test_serde.rs          Serde round-trip and property tests (proptest)
README.md                  Also the crates.io page; its Rust code blocks run as doctests
```

## Commands

Run all of these before considering a change done; CI runs the same checks:

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo publish --dry-run
```

## Rules

- **Dependencies**: keep runtime dependencies minimal (currently `serde` and `thiserror`) and
  justify any new one. Dev-dependencies are free to add for tests.
- **MSRV is 1.88** (`rust-version` in `Cargo.toml`; edition 2024, let-chains). Do not use
  newer language or std features in library code without bumping it in `Cargo.toml`,
  `README.md`, this file and `.github/workflows/ci.yml` together.
- **Floats are always finite.** Every conversion rejects NaN and infinity
  (`RRValueError::NonFinite`); `rr_value!` panics on them. Never construct `RRValue::Float`
  from an unchecked float.
- **Strings** are `RRStr`. Its `Arc<str>` field is private on purpose so the representation
  can change without a breaking release: never expose `Arc` (or any other storage type) in a
  public signature, and add string features as methods or trait impls on `RRStr`.
- **Equality**: `PartialEq` is strict (`Int(1) != Float(1.0)`); numeric-loose equality lives in
  `loose_eq`. Do not change one to behave like the other.
- **Errors**: return `RRValueError` instead of panicking in library code. Deserialization errors
  carry the path to the failing field (e.g. `items[1].hp: expected integer, found bool`); keep
  that working when touching `de.rs`.
- **Docs**: the crate uses `#![warn(missing_docs)]` and CI denies warnings, so every public
  item needs a doc comment. Update `README.md` when the public API changes; its examples are
  compiled and run by `cargo test`.
- **Tests** live next to the code in `#[cfg(test)] mod tests`. Add a test for every bug fix and
  new behavior.
- Public API changes follow semver: breaking changes need a major version bump.

## Releasing

1. Bump `version` in `Cargo.toml` and run `cargo check` so
   `Cargo.lock` updates.
2. Merge to `main`.
3. Push a tag `vX.Y.Z` matching that version. `.github/workflows/release.yml` runs CI, checks
   the tag against the crate version, publishes to crates.io and creates a GitHub release.
