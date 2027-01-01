use view_axes::{claim_tensor, fixed_names, open, Axis, Fixed, ViewError};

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
fn two_axis_slice_of_three_axis_space_keeps_third_fixed() {
    let slice = open(
        vec![axis("depth", 8), axis("range", 8)],
        vec![held("bearing", 3, 8)],
    )
    .expect("slice");
    assert_eq!(
        slice
            .shown
            .iter()
            .map(|axis| axis.name.as_str())
            .collect::<Vec<_>>(),
        vec!["depth", "range"]
    );
    assert_eq!(fixed_names(&slice), vec!["bearing".to_string()]);
    assert_eq!(slice.fixed[0].index, 3);
    assert_eq!(slice.fixed[0].extent, 8);
}

#[test]
fn claiming_the_tensor_fails() {
    let slice = open(
        vec![axis("depth", 8), axis("range", 8)],
        vec![held("bearing", 3, 8)],
    )
    .expect("slice");
    let err = claim_tensor(&slice).expect_err("slice is not the tensor");
    assert_eq!(err, ViewError::SliceIsNotTheTensor);
    assert_eq!(err.to_string(), "a slice is not the tensor");
}

#[test]
fn duplicate_shown_axis_names_fail() {
    let err = open(
        vec![axis("depth", 8), axis("depth", 8)],
        vec![held("bearing", 0, 8)],
    )
    .expect_err("duplicate shown names");
    assert_eq!(
        err,
        ViewError::DuplicateName {
            name: "depth".to_string()
        }
    );
}

#[test]
fn duplicate_fixed_axis_names_fail() {
    let err = open(
        vec![axis("depth", 8)],
        vec![held("bearing", 0, 8), held("bearing", 1, 8)],
    )
    .expect_err("duplicate fixed names");
    assert_eq!(
        err,
        ViewError::DuplicateName {
            name: "bearing".to_string()
        }
    );
}

#[test]
fn fixed_index_equal_to_extent_fails() {
    let err = open(
        vec![axis("depth", 8), axis("range", 8)],
        vec![held("bearing", 8, 8)],
    )
    .expect_err("index equal to extent");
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
fn huge_product_of_extents_does_not_allocate_that_length() {
    let huge = u64::MAX;
    let slice = open(
        vec![axis("a", huge), axis("b", huge)],
        vec![held("c", huge - 1, huge)],
    )
    .expect("huge extents");
    assert_eq!(slice.shown.len(), 2);
    assert_eq!(slice.fixed.len(), 1);
    assert_eq!(fixed_names(&slice), vec!["c".to_string()]);
    let stored_axes = slice.shown.len() + slice.fixed.len();
    assert_eq!(stored_axes, 3);
}

#[test]
fn empty_shown_axes_fail() {
    let err = open(vec![], vec![held("bearing", 0, 8)]).expect_err("empty shown");
    assert_eq!(err, ViewError::EmptyShown);
}

#[test]
fn extent_zero_fails() {
    let err = open(vec![axis("depth", 0)], vec![]).expect_err("extent 0");
    assert_eq!(
        err,
        ViewError::ExtentZero {
            name: "depth".to_string()
        }
    );
}

#[test]
fn fixed_axis_also_shown_fails() {
    let err = open(
        vec![axis("depth", 8), axis("range", 8)],
        vec![held("depth", 0, 8)],
    )
    .expect_err("fixed also shown");
    assert_eq!(
        err,
        ViewError::FixedAlsoShown {
            name: "depth".to_string()
        }
    );
}

#[test]
fn last_legal_fixed_index_opens() {
    let slice = open(
        vec![axis("depth", 8), axis("range", 8)],
        vec![held("bearing", 7, 8)],
    )
    .expect("index 7 of extent 8");
    assert_eq!(slice.fixed[0].index, 7);
}

#[test]
fn claim_tensor_still_fails_when_no_axis_is_fixed() {
    let slice = open(vec![axis("depth", 8), axis("range", 8)], vec![]).expect("full shown");
    assert!(fixed_names(&slice).is_empty());
    assert_eq!(
        claim_tensor(&slice).unwrap_err().to_string(),
        "a slice is not the tensor"
    );
}
