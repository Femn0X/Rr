# Rr

**Rr** is a tiny, dependency-free Rust object registry. Store values of different types in one place and access them through typed handles.

## Features

- Unique IDs generated atomically.
- Typed handles: retrieve the value using the type it was inserted with.
- Store unrelated types in the same registry.
- Immutable and mutable access.
- Remove values and recover ownership.
- No third-party dependencies.

## Quick start

```rust
use rr::Registry;

let mut registry = Registry::new();

let name = registry.insert(String::from("femnox"));
let visits = registry.insert(12_u64);

assert_eq!(registry.get(name).map(String::as_str), Some("femnox"));
assert_eq!(registry.get(visits), Some(&12));

*registry.get_mut(visits).unwrap() += 1;
assert_eq!(registry.get(visits), Some(&13));

let old_name = registry.remove(name).unwrap();
assert_eq!(old_name, "femnox");
```

## Run the demo

```bash
cargo run
```

## Run tests

```bash
cargo test
```

## API

| Method | Description |
| --- | --- |
| `insert(value)` | Store a value and return its typed handle. |
| `get(handle)` | Borrow a stored value. |
| `get_mut(handle)` | Mutably borrow a stored value. |
| `remove(handle)` | Remove a value and return ownership. |
| `contains(handle)` | Check whether a handle is still present. |
| `len()` / `is_empty()` | Inspect the registry size. |
| `clear()` | Remove all stored values. |

Handles are lightweight typed keys. The registry owns the values; removing an entry invalidates its handle. Values stored in a registry must implement `Send + Sync + 'static`.

## License

MIT
