# Statements about "each method of `num`" are tested by sampling

Cycle: 0007 (runs `cycles/0007` to `cycles/0011`)

## Involved

- Statements: [compute::kernel::Sym.3], [compute::kernel::Sym.5], [compute::ir::Intrinsic.1], [compute::ir::Op::Intrinsic.1], [compute::eval.2], [compute::eval.3]
- Rust items: `ir::Intrinsic` (148 variants), the tables of `mirror.rs`, `eval_vector.rs`, `eval_matrix.rs`, `eval_quat.rs`
- Tests: `crates/compute/tests/mirror_*.rs`, `crates/compute/tests/ref_*.rs`

## Root cause

Ambiguous, in the sense that one statement stands for several hundred claims and nothing says how many of them a test has to check. [compute::kernel::Sym.3] covers about 330 methods and [compute::ir::Op::Intrinsic.1] covers every intrinsic on every type it exists for. A tester cannot tell from the text that every method is meant individually, and a task of bounded size cannot enumerate them, so each tester picked representatives.

## Evidence

The reference executor does not evaluate 19 of the 148 intrinsics, and every task is DONE and the integration tests pass (`cycles/0011/integration.txt`, 3233 passed). None of these names occurs in any `crates/compute/src/eval*.rs`:

    Cross Extend Truncate EqMask NeMask LtMask LeMask GtMask GeMask
    FromAngle FromMat2x2 ToMat2x2 FromTranslation FromScale FromQuat ToQuat LookAt Perspective Orthographic

`eval::intrinsic()` panics for them with "intrinsic: no module handled the operation", as [compute::eval.1] says it must when every module returns `None`. No file `crates/compute/tests/ref_*.rs` uses any of them.

The workers said so:

- 0007 T9 (test, scalar mirror): "The tests cover representative methods per trait category (Scalar, Signed, Integer, Float, bool) but not every single one of the ~60 mirror methods. An exhaustive compile-time check of every method would roughly double the file size."
- 0011 T37 (impl, quaternion executor): "Intrinsic::FromMat3x3 for Mat4x4 (and other Mat4x4 constructors like FromTranslation, FromScale) are not handled in the already-implemented eval_matrix.rs. They are also not tested by ref_matrix.rs, so no test failures result."

The list above only has intrinsics with no mention at all. An intrinsic that is handled for one type and not for another (as `FromMat3x3`, handled for `Quat` and not for `Mat4x4`) is not in it.

## Options

1. **State the table, not the rule (recommended).** Keep the blanket statements, and add one statement per family that lists the intrinsics and the types each exists for, for example "[compute::ir::Intrinsic.2] On `Vec3<T>` of a float: `Dot`, `Cross`, `Length`, ...". The tables of `mirror.rs` already hold this, so the statements can be generated from them. Task generation then gives each list to one test task, and a tester can be held to it. Cost: about 15 long statements that repeat what the skeleton says.
2. **One test that walks the enum.** Add a public `Intrinsic::ALL` and a statement that the reference executor evaluates every intrinsic for every layout the mirror offers it for, and test it with a loop that builds each step by hand with `Builder::intrinsic()`. This finds unhandled intrinsics mechanically, but not wrong results, and it needs a public table of which layouts an intrinsic exists for. Cost: a new public item.
3. **Leave the text and fix it in task generation.** `prompts/gentasks.md` could require that a task for a statement with "each" or "every" names the items in its context. Cheapest, and it is what the follow-up run of this cycle does by hand, but the next person who regenerates tasks has to know to do it.
