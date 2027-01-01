use compute::{Dim, Shape, Size, SizeId};

// [compute::Dim::from.1]
#[test]
fn dim_from_usize_returns_fixed() {
    assert_eq!(Dim::from(5usize), Dim::Fixed(5));
    assert_eq!(Dim::from(0usize), Dim::Fixed(0));
    assert_eq!(Dim::from(100usize), Dim::Fixed(100));
}

// [compute::Dim.1]
#[test]
fn dim_add_returns_add_variant() {
    let result = Dim::Fixed(3) + Dim::Fixed(4);
    match result {
        Dim::Add(lhs, rhs) => {
            assert_eq!(*lhs, Dim::Fixed(3));
            assert_eq!(*rhs, Dim::Fixed(4));
        }
        _ => panic!("expected Dim::Add"),
    }
}

// [compute::Dim.1]
#[test]
fn dim_sub_returns_sub_variant() {
    let result = Dim::Fixed(5) - Dim::Fixed(2);
    match result {
        Dim::Sub(lhs, rhs) => {
            assert_eq!(*lhs, Dim::Fixed(5));
            assert_eq!(*rhs, Dim::Fixed(2));
        }
        _ => panic!("expected Dim::Sub"),
    }
}

// [compute::Dim.1]
#[test]
fn dim_mul_returns_mul_variant() {
    let result = Dim::Fixed(3) * Dim::Fixed(4);
    match result {
        Dim::Mul(lhs, rhs) => {
            assert_eq!(*lhs, Dim::Fixed(3));
            assert_eq!(*rhs, Dim::Fixed(4));
        }
        _ => panic!("expected Dim::Mul"),
    }
}

// [compute::Dim.1]
#[test]
fn dim_div_returns_div_variant() {
    let result = Dim::Fixed(10) / Dim::Fixed(3);
    match result {
        Dim::Div(lhs, rhs) => {
            assert_eq!(*lhs, Dim::Fixed(10));
            assert_eq!(*rhs, Dim::Fixed(3));
        }
        _ => panic!("expected Dim::Div"),
    }
}

// [compute::Dim.2]
#[test]
fn dim_fixed_zero_value_is_zero() {
    assert_eq!(Dim::Fixed(0).value(|_| None), Some(0));
    let s = Shape::fixed(&[3, 0, 5]);
    assert_eq!(s.count().value(|_| None), Some(0));
}

// [compute::Dim::value.1]
#[test]
fn dim_value_fixed_returns_fixed_value() {
    assert_eq!(Dim::Fixed(7).value(|_| None), Some(7));
    assert_eq!(Dim::Fixed(0).value(|_| None), Some(0));
}

// [compute::Dim::value.1]
#[test]
fn dim_value_size_uses_sizes_fn() {
    let d = Dim::Size(SizeId(0));
    assert_eq!(
        d.value(|id| if id.0 == 0 { Some(5) } else { None }),
        Some(5)
    );
}

// [compute::Dim::value.1]
#[test]
fn dim_value_add_computes_sum() {
    let d = Dim::Fixed(3) + Dim::Fixed(4);
    assert_eq!(d.value(|_| None), Some(7));
}

// [compute::Dim::value.1]
#[test]
fn dim_value_sub_computes_difference() {
    let d = Dim::Fixed(7) - Dim::Fixed(3);
    assert_eq!(d.value(|_| None), Some(4));
}

// [compute::Dim::value.1]
#[test]
fn dim_value_mul_computes_product() {
    let d = Dim::Fixed(3) * Dim::Fixed(4);
    assert_eq!(d.value(|_| None), Some(12));
}

// [compute::Dim::value.1]
#[test]
fn dim_value_div_rounds_down() {
    let d = Dim::Fixed(7) / Dim::Fixed(2);
    assert_eq!(d.value(|_| None), Some(3));
    let d = Dim::Fixed(8) / Dim::Fixed(2);
    assert_eq!(d.value(|_| None), Some(4));
}

// [compute::Dim::value.1]
#[test]
fn dim_value_nested_expression_with_sizes() {
    // (s0 + s1) * Fixed(2) where s0=3, s1=4 => 14
    let s0 = Dim::Size(SizeId(0));
    let s1 = Dim::Size(SizeId(1));
    let d = (s0 + s1) * Dim::Fixed(2);
    let result = d.value(|id| match id.0 {
        0 => Some(3),
        1 => Some(4),
        _ => None,
    });
    assert_eq!(result, Some(14));
}

// [compute::Dim::value.2]
#[test]
fn dim_value_none_when_size_missing() {
    assert_eq!(Dim::Size(SizeId(0)).value(|_| None), None);
}

// [compute::Dim::value.2]
#[test]
fn dim_value_none_when_subtraction_underflows() {
    let d = Dim::Fixed(2) - Dim::Fixed(5);
    assert_eq!(d.value(|_| None), None);
}

// [compute::Dim::value.2]
#[test]
fn dim_value_none_when_division_by_zero() {
    let d = Dim::Fixed(5) / Dim::Fixed(0);
    assert_eq!(d.value(|_| None), None);
}

// [compute::Dim::value.2]
#[test]
fn dim_value_none_propagates_from_missing_size() {
    let d = Dim::Size(SizeId(0)) + Dim::Fixed(3);
    assert_eq!(d.value(|_| None), None);
}

// [compute::Dim::bounds.1]
#[test]
fn dim_bounds_fixed() {
    assert_eq!(Dim::Fixed(5).bounds(&[]), Some((5, 5)));
    assert_eq!(Dim::Fixed(0).bounds(&[]), Some((0, 0)));
}

// [compute::Dim::bounds.1]
#[test]
fn dim_bounds_size_uses_min_and_max() {
    let sizes = vec![Size {
        name: "n".to_string(),
        min: 2,
        max: 8,
    }];
    assert_eq!(Dim::Size(SizeId(0)).bounds(&sizes), Some((2, 8)));
}

// [compute::Dim::bounds.1]
#[test]
fn dim_bounds_add_interval() {
    let sizes = vec![Size {
        name: "n".to_string(),
        min: 2,
        max: 8,
    }];
    // Fixed(3) + Size(0)[2,8]: (3+2, 3+8) = (5, 11)
    let d = Dim::Fixed(3) + Dim::Size(SizeId(0));
    assert_eq!(d.bounds(&sizes), Some((5, 11)));
}

// [compute::Dim::bounds.1]
#[test]
fn dim_bounds_sub_valid() {
    // Fixed(10) - Fixed(3): (7, 7)
    let d = Dim::Fixed(10) - Dim::Fixed(3);
    assert_eq!(d.bounds(&[]), Some((7, 7)));
}

// [compute::Dim::bounds.1]
#[test]
fn dim_bounds_sub_interval() {
    let sizes = vec![Size {
        name: "n".to_string(),
        min: 5,
        max: 10,
    }];
    // Size(0)[5,10] - Fixed(3): (5-3, 10-3) = (2, 7)
    let d = Dim::Size(SizeId(0)) - Dim::Fixed(3);
    assert_eq!(d.bounds(&sizes), Some((2, 7)));
}

// [compute::Dim::bounds.1]
#[test]
fn dim_bounds_mul_interval() {
    let sizes = vec![Size {
        name: "n".to_string(),
        min: 2,
        max: 4,
    }];
    // Fixed(3) * Size(0)[2,4]: (6, 12)
    let d = Dim::Fixed(3) * Dim::Size(SizeId(0));
    assert_eq!(d.bounds(&sizes), Some((6, 12)));
}

// [compute::Dim::bounds.1]
#[test]
fn dim_bounds_div_rounds_down() {
    // Fixed(7) / Fixed(2): (3, 3)
    let d = Dim::Fixed(7) / Dim::Fixed(2);
    assert_eq!(d.bounds(&[]), Some((3, 3)));
}

// [compute::Dim::bounds.1]
#[test]
fn dim_bounds_div_interval() {
    let sizes = vec![Size {
        name: "n".to_string(),
        min: 4,
        max: 12,
    }];
    // Size(0)[4,12] / Fixed(3): (4/3, 12/3) = (1, 4)
    let d = Dim::Size(SizeId(0)) / Dim::Fixed(3);
    assert_eq!(d.bounds(&sizes), Some((1, 4)));
}

// [compute::Dim::bounds.2]
#[test]
fn dim_bounds_none_when_size_not_present() {
    assert_eq!(Dim::Size(SizeId(0)).bounds(&[]), None);
}

// [compute::Dim::bounds.2]
#[test]
fn dim_bounds_none_when_size_index_out_of_range() {
    let sizes = vec![Size {
        name: "n".to_string(),
        min: 2,
        max: 8,
    }];
    // SizeId(1) is beyond the slice (only SizeId(0) available)
    assert_eq!(Dim::Size(SizeId(1)).bounds(&sizes), None);
}

// [compute::Dim::bounds.2]
#[test]
fn dim_bounds_none_when_subtraction_can_underflow() {
    // Fixed(3) - Fixed(5): 3 < 5, minimum underflows
    let d = Dim::Fixed(3) - Dim::Fixed(5);
    assert_eq!(d.bounds(&[]), None);
}

// [compute::Dim::bounds.2]
#[test]
fn dim_bounds_none_when_subtraction_min_can_underflow() {
    // Size(0)[3,10] - Fixed(5): min is 3-5 which underflows
    let sizes = vec![Size {
        name: "n".to_string(),
        min: 3,
        max: 10,
    }];
    let d = Dim::Size(SizeId(0)) - Dim::Fixed(5);
    assert_eq!(d.bounds(&sizes), None);
}

// [compute::Dim::bounds.2]
#[test]
fn dim_bounds_none_when_divisor_is_fixed_zero() {
    let d = Dim::Fixed(5) / Dim::Fixed(0);
    assert_eq!(d.bounds(&[]), None);
}

// [compute::Dim::bounds.2]
#[test]
fn dim_bounds_none_when_divisor_min_is_zero() {
    // Size(0)[0,3]: divisor can be 0
    let sizes = vec![Size {
        name: "n".to_string(),
        min: 0,
        max: 3,
    }];
    let d = Dim::Fixed(5) / Dim::Size(SizeId(0));
    assert_eq!(d.bounds(&sizes), None);
}

// [compute::Dim::same.1]
#[test]
fn dim_same_equal_fixed() {
    assert!(Dim::Fixed(5).same(&Dim::Fixed(5)));
    assert!(Dim::Fixed(0).same(&Dim::Fixed(0)));
}

// [compute::Dim::same.1]
#[test]
fn dim_same_different_fixed_returns_false() {
    assert!(!Dim::Fixed(5).same(&Dim::Fixed(6)));
    assert!(!Dim::Fixed(0).same(&Dim::Fixed(1)));
}

// [compute::Dim::same.1]
#[test]
fn dim_same_different_sizes_returns_false() {
    // SizeId(0) and SizeId(1) can take different values
    assert!(!Dim::Size(SizeId(0)).same(&Dim::Size(SizeId(1))));
}

// [compute::Dim::same.1]
#[test]
fn dim_same_fixed_vs_size_returns_false() {
    // Fixed(5) can disagree with Size(0) for some size value
    assert!(!Dim::Fixed(5).same(&Dim::Size(SizeId(0))));
}

// [compute::Dim::same.2]
#[test]
fn dim_same_add_is_commutative() {
    let a = Dim::Size(SizeId(0));
    let b = Dim::Size(SizeId(1));
    let ab = a.clone() + b.clone();
    let ba = b + a;
    assert!(ab.same(&ba));
}

// [compute::Dim::same.2]
#[test]
fn dim_same_mul_is_commutative() {
    let a = Dim::Size(SizeId(0));
    let b = Dim::Size(SizeId(1));
    let ab = a.clone() * b.clone();
    let ba = b * a;
    assert!(ab.same(&ba));
}

// [compute::Dim::same.2]
#[test]
fn dim_same_add_is_associative() {
    let a = Dim::Size(SizeId(0));
    let b = Dim::Size(SizeId(1));
    let c = Dim::Size(SizeId(2));
    let left_assoc = (a.clone() + b.clone()) + c.clone();
    let right_assoc = a + (b + c);
    assert!(left_assoc.same(&right_assoc));
}

// [compute::Dim::same.2]
#[test]
fn dim_same_mul_is_associative() {
    let a = Dim::Size(SizeId(0));
    let b = Dim::Size(SizeId(1));
    let c = Dim::Size(SizeId(2));
    let left_assoc = (a.clone() * b.clone()) * c.clone();
    let right_assoc = a * (b * c);
    assert!(left_assoc.same(&right_assoc));
}

// [compute::Dim::same.2]
#[test]
fn dim_same_fixed_add_combined() {
    // Fixed(2) + Fixed(3) same as Fixed(5)
    let a = Dim::Fixed(2) + Dim::Fixed(3);
    assert!(a.same(&Dim::Fixed(5)));
    assert!(Dim::Fixed(5).same(&a));
}

// [compute::Dim::same.2]
#[test]
fn dim_same_fixed_mul_combined() {
    // Fixed(2) * Fixed(3) same as Fixed(6)
    let a = Dim::Fixed(2) * Dim::Fixed(3);
    assert!(a.same(&Dim::Fixed(6)));
    assert!(Dim::Fixed(6).same(&a));
}

// [compute::Shape::fixed.1]
#[test]
fn shape_fixed_creates_fixed_dims() {
    let s = Shape::fixed(&[3, 4, 5]);
    assert_eq!(s.0, vec![Dim::Fixed(3), Dim::Fixed(4), Dim::Fixed(5)]);
}

// [compute::Shape::fixed.1]
#[test]
fn shape_fixed_empty_creates_empty_shape() {
    let s = Shape::fixed(&[]);
    assert!(s.0.is_empty());
}

// [compute::Shape::rank.1]
#[test]
fn shape_rank_counts_dimensions() {
    assert_eq!(Shape::fixed(&[]).rank(), 0);
    assert_eq!(Shape::fixed(&[5]).rank(), 1);
    assert_eq!(Shape::fixed(&[3, 4]).rank(), 2);
    assert_eq!(Shape::fixed(&[3, 4, 5]).rank(), 3);
}

// [compute::Shape::count.1]
#[test]
fn shape_count_rank_0_is_fixed_1() {
    assert_eq!(Shape::fixed(&[]).count(), Dim::Fixed(1));
}

// [compute::Shape::count.1]
#[test]
fn shape_count_product_value() {
    let s = Shape::fixed(&[3, 4]);
    assert_eq!(s.count().value(|_| None), Some(12));
}

// [compute::Shape::count.1]
#[test]
fn shape_count_single_dim() {
    assert_eq!(Shape::fixed(&[7]).count().value(|_| None), Some(7));
}

// [compute::Shape::count.1]
#[test]
fn shape_count_with_zero_dim() {
    assert_eq!(Shape::fixed(&[3, 0, 5]).count().value(|_| None), Some(0));
}

// [compute::Shape::same.1]
#[test]
fn shape_same_empty_shapes() {
    assert!(Shape::fixed(&[]).same(&Shape::fixed(&[])));
}

// [compute::Shape::same.1]
#[test]
fn shape_same_equal_shapes() {
    assert!(Shape::fixed(&[3, 4]).same(&Shape::fixed(&[3, 4])));
}

// [compute::Shape::same.1]
#[test]
fn shape_same_different_ranks_returns_false() {
    assert!(!Shape::fixed(&[3, 4]).same(&Shape::fixed(&[3, 4, 5])));
}

// [compute::Shape::same.1]
#[test]
fn shape_same_different_dims_returns_false() {
    assert!(!Shape::fixed(&[3, 4]).same(&Shape::fixed(&[3, 5])));
}

// [compute::Shape::same.1]
#[test]
fn shape_same_uses_dim_same() {
    // Shapes where dims are same via Dim::same commutativity
    let a = Shape(vec![Dim::Size(SizeId(0)) + Dim::Size(SizeId(1))]);
    let b = Shape(vec![Dim::Size(SizeId(1)) + Dim::Size(SizeId(0))]);
    assert!(a.same(&b));
}

// [compute::Shape::value.1]
#[test]
fn shape_value_fixed_dims() {
    let s = Shape::fixed(&[3, 4]);
    assert_eq!(s.value(|_| None), Some(vec![3, 4]));
}

// [compute::Shape::value.1]
#[test]
fn shape_value_with_sizes() {
    let s = Shape(vec![Dim::Size(SizeId(0)), Dim::Fixed(4)]);
    assert_eq!(
        s.value(|id| if id.0 == 0 { Some(3) } else { None }),
        Some(vec![3, 4])
    );
}

// [compute::Shape::value.1]
#[test]
fn shape_value_none_when_dim_missing_size() {
    let s = Shape(vec![Dim::Size(SizeId(0)), Dim::Fixed(4)]);
    assert_eq!(s.value(|_| None), None);
}

// [compute::Shape::value.1]
#[test]
fn shape_value_empty_shape() {
    let s = Shape::fixed(&[]);
    assert_eq!(s.value(|_| None), Some(vec![]));
}
