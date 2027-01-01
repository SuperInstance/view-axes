# view-axes agent contract

## Call

```rust
open(shown, fixed) -> Result<Slice, ViewError>
claim_tensor(slice) -> Result<(), ViewError>
fixed_names(slice) -> Vec<String>
```

- `shown`: `Vec<Axis>` with `Axis { name, extent }`. At least one shown axis.
- `fixed`: `Vec<Fixed>` with `Fixed { name, index, extent }`. One entry for each unused axis the caller names.
- Axis names in one call are unique across `shown` and `fixed`.
- Each extent is `>= 1`. Each fixed `index` is in `0 .. extent`.
- `Fixed` carries `extent` so an index outside the unused axis can be refused. The suggested `{ name, index }` pair cannot check that bound.

## Success

`Slice` names:

- `shown`: the shown axes, in caller order
- `fixed`: unused axes held at named coordinates, in caller order

`fixed_names` returns those unused axis names in the same order.

A 2-axis slice of a 3-axis space keeps the third axis fixed. Stored length is the axis count. The product of extents is not allocated.

## Failure

A refused call returns one `ViewError` and no slice.

| Reason | When |
|---|---|
| `EmptyShown` | `shown` is empty. |
| `DuplicateName` | The same axis name appears more than once. |
| `FixedAlsoShown` | A fixed axis is also listed in `shown`. |
| `IndexOutOfRange` | A fixed index is outside `0 .. extent`, including an index equal to the extent. |
| `ExtentZero` | An axis extent is 0. |
| `SliceIsNotTheTensor` | `claim_tensor` was asked to treat the slice as the tensor. |

`claim_tensor` always refuses. Display text: `a slice is not the tensor`.

No silent repair. No default unused index. No dense allocation.

## Invariants

- Shown axis names are unique.
- Fixed axis names are unique and disjoint from shown names.
- Every stored fixed index is inside `0 .. extent`.
- Every stored extent is at least 1.
- The slice stores shown axes and fixed axes only.
- A slice is not the tensor.

## Out of scope

Cell materialization, dense tensors, drawing, animation, GPU, PNG, HTML, and proof. Those jobs belong to later crates or to the caller. This crate does not depend on `axis-slice`.

## Does not prove

A successful slice receipt does not prove:

- that the slice is the full tensor
- that the caller named every unused axis of a space this crate never saw
- that unused axes were held at the scientifically right index
- that another slice, with different fixed indices, agrees with this slice
- that two shown-axis sets describe the same structure
- that a later viewer picture is a measurement certificate

`claim_tensor` always returns `SliceIsNotTheTensor`.
