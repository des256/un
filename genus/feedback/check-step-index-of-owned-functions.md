# `Function::check()` does not say which step index a malformed owned function gives

Cycle: 0007 (runs `cycles/0007` to `cycles/0011`)

## Involved

- Statements: [compute::ir::Function::check.1], [compute::ir::Function::check.2], [compute::ir::Function::check.3]
- Rust items: `ir::Function::check`, `Error::Malformed { step }`
- Tests: `crates/compute/tests/ir.rs`

## Root cause

Ambiguous. [compute::ir::Function::check.3] says owned functions are checked "in the same way", but `Error::Malformed` holds one index. It can be the index of the step in the outer function that owns the malformed function, or the index of the offending step inside the owned function.

## Evidence

0007 T7 (test): "The spec says check.3 'checks the functions that steps own in the same way', but does not specify what step index is in the Malformed error when an inner function is malformed. The test uses assert!(f.check().is_err()) rather than checking the exact Malformed { step } value." The implementation had to pick one, and no test holds it to the choice.

## Options

1. **The index of the owning step (recommended).** Add: "when a function that a step owns is malformed, the index is that of the owning step in the outermost function". One number always points into the function `check()` was called on. Cost: the position inside the owned function is lost.
2. **A path.** Change the error to `Malformed { path: Vec<usize> }`, the owning steps from the outside in and then the step. Precise, but a public type changes and every test of `check.1` and `check.2` with it.
3. **Say it is unspecified.** State that only the fact of the error is specified for owned functions. Cheapest; matches the test as written.
