use compute::{
    Error, Layout, ScalarKind, Size,
    ir::{
        Function, Intrinsic, Licence, Literal, Op, Region, RegionId, Step, Type, UnaryOp, ValueId,
    },
};

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn root_region() -> Region {
    Region {
        name: "root".to_string(),
        licence: Licence::Exact,
        parent: None,
    }
}

fn scalar(kind: ScalarKind) -> Type {
    Type::Element(Layout::Scalar(kind))
}

fn lit_f32() -> Step {
    Step {
        op: Op::Literal(Literal::Float(1.0)),
        inputs: vec![],
        outputs: vec![scalar(ScalarKind::F32)],
        functions: vec![],
        region: Function::ROOT,
    }
}

fn empty_fn() -> Function {
    Function {
        name: "empty".to_string(),
        params: vec![],
        steps: vec![],
        results: vec![],
        regions: vec![root_region()],
        sizes: vec![],
    }
}

fn empty_inner() -> Function {
    Function {
        name: "inner".to_string(),
        params: vec![],
        steps: vec![],
        results: vec![],
        regions: vec![],
        sizes: vec![],
    }
}

// ─── value_count ─────────────────────────────────────────────────────────────

// [compute::ir::Function::value_count.1]
#[test]
fn value_count_no_params_no_steps() {
    assert_eq!(empty_fn().value_count(), 0);
}

// [compute::ir::Function::value_count.1]
#[test]
fn value_count_params_only() {
    let f = Function {
        params: vec![scalar(ScalarKind::F32), scalar(ScalarKind::I32)],
        ..empty_fn()
    };
    assert_eq!(f.value_count(), 2);
}

// [compute::ir::Function::value_count.1]
#[test]
fn value_count_params_plus_step_outputs() {
    // 1 param + step_0(1 out) + step_1(1 out) = 3
    let f = Function {
        params: vec![scalar(ScalarKind::F32)],
        steps: vec![lit_f32(), lit_f32()],
        ..empty_fn()
    };
    assert_eq!(f.value_count(), 3);
}

// ─── value_type ──────────────────────────────────────────────────────────────

// [compute::ir::Function::value_type.1]
#[test]
fn value_type_of_each_param() {
    let f = Function {
        params: vec![scalar(ScalarKind::F32), scalar(ScalarKind::I64)],
        ..empty_fn()
    };
    assert_eq!(f.value_type(ValueId(0)), Some(scalar(ScalarKind::F32)));
    assert_eq!(f.value_type(ValueId(1)), Some(scalar(ScalarKind::I64)));
}

// [compute::ir::Function::value_type.1]
#[test]
fn value_type_of_step_output() {
    // param (ValueId(0): F32), step output (ValueId(1): I32)
    let f = Function {
        params: vec![scalar(ScalarKind::F32)],
        steps: vec![Step {
            op: Op::Literal(Literal::Int(0)),
            inputs: vec![],
            outputs: vec![scalar(ScalarKind::I32)],
            functions: vec![],
            region: Function::ROOT,
        }],
        ..empty_fn()
    };
    assert_eq!(f.value_type(ValueId(0)), Some(scalar(ScalarKind::F32)));
    assert_eq!(f.value_type(ValueId(1)), Some(scalar(ScalarKind::I32)));
}

// [compute::ir::Function::value_type.1]
#[test]
fn value_type_of_second_output_in_step() {
    // param(0), step_out0(1: F32), step_out1(2: F64)
    let f = Function {
        params: vec![scalar(ScalarKind::Bool)],
        steps: vec![Step {
            op: Op::Intrinsic(Intrinsic::SinCos),
            inputs: vec![ValueId(0)],
            outputs: vec![scalar(ScalarKind::F32), scalar(ScalarKind::F64)],
            functions: vec![],
            region: Function::ROOT,
        }],
        ..empty_fn()
    };
    assert_eq!(f.value_type(ValueId(1)), Some(scalar(ScalarKind::F32)));
    assert_eq!(f.value_type(ValueId(2)), Some(scalar(ScalarKind::F64)));
}

// [compute::ir::Function::value_type.1]
#[test]
fn value_type_none_for_out_of_range() {
    assert_eq!(empty_fn().value_type(ValueId(0)), None);
    let f = Function {
        params: vec![scalar(ScalarKind::F32)],
        ..empty_fn()
    };
    assert_eq!(f.value_type(ValueId(1)), None);
}

// ─── check — valid paths ──────────────────────────────────────────────────────

// [compute::ir::Function::check.1]
// [compute::ir::Function::check.2]
#[test]
fn check_ok_empty_function() {
    assert_eq!(empty_fn().check(), Ok(()));
}

// [compute::ir::Function::check.1]
// [compute::ir::Function::check.2]
#[test]
fn check_ok_with_step_and_result() {
    // param (ValueId(0)), Neg step output (ValueId(1)), result ValueId(1)
    let f = Function {
        name: "f".to_string(),
        params: vec![scalar(ScalarKind::F32)],
        steps: vec![Step {
            op: Op::Unary(UnaryOp::Neg),
            inputs: vec![ValueId(0)],
            outputs: vec![scalar(ScalarKind::F32)],
            functions: vec![],
            region: Function::ROOT,
        }],
        results: vec![ValueId(1)],
        regions: vec![root_region()],
        sizes: vec![],
    };
    assert_eq!(f.check(), Ok(()));
}

// [compute::ir::Function::check.3]
#[test]
fn check_ok_with_valid_if_step() {
    // Op::If with 2 empty inner functions and 0 carried values
    let f = Function {
        params: vec![scalar(ScalarKind::Bool)],
        steps: vec![Step {
            op: Op::If,
            inputs: vec![ValueId(0)],
            outputs: vec![],
            functions: vec![empty_inner(), empty_inner()],
            region: Function::ROOT,
        }],
        ..empty_fn()
    };
    assert_eq!(f.check(), Ok(()));
}

// ─── check — invalid: inputs ──────────────────────────────────────────────────

// [compute::ir::Function::check.1]
#[test]
fn check_err_step_uses_nonexistent_value() {
    // No params, no prior steps → ValueId(0) is neither a parameter nor an earlier output.
    let f = Function {
        steps: vec![Step {
            op: Op::Unary(UnaryOp::Neg),
            inputs: vec![ValueId(0)],
            outputs: vec![scalar(ScalarKind::F32)],
            functions: vec![],
            region: Function::ROOT,
        }],
        ..empty_fn()
    };
    assert_eq!(f.check(), Err(Error::Malformed { step: 0 }));
}

// [compute::ir::Function::check.1]
#[test]
fn check_err_step_uses_forward_reference() {
    // 0 params; step_0 out = ValueId(0), step_1 out = ValueId(1).
    // step_0 references ValueId(1) — not yet produced.
    let f = Function {
        steps: vec![
            Step {
                op: Op::Unary(UnaryOp::Neg),
                inputs: vec![ValueId(1)],
                outputs: vec![scalar(ScalarKind::F32)],
                functions: vec![],
                region: Function::ROOT,
            },
            Step {
                op: Op::Literal(Literal::Float(0.0)),
                inputs: vec![],
                outputs: vec![scalar(ScalarKind::F32)],
                functions: vec![],
                region: Function::ROOT,
            },
        ],
        ..empty_fn()
    };
    assert_eq!(f.check(), Err(Error::Malformed { step: 0 }));
}

// [compute::ir::Function::check.1]
#[test]
fn check_err_step_names_nonexistent_region() {
    let f = Function {
        name: "f".to_string(),
        params: vec![scalar(ScalarKind::F32)],
        steps: vec![Step {
            op: Op::Unary(UnaryOp::Neg),
            inputs: vec![ValueId(0)],
            outputs: vec![scalar(ScalarKind::F32)],
            functions: vec![],
            region: RegionId(99), // only region 0 (ROOT) exists
        }],
        results: vec![],
        regions: vec![root_region()],
        sizes: vec![],
    };
    assert_eq!(f.check(), Err(Error::Malformed { step: 0 }));
}

// ─── check — invalid: arity ───────────────────────────────────────────────────

// [compute::ir::Function::check.1]
#[test]
fn check_err_wrong_input_count() {
    // Op::Literal takes 0 inputs; providing 1 is wrong.
    let f = Function {
        params: vec![scalar(ScalarKind::F32)],
        steps: vec![Step {
            op: Op::Literal(Literal::Float(1.0)),
            inputs: vec![ValueId(0)], // Literal takes 0 inputs
            outputs: vec![scalar(ScalarKind::F32)],
            functions: vec![],
            region: Function::ROOT,
        }],
        ..empty_fn()
    };
    assert_eq!(f.check(), Err(Error::Malformed { step: 0 }));
}

// [compute::ir::Function::check.1]
#[test]
fn check_err_wrong_output_count() {
    // Op::Literal has exactly 1 output; providing 2 is wrong.
    let f = Function {
        steps: vec![Step {
            op: Op::Literal(Literal::Float(1.0)),
            inputs: vec![],
            outputs: vec![scalar(ScalarKind::F32), scalar(ScalarKind::F32)],
            functions: vec![],
            region: Function::ROOT,
        }],
        ..empty_fn()
    };
    assert_eq!(f.check(), Err(Error::Malformed { step: 0 }));
}

// [compute::ir::Function::check.1]
#[test]
fn check_err_wrong_function_count() {
    // Op::If requires exactly 2 functions; providing 1 is wrong.
    let f = Function {
        name: "f".to_string(),
        params: vec![scalar(ScalarKind::Bool)],
        steps: vec![Step {
            op: Op::If,
            inputs: vec![ValueId(0)],
            outputs: vec![],
            functions: vec![empty_inner()], // Op::If requires 2 functions
            region: Function::ROOT,
        }],
        results: vec![],
        regions: vec![root_region()],
        sizes: vec![],
    };
    assert_eq!(f.check(), Err(Error::Malformed { step: 0 }));
}

// [compute::ir::Function::check.1]
#[test]
fn check_err_reports_first_malformed_step() {
    // step_0 is valid (Literal, produces ValueId(0));
    // step_1 has an invalid input → Malformed { step: 1 }.
    let f = Function {
        steps: vec![
            lit_f32(), // step_0: valid
            Step {
                op: Op::Unary(UnaryOp::Neg),
                inputs: vec![ValueId(99)], // ValueId(99) never exists
                outputs: vec![scalar(ScalarKind::F32)],
                functions: vec![],
                region: Function::ROOT,
            },
        ],
        ..empty_fn()
    };
    assert_eq!(f.check(), Err(Error::Malformed { step: 1 }));
}

// ─── check — invalid: results ─────────────────────────────────────────────────

// [compute::ir::Function::check.2]
#[test]
fn check_err_invalid_result_index_equals_step_count_zero() {
    // 0 steps, results=[ValueId(99)] → Malformed { step: 0 } (steps.len() == 0).
    let f = Function {
        results: vec![ValueId(99)],
        ..empty_fn()
    };
    assert_eq!(f.check(), Err(Error::Malformed { step: 0 }));
}

// [compute::ir::Function::check.2]
#[test]
fn check_err_invalid_result_index_equals_step_count_one() {
    // 1 step (output ValueId(0)), results=[ValueId(99)] → Malformed { step: 1 }.
    let f = Function {
        steps: vec![lit_f32()],
        results: vec![ValueId(99)],
        ..empty_fn()
    };
    assert_eq!(f.check(), Err(Error::Malformed { step: 1 }));
}

// ─── check — inner functions ──────────────────────────────────────────────────

// [compute::ir::Function::check.3]
#[test]
fn check_err_inner_function_malformed() {
    // Op::If with a malformed "then" function (invalid result).
    let bad_then = Function {
        results: vec![ValueId(99)], // invalid: no such value exists
        ..empty_inner()
    };
    let f = Function {
        name: "f".to_string(),
        params: vec![scalar(ScalarKind::Bool)],
        steps: vec![Step {
            op: Op::If,
            inputs: vec![ValueId(0)],
            outputs: vec![],
            functions: vec![bad_then, empty_inner()],
            region: Function::ROOT,
        }],
        results: vec![],
        regions: vec![root_region()],
        sizes: vec![],
    };
    assert!(f.check().is_err());
}

// ─── digest ───────────────────────────────────────────────────────────────────

fn named_fn(name: &str) -> Function {
    Function {
        name: name.to_string(),
        params: vec![scalar(ScalarKind::F32)],
        steps: vec![],
        results: vec![ValueId(0)],
        regions: vec![root_region()],
        sizes: vec![],
    }
}

// [compute::ir::Function::digest.1]
#[test]
fn digest_same_for_equal_functions() {
    let f = named_fn("f");
    assert_eq!(f.digest(), f.clone().digest());
}

// [compute::ir::Function::digest.1]
#[test]
fn digest_ignores_function_name() {
    assert_eq!(named_fn("alice").digest(), named_fn("bob").digest());
}

// [compute::ir::Function::digest.2]
#[test]
fn digest_differs_on_params_change() {
    let make = |kind: ScalarKind| Function {
        name: "f".to_string(),
        params: vec![scalar(kind)],
        steps: vec![],
        results: vec![],
        regions: vec![root_region()],
        sizes: vec![],
    };
    assert_ne!(
        make(ScalarKind::F32).digest(),
        make(ScalarKind::F64).digest()
    );
}

// [compute::ir::Function::digest.2]
#[test]
fn digest_differs_on_steps_change() {
    let base = || Function {
        name: "f".to_string(),
        params: vec![],
        steps: vec![],
        results: vec![],
        regions: vec![root_region()],
        sizes: vec![],
    };
    let f1 = base();
    let f2 = Function {
        steps: vec![lit_f32()],
        ..base()
    };
    assert_ne!(f1.digest(), f2.digest());
}

// [compute::ir::Function::digest.2]
#[test]
fn digest_differs_on_results_change() {
    let f1 = Function {
        params: vec![scalar(ScalarKind::F32)],
        results: vec![ValueId(0)],
        ..empty_fn()
    };
    let f2 = Function {
        params: vec![scalar(ScalarKind::F32)],
        results: vec![],
        ..empty_fn()
    };
    assert_ne!(f1.digest(), f2.digest());
}

// [compute::ir::Function::digest.2]
#[test]
fn digest_differs_on_regions_change() {
    let f1 = empty_fn(); // regions = [root with Licence::Exact]
    let f2 = Function {
        regions: vec![Region {
            name: "root".to_string(),
            licence: Licence::Reorderable, // different licence
            parent: None,
        }],
        ..empty_fn()
    };
    assert_ne!(f1.digest(), f2.digest());
}

// [compute::ir::Function::digest.2]
#[test]
fn digest_differs_on_sizes_change() {
    let f1 = empty_fn();
    let f2 = Function {
        sizes: vec![Size {
            name: "n".to_string(),
            min: 1,
            max: 10,
        }],
        ..empty_fn()
    };
    assert_ne!(f1.digest(), f2.digest());
}

// [compute::ir::Function::digest.2]
#[test]
fn digest_differs_on_inner_function_change() {
    let make = |kind: ScalarKind| -> Function {
        let inner = Function {
            params: vec![scalar(kind)],
            ..empty_inner()
        };
        Function {
            name: "f".to_string(),
            params: vec![scalar(ScalarKind::Bool)],
            steps: vec![Step {
                op: Op::If,
                inputs: vec![ValueId(0)],
                outputs: vec![],
                functions: vec![inner.clone(), inner],
                region: Function::ROOT,
            }],
            results: vec![],
            regions: vec![root_region()],
            sizes: vec![],
        }
    };
    assert_ne!(
        make(ScalarKind::F32).digest(),
        make(ScalarKind::F64).digest()
    );
}

// ─── ROOT ─────────────────────────────────────────────────────────────────────

// [compute::ir::Function::ROOT.1]
#[test]
fn root_is_region_id_zero() {
    assert_eq!(Function::ROOT, RegionId(0));
}

// [compute::ir::Function::ROOT.1]
#[test]
fn root_region_has_correct_properties() {
    // The root region at index Function::ROOT.0 = 0 has the documented name,
    // licence, and parent. Accessing regions[Function::ROOT.0 as usize] implicitly
    // asserts ROOT.0 == 0 on a single-element vector.
    let f = empty_fn();
    let region = &f.regions[Function::ROOT.0 as usize];
    assert_eq!(region.name, "root");
    assert_eq!(region.licence, Licence::Exact);
    assert_eq!(region.parent, None);
}

// ─── Intrinsic::name ─────────────────────────────────────────────────────────

// [compute::ir::Intrinsic::name.1]
#[test]
fn intrinsic_name_spec_examples() {
    assert_eq!(Intrinsic::ClampGl.name(), "clamp_gl");
    assert_eq!(Intrinsic::Atan2.name(), "atan2");
    assert_eq!(Intrinsic::ExpM1.name(), "exp_m1");
    assert_eq!(Intrinsic::Ln1p.name(), "ln_1p");
    assert_eq!(Intrinsic::FromMat3x3.name(), "from_mat3x3");
}

// [compute::ir::Intrinsic::name.1]
#[test]
fn intrinsic_name_standard_cases() {
    assert_eq!(Intrinsic::Abs.name(), "abs");
    assert_eq!(Intrinsic::IsNan.name(), "is_nan");
    assert_eq!(Intrinsic::CheckedAdd.name(), "checked_add");
    assert_eq!(Intrinsic::AbsSquared.name(), "abs_squared");
    assert_eq!(Intrinsic::SinCos.name(), "sin_cos");
    assert_eq!(Intrinsic::TryNormalize.name(), "try_normalize");
    assert_eq!(Intrinsic::LengthSquared.name(), "length_squared");
    assert_eq!(Intrinsic::OverflowingMul.name(), "overflowing_mul");
}
