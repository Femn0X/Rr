# Rr

**Rr** is a tiny, dependency-free Rust utility crate with a typed object registry and a few practical building blocks.

## Features

- Typed registry handles for storing unrelated values together.
- Unique IDs generated atomically.
- `Shared<T>`: cheaply cloneable shared state protected by an `RwLock`.
- `Counter`: a lightweight atomic counter.
- `OnceValue<T>`: thread-safe one-time initialization.
- Immutable and mutable registry access, removal, and ownership recovery.
- No third-party dependencies.

## Quick start

```rust
use rr::{Counter, Registry, Shared, OnceValue};

let mut registry = Registry::new();
let name = registry.insert(String::from("femnox"));
assert_eq!(registry.get(name).map(String::as_str), Some("femnox"));

let shared = Shared::new(vec![1, 2]);
let another_ref = shared.clone();
another_ref.write().unwrap().push(3);
assert_eq!(&*shared.read().unwrap(), &[1, 2, 3]);

let requests = Counter::default();
requests.increment();
requests.add(4);
assert_eq!(requests.get(), 5);

let config = OnceValue::new();
let value = config.get_or_init(|| String::from("loaded"));
assert_eq!(value, "loaded");
```

## Utility types

### `Shared<T>`

A cloneable handle to shared state. All clones point to the same value.

- `Shared::new(value)`
- `clone()`
- `read()` / `write()` — return standard `RwLock` results; handle possible poisoning.
- `strong_count()` — number of live shared handles.
- `ptr_eq(&other)` — check whether two handles point to the same allocation.

### `Counter`

An atomic `u64` counter for lightweight cross-thread coordination.

- `Counter::new(initial)` / `Counter::default()`
- `get()` — load the current value.
- `increment()` — add one and return the new value.
- `add(amount)` — add an amount and return the previous value.
- `reset(value)` — replace the value and return the previous value.

### `OnceValue<T>`

A value that can be initialized once, safely shared between threads.

- `get()` — return `Some(&T)` after initialization.
- `set(value)` — attempt explicit initialization.
- `get_or_init(closure)` — initialize on first access.
- `is_initialized()`

## Registry API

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

## Run

```bash
cargo run
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
```

## License

MIT
