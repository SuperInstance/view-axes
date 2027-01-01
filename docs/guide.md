# view-axes guide

## Why a slice receipt exists

A space with several large axes has a cell count equal to the product of those extents. That product may be huge. The dense tensor is not allocated. A caller records a picture of the named axes that are shown, and holds every unused axis at a named coordinate.

`view-axes` owns that receipt. It does not fetch cells, draw a picture, or stand in for the tensor.

## Shown axes and fixed axes

`shown` names the axes in the picture. Each shown axis has a name and an extent.

`fixed` names each unused axis, the held index, and that unused axis's extent. The extent is stored so `open` can refuse an index outside `0 .. extent`. Index `i` is legal only when `i < extent`. An index equal to the extent is refused.

The caller names every unused axis. This crate does not invent a missing unused axis, and it does not fill a missing index with 0. The crate does not hold the tensor, so it cannot discover an omitted unused axis.

## What is stored

A successful `Slice` stores:

- `shown`: the shown axes, in caller order
- `fixed`: the unused axes and their held coordinates, in caller order

It does not store cells. It does not store a vector whose length is the product of extents. Huge extents such as `u64::MAX` are legal when every index is in range.

## Refusals

`open` returns one `ViewError` and no slice when:

- shown axes are empty
- an axis name is duplicated
- a fixed axis is also shown
- a fixed index is outside its extent
- an extent is 0

`claim_tensor` always refuses. The reason is `a slice is not the tensor`. Showing every axis of a space is still a slice receipt. It is not the tensor.

## What this crate does not do

It does not materialize a dense tensor, fetch cells, draw a view, or certify that a slice is the full space. A successful receipt is a picture of named axes.
