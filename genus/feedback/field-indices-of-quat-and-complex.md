# The field indices of `Quat` and `Complex` are not stated

Cycle: 0007 (runs `cycles/0007` to `cycles/0011`)

## Involved

- Statements: [compute::kernel::Sym.12], [compute::ir::Op::Field.1], [compute::ir::Op::Construct.1], [compute::Element.1]
- Rust items: `ir::Op::Field`, `ir::Op::Construct`, the field methods of `Sym<Quat<T>>` and `Sym<Complex<T>>`
- Tests: `crates/compute/tests/mirror_quat_complex.rs`

## Root cause

Missing. [compute::ir::Op::Field.1] speaks of "the field, component or column with that index" and no statement says which index a field has. For a vector or a matrix the order is hard to get wrong; for a quaternion and a complex number it can only be inferred from the order in which [compute::Element::write.1] writes them.

## Evidence

0007 T12 (test): "The spec does not explicitly assign index numbers to Quat fields (x,y,z,w) or Complex fields (re,im). Tests pin Op::Field(0..3) and Op::Field(0..1) respectively, inferred from the Element::write ordering [...] if a correct implementation used a different field-index scheme the hardcoded-index tests would spuriously fail." The tests and the implementation agree on x, y, z, w and re, im, by inference on both sides.

## Options

1. **State the order (recommended).** Add to [compute::ir::Op::Field.1] or as a new statement: "the fields of a quaternion are `x`, `y`, `z`, `w` with the indices 0 to 3, and those of a complex number `re`, `im` with the indices 0 and 1". This is what is built. Cost: none.
2. **One rule for all layouts.** State once that field `i` of any element is the `i`-th thing `Element::write()` writes at the top level. Shorter and covers future layouts, but a matrix (columns) and a struct (declared fields) each need the rule spelled out anyway.
