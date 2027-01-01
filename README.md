# view-axes

Record a slice view as a picture of named axes. Every unused axis is held at a named fixed coordinate. A slice is not the tensor.

The product of extents may be huge. This crate stores only the shown axes and the fixed axes. It does not materialize a dense tensor.

```rust
use view_axes::{claim_tensor, fixed_names, open, Axis, Fixed};

let slice = open(
    vec![
        Axis { name: "depth".into(), extent: 8 },
        Axis { name: "range".into(), extent: 8 },
    ],
    vec![Fixed { name: "bearing".into(), index: 3, extent: 8 }],
).unwrap();
assert_eq!(fixed_names(&slice), vec!["bearing".to_string()]);
assert!(claim_tensor(&slice).is_err());
```

Library name: `view_axes`. This is an independent crate. There is no workspace manifest.

## Install

```sh
unset CARGO_TARGET_DIR
cargo test --offline --target-dir ./target
```

## Level 1 — open a 2-axis slice

Show `depth` and `range`. Hold `bearing` at index 3. `fixed_names` returns `bearing`. `claim_tensor` refuses: a slice is not the tensor.

## Level 2 — library API and failure values

- `Axis { name, extent }`
- `Fixed { name, index, extent }` — `extent` is present so an index outside the unused axis can be refused
- `Slice { shown, fixed }`
- `open(shown, fixed) -> Result<Slice, ViewError>`
- `claim_tensor(slice) -> Result<(), ViewError>` always refuses
- `fixed_names(slice)` returns the unused axis names

`open` refuses empty shown axes, duplicate names, a fixed axis that is also shown, a fixed index outside its extent, and extent 0.

## Level 3 — composition

A later viewer may draw the shown axes. This crate only records which axes are shown and which unused axes are held. `axis-slice` materializes cells. This crate does not.

## Level 4 — what a pass does not prove

A successful `open` does not prove that the slice is the tensor, that unused axes were held at the scientifically right index, or that another slice agrees with this one. `claim_tensor` always returns `a slice is not the tensor`.

Read [docs/guide.md](docs/guide.md) for the slice rules and [docs/agents.md](docs/agents.md) for the call contract.

## License

MIT OR Apache-2.0.
