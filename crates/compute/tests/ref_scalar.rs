use compute::{
    Graph, Shape,
    cpu::Reference,
    kernel::{Builder, Kernel, Sym},
};

/// Build a 1-D graph with `inputs.len()` elements, map `kernel` over it, and
/// return the output elements read by the reference executor.
fn run<In, Out, K>(inputs: &[In], kernel: &K) -> Vec<Out>
where
    In: compute::Element,
    Out: compute::Element,
    K: Kernel<In = In, Out = Out>,
{
    let g = Graph::new();
    let buf = g.input::<In>(Shape::fixed(&[inputs.len()]));
    let out = buf.map(kernel);
    let mut exec = Reference::new(&g);
    exec.feed(&buf, inputs).unwrap();
    exec.read(&out).unwrap()
}

// ─── Op::Literal.1 ───────────────────────────────────────────────────────────

// [compute::ir::Op::Literal.1]
#[test]
fn literal_float_evaluated_as_f32() {
    struct K;
    impl Kernel for K {
        type In = u32;
        type Out = f32;
        const NAME: &'static str = "lit_f32";
        fn call(&self, _: u32) -> f32 {
            2.5
        }
        fn build<'k>(&self, b: &'k Builder, _: Sym<'k, u32>) -> Sym<'k, f32> {
            b.literal(2.5f32)
        }
    }
    assert_eq!(run(&[0u32], &K), vec![2.5f32]);
}

// [compute::ir::Op::Literal.1]
#[test]
fn literal_float_evaluated_as_f64() {
    struct K;
    impl Kernel for K {
        type In = u32;
        type Out = f64;
        const NAME: &'static str = "lit_f64";
        fn call(&self, _: u32) -> f64 {
            3.0
        }
        fn build<'k>(&self, b: &'k Builder, _: Sym<'k, u32>) -> Sym<'k, f64> {
            b.literal(3.0f64)
        }
    }
    assert_eq!(run(&[0u32], &K), vec![3.0f64]);
}

// [compute::ir::Op::Literal.1]
#[test]
fn literal_int_evaluated_as_i32() {
    struct K;
    impl Kernel for K {
        type In = u32;
        type Out = i32;
        const NAME: &'static str = "lit_i32";
        fn call(&self, _: u32) -> i32 {
            -42
        }
        fn build<'k>(&self, b: &'k Builder, _: Sym<'k, u32>) -> Sym<'k, i32> {
            b.literal(-42i32)
        }
    }
    assert_eq!(run(&[0u32], &K), vec![-42i32]);
}

// [compute::ir::Op::Literal.1]
#[test]
fn literal_uint_evaluated_as_u32() {
    struct K;
    impl Kernel for K {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "lit_u32";
        fn call(&self, _: u32) -> u32 {
            100
        }
        fn build<'k>(&self, b: &'k Builder, _: Sym<'k, u32>) -> Sym<'k, u32> {
            b.literal(100u32)
        }
    }
    assert_eq!(run(&[0u32], &K), vec![100u32]);
}

// [compute::ir::Op::Literal.1]
#[test]
fn literal_bool_true_evaluated() {
    struct K;
    impl Kernel for K {
        type In = u32;
        type Out = bool;
        const NAME: &'static str = "lit_bool_t";
        fn call(&self, _: u32) -> bool {
            true
        }
        fn build<'k>(&self, b: &'k Builder, _: Sym<'k, u32>) -> Sym<'k, bool> {
            b.literal(true)
        }
    }
    assert_eq!(run(&[0u32], &K), vec![true]);
}

// [compute::ir::Op::Literal.1]
#[test]
fn literal_bool_false_evaluated() {
    struct K;
    impl Kernel for K {
        type In = u32;
        type Out = bool;
        const NAME: &'static str = "lit_bool_f";
        fn call(&self, _: u32) -> bool {
            false
        }
        fn build<'k>(&self, b: &'k Builder, _: Sym<'k, u32>) -> Sym<'k, bool> {
            b.literal(false)
        }
    }
    assert_eq!(run(&[0u32], &K), vec![false]);
}

// ─── Op::Unary.1 ─────────────────────────────────────────────────────────────

// [compute::ir::Op::Unary.1]
#[test]
fn unary_one_input_one_output() {
    // UnaryOp::Neg: one element in, one element out
    struct K;
    impl Kernel for K {
        type In = i32;
        type Out = i32;
        const NAME: &'static str = "unary_neg";
        fn call(&self, input: i32) -> i32 {
            -input
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, i32> {
            -input
        }
    }
    assert_eq!(run(&[1i32, -2, 3, 0], &K), vec![-1i32, 2, -3, 0]);
}

// ─── Op::Binary.1 ────────────────────────────────────────────────────────────

// [compute::ir::Op::Binary.1]
#[test]
fn binary_two_inputs_one_output_add() {
    // BinaryOp::Add on two scalars of the same type
    struct K(i32);
    impl Kernel for K {
        type In = i32;
        type Out = i32;
        const NAME: &'static str = "binary_add";
        fn call(&self, input: i32) -> i32 {
            input + self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, i32> {
            input + self.0
        }
    }
    assert_eq!(run(&[1i32, 2, 10], &K(5)), vec![6i32, 7, 15]);
}

// [compute::ir::Op::Binary.1]
#[test]
fn binary_two_inputs_one_output_mul_f32() {
    // BinaryOp::Mul on two floats of the same type
    struct K(f32);
    impl Kernel for K {
        type In = f32;
        type Out = f32;
        const NAME: &'static str = "binary_mul";
        fn call(&self, input: f32) -> f32 {
            input * self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, f32>) -> Sym<'k, f32> {
            input * self.0
        }
    }
    assert_eq!(run(&[2.0f32, 3.0, -1.0], &K(4.0)), vec![8.0f32, 12.0, -4.0]);
}

// ─── BinaryOp.1 ──────────────────────────────────────────────────────────────

// [compute::ir::BinaryOp.1]
#[test]
fn binary_eq_returns_bool() {
    struct K(i32);
    impl Kernel for K {
        type In = i32;
        type Out = bool;
        const NAME: &'static str = "eq";
        fn call(&self, input: i32) -> bool {
            input == self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, bool> {
            input.equals(self.0)
        }
    }
    assert_eq!(run(&[0i32, 5, -1], &K(0)), vec![true, false, false]);
}

// [compute::ir::BinaryOp.1]
#[test]
fn binary_ne_returns_bool() {
    struct K(i32);
    impl Kernel for K {
        type In = i32;
        type Out = bool;
        const NAME: &'static str = "ne";
        fn call(&self, input: i32) -> bool {
            input != self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, bool> {
            input.differs(self.0)
        }
    }
    assert_eq!(run(&[0i32, 5, -1], &K(0)), vec![false, true, true]);
}

// [compute::ir::BinaryOp.1]
#[test]
fn binary_lt_returns_bool() {
    struct K(i32);
    impl Kernel for K {
        type In = i32;
        type Out = bool;
        const NAME: &'static str = "lt";
        fn call(&self, input: i32) -> bool {
            input < self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, bool> {
            input.less(self.0)
        }
    }
    assert_eq!(run(&[-1i32, 0, 1], &K(0)), vec![true, false, false]);
}

// [compute::ir::BinaryOp.1]
#[test]
fn binary_le_returns_bool() {
    struct K(i32);
    impl Kernel for K {
        type In = i32;
        type Out = bool;
        const NAME: &'static str = "le";
        fn call(&self, input: i32) -> bool {
            input <= self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, bool> {
            input.less_or_equal(self.0)
        }
    }
    assert_eq!(run(&[-1i32, 0, 1], &K(0)), vec![true, true, false]);
}

// [compute::ir::BinaryOp.1]
#[test]
fn binary_gt_returns_bool() {
    struct K(i32);
    impl Kernel for K {
        type In = i32;
        type Out = bool;
        const NAME: &'static str = "gt";
        fn call(&self, input: i32) -> bool {
            input > self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, bool> {
            input.greater(self.0)
        }
    }
    assert_eq!(run(&[-1i32, 0, 1], &K(0)), vec![false, false, true]);
}

// [compute::ir::BinaryOp.1]
#[test]
fn binary_ge_returns_bool() {
    struct K(i32);
    impl Kernel for K {
        type In = i32;
        type Out = bool;
        const NAME: &'static str = "ge";
        fn call(&self, input: i32) -> bool {
            input >= self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, bool> {
            input.greater_or_equal(self.0)
        }
    }
    assert_eq!(run(&[-1i32, 0, 1], &K(0)), vec![false, true, true]);
}

// [compute::ir::BinaryOp.1]
#[test]
fn binary_and_takes_bools() {
    struct K(bool);
    impl Kernel for K {
        type In = bool;
        type Out = bool;
        const NAME: &'static str = "and";
        fn call(&self, input: bool) -> bool {
            input && self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, bool>) -> Sym<'k, bool> {
            input.and(self.0)
        }
    }
    // K(true): input AND true = input
    assert_eq!(run(&[true, false], &K(true)), vec![true, false]);
    // K(false): input AND false = false
    assert_eq!(run(&[true, false], &K(false)), vec![false, false]);
}

// [compute::ir::BinaryOp.1]
#[test]
fn binary_or_takes_bools() {
    struct K(bool);
    impl Kernel for K {
        type In = bool;
        type Out = bool;
        const NAME: &'static str = "or";
        fn call(&self, input: bool) -> bool {
            input || self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, bool>) -> Sym<'k, bool> {
            input.or(self.0)
        }
    }
    // K(false): input OR false = input
    assert_eq!(run(&[true, false], &K(false)), vec![true, false]);
    // K(true): input OR true = true
    assert_eq!(run(&[true, false], &K(true)), vec![true, true]);
}

// ─── BinaryOp.2 ──────────────────────────────────────────────────────────────

// [compute::ir::BinaryOp.2]
#[test]
fn binary_bitand_integers() {
    struct K(u32);
    impl Kernel for K {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "bitand";
        fn call(&self, input: u32) -> u32 {
            input & self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, u32>) -> Sym<'k, u32> {
            input & self.0
        }
    }
    assert_eq!(
        run(&[0xFF_FFu32, 0xAB_CD], &K(0x00_FF)),
        vec![0x00_FFu32, 0x00_CD]
    );
}

// [compute::ir::BinaryOp.2]
#[test]
fn binary_bitor_integers() {
    struct K(u32);
    impl Kernel for K {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "bitor";
        fn call(&self, input: u32) -> u32 {
            input | self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, u32>) -> Sym<'k, u32> {
            input | self.0
        }
    }
    assert_eq!(run(&[0xF0u32, 0x0F], &K(0x0F)), vec![0xFFu32, 0x0F]);
}

// [compute::ir::BinaryOp.2]
#[test]
fn binary_bitxor_integers() {
    struct K(u32);
    impl Kernel for K {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "bitxor";
        fn call(&self, input: u32) -> u32 {
            input ^ self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, u32>) -> Sym<'k, u32> {
            input ^ self.0
        }
    }
    assert_eq!(
        run(&[0xFFu32, 0x00, 0xAA], &K(0xFF)),
        vec![0x00u32, 0xFF, 0x55]
    );
}

// [compute::ir::BinaryOp.2]
#[test]
fn binary_shl_integer_by_u32() {
    struct K(u32);
    impl Kernel for K {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "shl";
        fn call(&self, input: u32) -> u32 {
            input << self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, u32>) -> Sym<'k, u32> {
            input << self.0
        }
    }
    assert_eq!(run(&[1u32, 2, 3], &K(3)), vec![8u32, 16, 24]);
}

// [compute::ir::BinaryOp.2]
#[test]
fn binary_shr_integer_by_u32() {
    struct K(u32);
    impl Kernel for K {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "shr";
        fn call(&self, input: u32) -> u32 {
            input >> self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, u32>) -> Sym<'k, u32> {
            input >> self.0
        }
    }
    assert_eq!(run(&[8u32, 16, 32], &K(2)), vec![2u32, 4, 8]);
}

// [compute::ir::BinaryOp.2]
#[test]
fn unary_not_integer() {
    struct K;
    impl Kernel for K {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "not_u32";
        fn call(&self, input: u32) -> u32 {
            !input
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, u32>) -> Sym<'k, u32> {
            !input
        }
    }
    assert_eq!(run(&[0u32, 0xFFFF_FFFF], &K), vec![0xFFFF_FFFFu32, 0u32]);
}

// [compute::ir::BinaryOp.2]
#[test]
fn unary_not_bool() {
    struct K;
    impl Kernel for K {
        type In = bool;
        type Out = bool;
        const NAME: &'static str = "not_bool";
        fn call(&self, input: bool) -> bool {
            !input
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, bool>) -> Sym<'k, bool> {
            !input
        }
    }
    assert_eq!(run(&[true, false], &K), vec![false, true]);
}

// [compute::ir::BinaryOp.2]
#[test]
fn binary_bitand_bool() {
    struct K(bool);
    impl Kernel for K {
        type In = bool;
        type Out = bool;
        const NAME: &'static str = "bitand_bool";
        fn call(&self, input: bool) -> bool {
            input & self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, bool>) -> Sym<'k, bool> {
            input & self.0
        }
    }
    assert_eq!(
        run(&[true, false, true, false], &K(true)),
        vec![true, false, true, false]
    );
    assert_eq!(
        run(&[true, false, true, false], &K(false)),
        vec![false, false, false, false]
    );
}

// ─── Op::Select.1 ────────────────────────────────────────────────────────────

// [compute::ir::Op::Select.1]
#[test]
fn select_true_gives_second_input() {
    struct K;
    impl Kernel for K {
        type In = bool;
        type Out = i32;
        const NAME: &'static str = "sel_t";
        fn call(&self, input: bool) -> i32 {
            if input { 10 } else { 20 }
        }
        fn build<'k>(&self, b: &'k Builder, input: Sym<'k, bool>) -> Sym<'k, i32> {
            let a = b.literal(10i32);
            let c = b.literal(20i32);
            b.select(input, a, c)
        }
    }
    assert_eq!(run(&[true], &K), vec![10i32]);
}

// [compute::ir::Op::Select.1]
#[test]
fn select_false_gives_third_input() {
    struct K;
    impl Kernel for K {
        type In = bool;
        type Out = i32;
        const NAME: &'static str = "sel_f";
        fn call(&self, input: bool) -> i32 {
            if input { 10 } else { 20 }
        }
        fn build<'k>(&self, b: &'k Builder, input: Sym<'k, bool>) -> Sym<'k, i32> {
            let a = b.literal(10i32);
            let c = b.literal(20i32);
            b.select(input, a, c)
        }
    }
    assert_eq!(run(&[false], &K), vec![20i32]);
}

// [compute::ir::Op::Select.1]
#[test]
fn select_mixed_inputs() {
    struct K;
    impl Kernel for K {
        type In = bool;
        type Out = i32;
        const NAME: &'static str = "sel_m";
        fn call(&self, input: bool) -> i32 {
            if input { 1 } else { 0 }
        }
        fn build<'k>(&self, b: &'k Builder, input: Sym<'k, bool>) -> Sym<'k, i32> {
            let a = b.literal(1i32);
            let c = b.literal(0i32);
            b.select(input, a, c)
        }
    }
    assert_eq!(
        run(&[true, false, true, false, true], &K),
        vec![1, 0, 1, 0, 1]
    );
}

// ─── Op::Intrinsic.1 ─────────────────────────────────────────────────────────

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_abs_computes_signed_method() {
    struct K;
    impl Kernel for K {
        type In = i32;
        type Out = i32;
        const NAME: &'static str = "abs";
        fn call(&self, input: i32) -> i32 {
            input.abs()
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, i32> {
            input.abs()
        }
    }
    assert_eq!(run(&[-3i32, 0, 5, -100], &K), vec![3i32, 0, 5, 100]);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_floor_computes_float_method() {
    struct K;
    impl Kernel for K {
        type In = f32;
        type Out = f32;
        const NAME: &'static str = "floor";
        fn call(&self, input: f32) -> f32 {
            input.floor()
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, f32>) -> Sym<'k, f32> {
            input.floor()
        }
    }
    assert_eq!(run(&[3.7f32, -1.2, 2.0], &K), vec![3.0f32, -2.0, 2.0]);
}

// [compute::ir::Op::Intrinsic.1]
#[test]
fn intrinsic_wrapping_add_computes_integer_method() {
    struct K(u32);
    impl Kernel for K {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "wrapping_add";
        fn call(&self, input: u32) -> u32 {
            input.wrapping_add(self.0)
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, u32>) -> Sym<'k, u32> {
            input.wrapping_add(self.0)
        }
    }
    assert_eq!(run(&[u32::MAX, 0u32, 5], &K(1)), vec![0u32, 1, 6]);
}

// ─── Op::Intrinsic.2 ─────────────────────────────────────────────────────────

// [compute::ir::Op::Intrinsic.2]
#[test]
fn intrinsic_sin_cos_first_output_is_sin() {
    // sin_cos returns a pair; the first output is sin.
    struct K;
    impl Kernel for K {
        type In = f32;
        type Out = f32;
        const NAME: &'static str = "sin_from_sincos";
        fn call(&self, input: f32) -> f32 {
            input.sin_cos().0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, f32>) -> Sym<'k, f32> {
            let (sin, _cos) = input.sin_cos();
            sin
        }
    }
    // sin(0) = 0 exactly in IEEE 754
    let result = run(&[0.0f32], &K);
    assert_eq!(result, vec![0.0f32]);
}

// [compute::ir::Op::Intrinsic.2]
#[test]
fn intrinsic_sin_cos_second_output_is_cos() {
    // sin_cos returns a pair; the second output is cos.
    struct K;
    impl Kernel for K {
        type In = f32;
        type Out = f32;
        const NAME: &'static str = "cos_from_sincos";
        fn call(&self, input: f32) -> f32 {
            input.sin_cos().1
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, f32>) -> Sym<'k, f32> {
            let (_sin, cos) = input.sin_cos();
            cos
        }
    }
    // cos(0) = 1 exactly in IEEE 754
    let result = run(&[0.0f32], &K);
    assert_eq!(result, vec![1.0f32]);
}

// ─── Op::Intrinsic.3 ─────────────────────────────────────────────────────────

// [compute::ir::Op::Intrinsic.3]
#[test]
fn intrinsic_checked_add_some_gives_true_bool() {
    // When checked_add returns Some, the first (bool) output is true.
    struct K(u32);
    impl Kernel for K {
        type In = u32;
        type Out = bool;
        const NAME: &'static str = "chk_add_bool";
        fn call(&self, input: u32) -> bool {
            input.checked_add(self.0).is_some()
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, u32>) -> Sym<'k, bool> {
            input.checked_add(self.0).is_some()
        }
    }
    // 0 + 1 = Some(1) → true; u32::MAX + 1 overflows → false
    assert_eq!(run(&[0u32, 1, u32::MAX], &K(1)), vec![true, true, false]);
}

// [compute::ir::Op::Intrinsic.3]
#[test]
fn intrinsic_checked_add_second_output_is_value() {
    // When checked_add returns Some, the second output is the actual sum.
    struct K(u32);
    impl Kernel for K {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "chk_add_val";
        fn call(&self, input: u32) -> u32 {
            input.checked_add(self.0).unwrap_or(999)
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, u32>) -> Sym<'k, u32> {
            input.checked_add(self.0).unwrap_or(999u32)
        }
    }
    // 5 + 3 = Some(8); use unwrap_or to retrieve the value output
    assert_eq!(run(&[5u32, 10, 0], &K(3)), vec![8u32, 13, 3]);
}

// ─── Op::Map.1 ───────────────────────────────────────────────────────────────

// [compute::ir::Op::Map.1]
#[test]
fn map_output_shape_matches_input_shape() {
    struct K;
    impl Kernel for K {
        type In = i32;
        type Out = i32;
        const NAME: &'static str = "identity";
        fn call(&self, input: i32) -> i32 {
            input
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, i32> {
            input
        }
    }
    let g = Graph::new();
    let shape = Shape::fixed(&[3, 4]);
    let buf = g.input::<i32>(shape.clone());
    let out = buf.map(&K);
    assert_eq!(out.shape(), shape);
}

// ─── Op::Map.2 ───────────────────────────────────────────────────────────────

// [compute::ir::Op::Map.2]
#[test]
fn map_applies_kernel_element_at_each_position() {
    // The element at position i of the output is the kernel result for input[i].
    struct K(i32);
    impl Kernel for K {
        type In = i32;
        type Out = i32;
        const NAME: &'static str = "pos_add";
        fn call(&self, input: i32) -> i32 {
            input + self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, i32> {
            input + self.0
        }
    }
    // Each output[i] = input[i] + 10
    assert_eq!(
        run(&[1i32, 2, 3, 4, 5], &K(10)),
        vec![11i32, 12, 13, 14, 15]
    );
}

// [compute::ir::Op::Map.2]
#[test]
fn map_output_position_corresponds_to_input_position() {
    // Verify that the shape/position mapping is correct for a 2D buffer.
    // Each element at row-major position i of the output is the kernel applied
    // to the element at the same position in the input.
    struct K;
    impl Kernel for K {
        type In = i32;
        type Out = i32;
        const NAME: &'static str = "double";
        fn call(&self, input: i32) -> i32 {
            input * 2
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, i32> {
            input * 2
        }
    }
    let g = Graph::new();
    let buf = g.input::<i32>(Shape::fixed(&[2, 3]));
    let out = buf.map(&K);
    let mut exec = Reference::new(&g);
    let data = [1i32, 2, 3, 4, 5, 6];
    exec.feed(&buf, &data).unwrap();
    let result = exec.read(&out).unwrap();
    // Each element doubled; row-major order preserved
    assert_eq!(result, vec![2i32, 4, 6, 8, 10, 12]);
}

// ─── Reference.2 ─────────────────────────────────────────────────────────────

// [compute::cpu::Reference.2]
#[test]
fn reference_evaluates_kernel_function_not_call() {
    // call() and build() compute different values; Reference must use build().
    struct K;
    impl Kernel for K {
        type In = i32;
        type Out = i32;
        const NAME: &'static str = "divergent";
        fn call(&self, input: i32) -> i32 {
            // Wrong: multiply by 999. If Reference calls this, the test fails.
            input.wrapping_mul(999)
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, i32> {
            // Correct: identity.
            input
        }
    }
    // If Reference calls call(), result would be [999, 1998, 2997].
    // If Reference evaluates the kernel function, result is [1, 2, 3].
    assert_eq!(run(&[1i32, 2, 3], &K), vec![1i32, 2, 3]);
}

// ─── Reference.3 ─────────────────────────────────────────────────────────────

// [compute::cpu::Reference.3]
#[test]
fn reference_unary_neg_uses_rust_op() {
    struct K;
    impl Kernel for K {
        type In = i32;
        type Out = i32;
        const NAME: &'static str = "ref_neg";
        fn call(&self, input: i32) -> i32 {
            -input
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, i32> {
            -input
        }
    }
    assert_eq!(run(&[5i32, -3, 0], &K), vec![-5i32, 3, 0]);
}

// [compute::cpu::Reference.3]
#[test]
fn reference_unary_not_is_bitwise_complement_on_integer() {
    // The Rust `!` on integers is bitwise complement, not logical NOT.
    struct K;
    impl Kernel for K {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "ref_not_u32";
        fn call(&self, input: u32) -> u32 {
            !input
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, u32>) -> Sym<'k, u32> {
            !input
        }
    }
    // !0 = all-ones; !all-ones = 0
    assert_eq!(run(&[0u32, 0xFFFF_FFFF], &K), vec![0xFFFF_FFFFu32, 0]);
}

// [compute::cpu::Reference.3]
#[test]
fn reference_binary_shr_signed_is_arithmetic() {
    // In Rust, `>>` on signed integers is arithmetic (sign-extending), not logical.
    struct K(u32);
    impl Kernel for K {
        type In = i32;
        type Out = i32;
        const NAME: &'static str = "ref_shr_i32";
        fn call(&self, input: i32) -> i32 {
            input >> self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, i32> {
            input >> self.0
        }
    }
    // -8 >> 1 = -4 (arithmetic), not 2^31 - 4 (logical)
    assert_eq!(run(&[-8i32, -4, 8], &K(1)), vec![-4i32, -2, 4]);
}

// [compute::cpu::Reference.3]
#[test]
fn reference_binary_div_truncates_toward_zero() {
    // Rust integer `/` truncates toward zero, not toward negative infinity.
    struct K(i32);
    impl Kernel for K {
        type In = i32;
        type Out = i32;
        const NAME: &'static str = "ref_div_i32";
        fn call(&self, input: i32) -> i32 {
            input / self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, i32>) -> Sym<'k, i32> {
            input / self.0
        }
    }
    // 7 / -2 = -3 (truncation toward zero), NOT -4 (floor division)
    assert_eq!(run(&[7i32, -7, 6, -6], &K(-2)), vec![-3i32, 3, -3, 3]);
}

// [compute::cpu::Reference.3]
#[test]
fn reference_binary_shr_unsigned_is_logical() {
    // In Rust, `>>` on unsigned integers is logical (zero-extending).
    struct K(u32);
    impl Kernel for K {
        type In = u32;
        type Out = u32;
        const NAME: &'static str = "ref_shr_u32";
        fn call(&self, input: u32) -> u32 {
            input >> self.0
        }
        fn build<'k>(&self, _: &'k Builder, input: Sym<'k, u32>) -> Sym<'k, u32> {
            input >> self.0
        }
    }
    // 0x8000_0000 >> 1 = 0x4000_0000 (logical), not 0xC000_0000 (arithmetic)
    assert_eq!(
        run(&[0x8000_0000u32, 0xFF_FF_FF_FF], &K(1)),
        vec![0x4000_0000u32, 0x7FFF_FFFF]
    );
}
