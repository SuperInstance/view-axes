//! Record a slice view as a picture of named axes.
//!
//! Every unused axis is held at a named fixed coordinate. The crate stores
//! the shown axes and the fixed axes. It does not materialize a dense tensor.
//! The product of extents may be huge. A slice is not the tensor.
//!
//! ```
//! use view_axes::{claim_tensor, fixed_names, open, Axis, Fixed};
//!
//! let slice = open(
//!     vec![
//!         Axis { name: "depth".into(), extent: 8 },
//!         Axis { name: "range".into(), extent: 8 },
//!     ],
//!     vec![Fixed { name: "bearing".into(), index: 3, extent: 8 }],
//! )
//! .unwrap();
//! assert_eq!(fixed_names(&slice), vec!["bearing".to_string()]);
//! assert_eq!(
//!     claim_tensor(&slice).unwrap_err().to_string(),
//!     "a slice is not the tensor"
//! );
//! ```

#![forbid(unsafe_code)]

use std::fmt;

/// One named axis of a space, with its extent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Axis {
    /// Axis name. Names in one slice are unique.
    pub name: String,
    /// Number of legal indices. Extent 0 is refused.
    pub extent: u64,
}

/// One unused axis held at a named fixed coordinate.
///
/// `extent` is stored so `open` can refuse an index outside `0 .. extent`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fixed {
    /// Unused axis name.
    pub name: String,
    /// Held coordinate. Legal only when `index < extent`.
    pub index: u64,
    /// Extent of the unused axis. Extent 0 is refused.
    pub extent: u64,
}

/// A slice view: shown axes, plus every named unused axis held fixed.
///
/// This record is a picture of named axes. It is not the tensor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slice {
    /// Axes shown in the picture, in caller order.
    pub shown: Vec<Axis>,
    /// Unused axes held at named coordinates, in caller order.
    pub fixed: Vec<Fixed>,
}

/// Named refusal. A refused call returns one reason and no slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewError {
    /// `open` received no shown axes.
    EmptyShown,
    /// The same axis name appears more than once.
    DuplicateName { name: String },
    /// A fixed axis is also listed among the shown axes.
    FixedAlsoShown { name: String },
    /// A fixed index is outside `0 .. extent`.
    IndexOutOfRange {
        name: String,
        index: u64,
        extent: u64,
    },
    /// An axis extent is 0.
    ExtentZero { name: String },
    /// The caller asked to treat the slice as the full tensor.
    SliceIsNotTheTensor,
}

impl fmt::Display for ViewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyShown => write!(f, "shown axes are empty"),
            Self::DuplicateName { name } => write!(f, "duplicate axis name: {name}"),
            Self::FixedAlsoShown { name } => {
                write!(f, "fixed axis {name} is also shown")
            }
            Self::IndexOutOfRange {
                name,
                index,
                extent,
            } => write!(f, "fixed index {index} outside {name} extent {extent}"),
            Self::ExtentZero { name } => write!(f, "axis {name} has extent 0"),
            Self::SliceIsNotTheTensor => write!(f, "a slice is not the tensor"),
        }
    }
}

impl std::error::Error for ViewError {}

/// Open a slice view from shown axes and fixed unused axes.
///
/// Refuses empty shown axes, duplicate names, a fixed axis that is also
/// shown, a fixed index outside its extent, and extent 0. Stores only the
/// shown axes and the fixed axes. Does not allocate a dense tensor.
pub fn open(shown: Vec<Axis>, fixed: Vec<Fixed>) -> Result<Slice, ViewError> {
    if shown.is_empty() {
        return Err(ViewError::EmptyShown);
    }

    let mut names: Vec<&str> = Vec::with_capacity(shown.len() + fixed.len());

    for axis in &shown {
        if axis.extent == 0 {
            return Err(ViewError::ExtentZero {
                name: axis.name.clone(),
            });
        }
        if names.iter().any(|seen| *seen == axis.name) {
            return Err(ViewError::DuplicateName {
                name: axis.name.clone(),
            });
        }
        names.push(axis.name.as_str());
    }

    for held in &fixed {
        if held.extent == 0 {
            return Err(ViewError::ExtentZero {
                name: held.name.clone(),
            });
        }
        if shown.iter().any(|axis| axis.name == held.name) {
            return Err(ViewError::FixedAlsoShown {
                name: held.name.clone(),
            });
        }
        if names.iter().any(|seen| *seen == held.name) {
            return Err(ViewError::DuplicateName {
                name: held.name.clone(),
            });
        }
        if held.index >= held.extent {
            return Err(ViewError::IndexOutOfRange {
                name: held.name.clone(),
                index: held.index,
                extent: held.extent,
            });
        }
        names.push(held.name.as_str());
    }

    Ok(Slice { shown, fixed })
}

/// Refuse a claim that the slice is the full tensor.
///
/// Always returns `ViewError::SliceIsNotTheTensor`. A slice view is a
/// picture of named axes. It is not the tensor.
pub fn claim_tensor(_slice: &Slice) -> Result<(), ViewError> {
    Err(ViewError::SliceIsNotTheTensor)
}

/// Unused axis names, in the order stored on the slice.
pub fn fixed_names(slice: &Slice) -> Vec<String> {
    slice.fixed.iter().map(|held| held.name.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axis(name: &str, extent: u64) -> Axis {
        Axis {
            name: name.to_string(),
            extent,
        }
    }

    fn held(name: &str, index: u64, extent: u64) -> Fixed {
        Fixed {
            name: name.to_string(),
            index,
            extent,
        }
    }

    #[test]
    fn two_axis_slice_keeps_the_third_axis_fixed() {
        let slice = open(
            vec![axis("depth", 8), axis("range", 8)],
            vec![held("bearing", 3, 8)],
        )
        .unwrap();
        assert_eq!(slice.shown.len(), 2);
        assert_eq!(slice.shown[0].name, "depth");
        assert_eq!(slice.shown[1].name, "range");
        assert_eq!(slice.fixed.len(), 1);
        assert_eq!(slice.fixed[0].name, "bearing");
        assert_eq!(slice.fixed[0].index, 3);
        assert_eq!(fixed_names(&slice), vec!["bearing".to_string()]);
    }

    #[test]
    fn claiming_the_tensor_fails() {
        let slice = open(
            vec![axis("depth", 8), axis("range", 8)],
            vec![held("bearing", 3, 8)],
        )
        .unwrap();
        let err = claim_tensor(&slice).unwrap_err();
        assert_eq!(err, ViewError::SliceIsNotTheTensor);
        assert_eq!(err.to_string(), "a slice is not the tensor");
    }

    #[test]
    fn duplicate_axis_names_fail() {
        let err = open(
            vec![axis("depth", 8), axis("depth", 4)],
            vec![held("bearing", 0, 8)],
        )
        .unwrap_err();
        assert_eq!(
            err,
            ViewError::DuplicateName {
                name: "depth".to_string()
            }
        );
    }

    #[test]
    fn fixed_index_equal_to_extent_fails() {
        let err = open(
            vec![axis("depth", 8), axis("range", 8)],
            vec![held("bearing", 8, 8)],
        )
        .unwrap_err();
        assert_eq!(
            err,
            ViewError::IndexOutOfRange {
                name: "bearing".to_string(),
                index: 8,
                extent: 8,
            }
        );
    }

    #[test]
    fn huge_extents_store_only_axes_not_the_product() {
        let huge = 1_000_000_000_000u64;
        let slice = open(
            vec![axis("depth", huge), axis("range", huge)],
            vec![held("bearing", 0, huge)],
        )
        .unwrap();
        assert_eq!(slice.shown.len(), 2);
        assert_eq!(slice.fixed.len(), 1);
        assert_eq!(slice.shown[0].extent, huge);
        assert_eq!(slice.shown[1].extent, huge);
        assert_eq!(slice.fixed[0].extent, huge);
        // Stored length is the axis count. The product of extents is not a length.
        let stored = slice.shown.len() + slice.fixed.len();
        assert_eq!(stored, 3);
        assert!(stored < usize::try_from(huge).unwrap_or(usize::MAX));
    }
}
