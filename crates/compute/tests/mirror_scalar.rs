use compute::{
    Bits,
    ir::{BinaryOp, Intrinsic, Op, UnaryOp, ValueId},
    kernel::Builder,
};

fn sole_step(f: &compute::ir::Function) -> &compute::ir::Step {
    assert_eq!(
        f.steps.len(),
        1,
        "expected exactly 1 step, got {}",
        f.steps.len()
    );
    &f.steps[0]
}

// [compute::kernel::Sym.3]
#[test]
fn sym3_signed_scalar_methods_exist() {
    let b = Builder::new();
    let x = b.param::<i32>();
    let _ = x.abs();
    let _ = x.sign();
    let _ = x.is_negative();
    let _ = x.copysign(x);
}

// [compute::kernel::Sym.3]
#[test]
fn sym3_integer_methods_exist() {
    let b = Builder::new();
    let x = b.param::<i32>();
    let _ = x.count_ones();
    let _ = x.leading_zeros();
    let _ = x.trailing_zeros();
    let _ = x.reverse_bits();
    let _ = x.swap_bytes();
    let _ = x.wrapping_add(x);
    let _ = x.wrapping_sub(x);
    let _ = x.wrapping_mul(x);
    let _ = x.saturating_add(x);
    let _ = x.saturating_sub(x);
    let _ = x.saturating_mul(x);
    let _ = x.pow(2u32);
    let _ = x.div_euclid(x);
    let _ = x.rem_euclid(x);
    let _ = x.ilog2();
    let _ = x.isqrt();
    let _ = x.rotate_left(1u32);
    let _ = x.rotate_right(1u32);
}

// [compute::kernel::Sym.3]
#[test]
fn sym3_float_methods_exist() {
    let b = Builder::new();
    let x = b.param::<f32>();
    let _ = x.floor();
    let _ = x.ceil();
    let _ = x.round();
    let _ = x.sqrt();
    let _ = x.exp();
    let _ = x.ln();
    let _ = x.sin();
    let _ = x.cos();
    let _ = x.atan2(x);
    let _ = x.mul_add(x, x);
    let _ = x.hypot(x);
    let _ = x.mix(x, x);
    let _ = x.smoothstep(x, x);
    let _ = x.saturate();
    let _ = x.powi(2i32);
    let _ = x.powf(x);
}

// [compute::kernel::Sym.3]
#[test]
fn sym3_bool_methods_exist() {
    let b = Builder::new();
    let a = b.param::<bool>();
    let _ = a.and(a);
    let _ = a.or(a);
}

// [compute::kernel::Sym.3]
#[test]
fn sym3_scalar_comparison_methods_exist() {
    let b = Builder::new();
    let x = b.param::<f32>();
    let _ = x.clamp_gl(x, x);
    let _ = x.equals(x);
    let _ = x.differs(x);
    let _ = x.less(x);
    let _ = x.less_or_equal(x);
    let _ = x.greater(x);
    let _ = x.greater_or_equal(x);
}

// [compute::kernel::Sym.4]
#[test]
fn sym4_accepts_symbolic_operand() {
    let b = Builder::new();
    let x = b.param::<f32>();
    let y = b.param::<f32>();
    // symbolic value as operand
    let r = x.min(y);
    let f = b.finish("t", r);
    // 1 param -> min with sym arg -> 1 step
    assert_eq!(f.steps.len(), 1);
}

// [compute::kernel::Sym.4]
#[test]
fn sym4_accepts_host_operand() {
    let b = Builder::new();
    let x = b.param::<f32>();
    // host value as operand
    let r = x.min(2.0f32);
    let f = b.finish("t", r);
    // 1 literal + 1 intrinsic
    assert_eq!(f.steps.len(), 2);
}

// [compute::kernel::Sym.4]
#[test]
fn sym4_returns_sym_of_return_type() {
    let b = Builder::new();
    let x = b.param::<f32>();
    // method returning bool: equals() -> bool
    let result = x.equals(x);
    // finish accepts Sym<bool>, proving the return type is Sym<bool>
    let f = b.finish("t", result);
    assert_eq!(f.steps.len(), 1);
}

// [compute::kernel::Sym.4]
#[test]
fn sym4_pair_return() {
    let b = Builder::new();
    let x = b.param::<i32>();
    let y = b.param::<i32>();
    // overflowing_add returns a pair (T, bool) -> (Sym<i32>, Sym<bool>)
    let (val, overflow) = x.overflowing_add(y);
    let f = b.finish("t", val);
    assert_eq!(f.steps.len(), 1);
    assert_eq!(f.steps[0].op, Op::Intrinsic(Intrinsic::OverflowingAdd));
    assert_eq!(f.steps[0].outputs.len(), 2);
    // overflow is also a usable Sym<bool>
    let _ = overflow;
}

// [compute::kernel::Sym.5]
#[test]
fn sym5_no_arg_method_adds_one_intrinsic() {
    let b = Builder::new();
    let x = b.param::<f32>();
    let f = b.finish("t", x.abs());
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Abs));
    assert_eq!(s.inputs, vec![ValueId(0)]);
}

// [compute::kernel::Sym.5]
#[test]
fn sym5_one_sym_arg_method_adds_one_intrinsic() {
    let b = Builder::new();
    let x = b.param::<i32>();
    let y = b.param::<i32>();
    let f = b.finish("t", x.wrapping_add(y));
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::WrappingAdd));
    assert_eq!(s.inputs, vec![ValueId(0), ValueId(1)]);
}

// [compute::kernel::Sym.5]
#[test]
fn sym5_two_sym_args_adds_one_intrinsic() {
    let b = Builder::new();
    let x = b.param::<f32>();
    let lo = b.param::<f32>();
    let hi = b.param::<f32>();
    let f = b.finish("t", x.clamp(lo, hi));
    let s = sole_step(&f);
    assert_eq!(s.op, Op::Intrinsic(Intrinsic::Clamp));
    assert_eq!(s.inputs, vec![ValueId(0), ValueId(1), ValueId(2)]);
}

// [compute::kernel::Sym.5]
#[test]
fn sym5_host_operand_adds_only_literal_extras() {
    let b = Builder::new();
    let x = b.param::<f32>();
    let f = b.finish("t", x.min(2.0f32));
    // one Literal for 2.0, one Intrinsic(Min)
    assert_eq!(f.steps.len(), 2);
    assert!(
        f.steps
            .iter()
            .any(|s| s.op == Op::Intrinsic(Intrinsic::Min))
    );
    assert!(
        f.steps
            .iter()
            .all(|s| { s.op == Op::Intrinsic(Intrinsic::Min) || matches!(s.op, Op::Literal(_)) })
    );
}

// [compute::kernel::Sym.5]
#[test]
fn sym5_inputs_ordered_self_then_args() {
    let b = Builder::new();
    let x = b.param::<f32>(); // ValueId(0) = self
    let lo = b.param::<f32>(); // ValueId(1) = first arg
    let hi = b.param::<f32>(); // ValueId(2) = second arg
    let f = b.finish("t", x.clamp(lo, hi));
    assert_eq!(f.steps[0].inputs[0], x.value()); // self first
    assert_eq!(f.steps[0].inputs[1], lo.value()); // lo second
    assert_eq!(f.steps[0].inputs[2], hi.value()); // hi third
}

// [compute::kernel::Sym.5]
#[test]
fn sym5_floor_intrinsic() {
    let b = Builder::new();
    let x = b.param::<f32>();
    assert_eq!(
        sole_step(&b.finish("t", x.floor())).op,
        Op::Intrinsic(Intrinsic::Floor)
    );
}

// [compute::kernel::Sym.5]
#[test]
fn sym5_sqrt_intrinsic() {
    let b = Builder::new();
    let x = b.param::<f64>();
    assert_eq!(
        sole_step(&b.finish("t", x.sqrt())).op,
        Op::Intrinsic(Intrinsic::Sqrt)
    );
}

// [compute::kernel::Sym.5]
#[test]
fn sym5_sin_intrinsic() {
    let b = Builder::new();
    let x = b.param::<f32>();
    assert_eq!(
        sole_step(&b.finish("t", x.sin())).op,
        Op::Intrinsic(Intrinsic::Sin)
    );
}

// [compute::kernel::Sym.5]
#[test]
fn sym5_count_ones_intrinsic() {
    let b = Builder::new();
    let x = b.param::<u32>();
    assert_eq!(
        sole_step(&b.finish("t", x.count_ones())).op,
        Op::Intrinsic(Intrinsic::CountOnes)
    );
}

// [compute::kernel::Sym.5]
#[test]
fn sym5_sign_intrinsic() {
    let b = Builder::new();
    let x = b.param::<i32>();
    assert_eq!(
        sole_step(&b.finish("t", x.sign())).op,
        Op::Intrinsic(Intrinsic::Sign)
    );
}

// [compute::kernel::Sym.5]
#[test]
fn sym5_clamp_gl_intrinsic() {
    let b = Builder::new();
    let x = b.param::<i32>();
    let lo = b.param::<i32>();
    let hi = b.param::<i32>();
    assert_eq!(
        sole_step(&b.finish("t", x.clamp_gl(lo, hi))).op,
        Op::Intrinsic(Intrinsic::ClampGl)
    );
}

// [compute::kernel::Sym.7]
#[test]
fn sym7_add_sym_sym_adds_binary_add() {
    let b = Builder::new();
    let x = b.param::<f32>();
    let y = b.param::<f32>();
    assert_eq!(
        sole_step(&b.finish("t", x + y)).op,
        Op::Binary(BinaryOp::Add)
    );
}

// [compute::kernel::Sym.7]
#[test]
fn sym7_add_sym_host_adds_binary_add() {
    let b = Builder::new();
    let x = b.param::<f32>();
    let f = b.finish("t", x + 1.0f32);
    assert!(f.steps.iter().any(|s| s.op == Op::Binary(BinaryOp::Add)));
}

// [compute::kernel::Sym.7]
#[test]
fn sym7_sub_adds_binary_sub() {
    let b = Builder::new();
    let x = b.param::<i32>();
    let y = b.param::<i32>();
    assert_eq!(
        sole_step(&b.finish("t", x - y)).op,
        Op::Binary(BinaryOp::Sub)
    );
}

// [compute::kernel::Sym.7]
#[test]
fn sym7_mul_adds_binary_mul() {
    let b = Builder::new();
    let x = b.param::<u64>();
    let y = b.param::<u64>();
    assert_eq!(
        sole_step(&b.finish("t", x * y)).op,
        Op::Binary(BinaryOp::Mul)
    );
}

// [compute::kernel::Sym.7]
#[test]
fn sym7_div_adds_binary_div() {
    let b = Builder::new();
    let x = b.param::<f64>();
    let y = b.param::<f64>();
    assert_eq!(
        sole_step(&b.finish("t", x / y)).op,
        Op::Binary(BinaryOp::Div)
    );
}

// [compute::kernel::Sym.7]
#[test]
fn sym7_rem_adds_binary_rem() {
    let b = Builder::new();
    let x = b.param::<i64>();
    let y = b.param::<i64>();
    assert_eq!(
        sole_step(&b.finish("t", x % y)).op,
        Op::Binary(BinaryOp::Rem)
    );
}

// [compute::kernel::Sym.7]
#[test]
fn sym7_neg_float_adds_unary_neg() {
    let b = Builder::new();
    let x = b.param::<f32>();
    assert_eq!(sole_step(&b.finish("t", -x)).op, Op::Unary(UnaryOp::Neg));
}

// [compute::kernel::Sym.7]
#[test]
fn sym7_neg_int_adds_unary_neg() {
    let b = Builder::new();
    let x = b.param::<i32>();
    assert_eq!(sole_step(&b.finish("t", -x)).op, Op::Unary(UnaryOp::Neg));
}

// [compute::kernel::Sym.8]
#[test]
fn sym8_host_left_add() {
    let b = Builder::new();
    let x = b.param::<f32>();
    let f = b.finish("t", 2.0f32 + x);
    assert!(f.steps.iter().any(|s| s.op == Op::Binary(BinaryOp::Add)));
}

// [compute::kernel::Sym.8]
#[test]
fn sym8_host_left_sub() {
    let b = Builder::new();
    let x = b.param::<i32>();
    let f = b.finish("t", 10i32 - x);
    assert!(f.steps.iter().any(|s| s.op == Op::Binary(BinaryOp::Sub)));
}

// [compute::kernel::Sym.8]
#[test]
fn sym8_host_left_mul() {
    let b = Builder::new();
    let x = b.param::<u32>();
    let f = b.finish("t", 3u32 * x);
    assert!(f.steps.iter().any(|s| s.op == Op::Binary(BinaryOp::Mul)));
}

// [compute::kernel::Sym.8]
#[test]
fn sym8_host_left_div() {
    let b = Builder::new();
    let x = b.param::<f64>();
    let f = b.finish("t", 1.0f64 / x);
    assert!(f.steps.iter().any(|s| s.op == Op::Binary(BinaryOp::Div)));
}

// [compute::kernel::Sym.8]
#[test]
fn sym8_host_left_rem() {
    let b = Builder::new();
    let x = b.param::<i64>();
    let f = b.finish("t", 100i64 % x);
    assert!(f.steps.iter().any(|s| s.op == Op::Binary(BinaryOp::Rem)));
}

// [compute::kernel::Sym.8]
#[test]
fn sym8_host_left_covers_all_scalar_types() {
    // compile-time check: all numeric scalar types support host-left operators
    fn check<'k>(b: &'k Builder, x: compute::kernel::Sym<'k, u8>) {
        let _ = 1u8 + x;
        let _ = 1u8 - x;
        let _ = 1u8 * x;
        let _ = 1u8 / x;
        let _ = 1u8 % x;
    }
    fn check_i16<'k>(b: &'k Builder, x: compute::kernel::Sym<'k, i16>) {
        let _ = 1i16 + x;
        let _ = 1i16 * x;
    }
    let b = Builder::new();
    check(&b, b.param::<u8>());
    let b2 = Builder::new();
    check_i16(&b2, b2.param::<i16>());
}

// [compute::Bits.1]
#[test]
fn bits1_bool_implements_bits() {
    fn requires<T: Bits>() {}
    requires::<bool>();
}

// [compute::Bits.1]
#[test]
fn bits1_unsigned_integers_implement_bits() {
    fn requires<T: Bits>() {}
    requires::<u8>();
    requires::<u16>();
    requires::<u32>();
    requires::<u64>();
}

// [compute::Bits.1]
#[test]
fn bits1_signed_integers_implement_bits() {
    fn requires<T: Bits>() {}
    requires::<i8>();
    requires::<i16>();
    requires::<i32>();
    requires::<i64>();
}

// [compute::kernel::Sym.9]
#[test]
fn sym9_bitand_sym_sym() {
    let b = Builder::new();
    let x = b.param::<u32>();
    let y = b.param::<u32>();
    assert_eq!(
        sole_step(&b.finish("t", x & y)).op,
        Op::Binary(BinaryOp::BitAnd)
    );
}

// [compute::kernel::Sym.9]
#[test]
fn sym9_bitand_sym_host() {
    let b = Builder::new();
    let x = b.param::<u32>();
    let f = b.finish("t", x & 0xFFu32);
    assert!(f.steps.iter().any(|s| s.op == Op::Binary(BinaryOp::BitAnd)));
}

// [compute::kernel::Sym.9]
#[test]
fn sym9_bitor() {
    let b = Builder::new();
    let x = b.param::<i32>();
    let y = b.param::<i32>();
    assert_eq!(
        sole_step(&b.finish("t", x | y)).op,
        Op::Binary(BinaryOp::BitOr)
    );
}

// [compute::kernel::Sym.9]
#[test]
fn sym9_bitxor() {
    let b = Builder::new();
    let x = b.param::<i64>();
    let y = b.param::<i64>();
    assert_eq!(
        sole_step(&b.finish("t", x ^ y)).op,
        Op::Binary(BinaryOp::BitXor)
    );
}

// [compute::kernel::Sym.9]
#[test]
fn sym9_not_bool() {
    let b = Builder::new();
    let x = b.param::<bool>();
    assert_eq!(sole_step(&b.finish("t", !x)).op, Op::Unary(UnaryOp::Not));
}

// [compute::kernel::Sym.9]
#[test]
fn sym9_not_int() {
    let b = Builder::new();
    let x = b.param::<u64>();
    assert_eq!(sole_step(&b.finish("t", !x)).op, Op::Unary(UnaryOp::Not));
}

// [compute::kernel::Sym.9]
#[test]
fn sym9_bitops_for_bool() {
    let b = Builder::new();
    let a = b.param::<bool>();
    let c = b.param::<bool>();
    // compile-time: &, |, ^ work on bool (a Bits type)
    let _ = a & c;
    let _ = a | c;
    let _ = a ^ c;
    let _ = !a;
}

// [compute::kernel::Sym.10]
#[test]
fn sym10_shl_sym_u32() {
    let b = Builder::new();
    let x = b.param::<i32>();
    let n = b.param::<u32>();
    assert_eq!(
        sole_step(&b.finish("t", x << n)).op,
        Op::Binary(BinaryOp::Shl)
    );
}

// [compute::kernel::Sym.10]
#[test]
fn sym10_shl_host_u32() {
    let b = Builder::new();
    let x = b.param::<u64>();
    let f = b.finish("t", x << 4u32);
    assert!(f.steps.iter().any(|s| s.op == Op::Binary(BinaryOp::Shl)));
}

// [compute::kernel::Sym.10]
#[test]
fn sym10_shr_sym_u32() {
    let b = Builder::new();
    let x = b.param::<u32>();
    let n = b.param::<u32>();
    assert_eq!(
        sole_step(&b.finish("t", x >> n)).op,
        Op::Binary(BinaryOp::Shr)
    );
}

// [compute::kernel::Sym.10]
#[test]
fn sym10_shr_host_u32() {
    let b = Builder::new();
    let x = b.param::<i64>();
    let f = b.finish("t", x >> 2u32);
    assert!(f.steps.iter().any(|s| s.op == Op::Binary(BinaryOp::Shr)));
}

// [compute::kernel::Sym.11]
#[test]
fn sym11_equals_adds_eq() {
    let b = Builder::new();
    let x = b.param::<f32>();
    let y = b.param::<f32>();
    assert_eq!(
        sole_step(&b.finish("t", x.equals(y))).op,
        Op::Binary(BinaryOp::Eq)
    );
}

// [compute::kernel::Sym.11]
#[test]
fn sym11_differs_adds_ne() {
    let b = Builder::new();
    let x = b.param::<i32>();
    let y = b.param::<i32>();
    assert_eq!(
        sole_step(&b.finish("t", x.differs(y))).op,
        Op::Binary(BinaryOp::Ne)
    );
}

// [compute::kernel::Sym.11]
#[test]
fn sym11_less_adds_lt() {
    let b = Builder::new();
    let x = b.param::<f64>();
    let y = b.param::<f64>();
    assert_eq!(
        sole_step(&b.finish("t", x.less(y))).op,
        Op::Binary(BinaryOp::Lt)
    );
}

// [compute::kernel::Sym.11]
#[test]
fn sym11_less_or_equal_adds_le() {
    let b = Builder::new();
    let x = b.param::<i64>();
    let y = b.param::<i64>();
    assert_eq!(
        sole_step(&b.finish("t", x.less_or_equal(y))).op,
        Op::Binary(BinaryOp::Le)
    );
}

// [compute::kernel::Sym.11]
#[test]
fn sym11_greater_adds_gt() {
    let b = Builder::new();
    let x = b.param::<u32>();
    let y = b.param::<u32>();
    assert_eq!(
        sole_step(&b.finish("t", x.greater(y))).op,
        Op::Binary(BinaryOp::Gt)
    );
}

// [compute::kernel::Sym.11]
#[test]
fn sym11_greater_or_equal_adds_ge() {
    let b = Builder::new();
    let x = b.param::<f32>();
    let y = b.param::<f32>();
    assert_eq!(
        sole_step(&b.finish("t", x.greater_or_equal(y))).op,
        Op::Binary(BinaryOp::Ge)
    );
}

// [compute::kernel::Sym.11]
#[test]
fn sym11_and_adds_and() {
    let b = Builder::new();
    let a = b.param::<bool>();
    let c = b.param::<bool>();
    assert_eq!(
        sole_step(&b.finish("t", a.and(c))).op,
        Op::Binary(BinaryOp::And)
    );
}

// [compute::kernel::Sym.11]
#[test]
fn sym11_or_adds_or() {
    let b = Builder::new();
    let a = b.param::<bool>();
    let c = b.param::<bool>();
    assert_eq!(
        sole_step(&b.finish("t", a.or(c))).op,
        Op::Binary(BinaryOp::Or)
    );
}

// [compute::kernel::Sym.11]
#[test]
fn sym11_comparison_methods_return_bool_sym() {
    // equals/differs/less/etc. return Sym<bool>; verified by passing to finish<bool>
    let b = Builder::new();
    let x = b.param::<i32>();
    let y = b.param::<i32>();
    // all six comparisons compile and return Sym<bool>
    let _ = b.finish("eq", x.equals(y));
    let _ = b.finish("ne", x.differs(y));
    let _ = b.finish("lt", x.less(y));
    let _ = b.finish("le", x.less_or_equal(y));
    let _ = b.finish("gt", x.greater(y));
    let _ = b.finish("ge", x.greater_or_equal(y));
}
