# Statements about regions and licences that nothing can observe

Cycle: 0007 (runs `cycles/0007` to `cycles/0011`)

## Involved

- Statements: [compute::ir::Function::ROOT.1], [compute::ir::Step.1], [compute::cpu::Reference.1], the `compute::ir::Licence` statements
- Rust items: `ir::Function::ROOT`, `ir::Region`, `ir::Licence`, `ir::Function::check`
- Tests: `crates/compute/tests/ir.rs`, `crates/compute/tests/graph_region.rs`, `crates/compute/tests/reference.rs`

## Root cause

Missing. These statements describe what regions mean, but the only thing that runs a function in this crate is the reference executor, which by [compute::cpu::Reference.1] ignores licences. So the statements hold for any implementation. In addition, [compute::ir::Function::ROOT.1] describes entry 0 of the region table, and `Function::check()` is not required to verify it, so a `Function` built from its public fields can violate it unnoticed.

## Evidence

- 0007 T7 (test): "check() does not validate the root region's name/licence/parent, so no test can enforce the documented properties via the implementation."
- 0007 T15 (test): "The semantic half of this statement — 'belongs to the region of the step that owns the function' as an execution/licence-scoping rule — is not directly observable through the public IR. [...] The execution meaning is not tested because the reference executor ignores licences."
- 0007 T16 (test): the tests of [compute::cpu::Reference.1] "only verify the executor does not panic or error on non-Exact regions".
- The four licence statements were left unassigned in every plan of the cycle for the same reason.

## Options

1. **Give the meaning a function (recommended).** Add `Function::region_of(&self, path) -> RegionId` or `Function::licence_of(...)`, the effective region of a step including steps in owned functions, and restate [compute::ir::Step.1] as what it returns. Backends need exactly this, and it makes the statement testable now. Also add to [compute::ir::Function::check.1] that entry 0 of the regions must be the root region. Cost: one public item and one more check.
2. **Mark them as definitions.** Move the licence statements and the second half of [compute::ir::Step.1] to purpose text or `## Terms` until a backend exists. Nothing to build or test; the risk is that they are forgotten when the first backend arrives.
3. **Leave them** as statements that stay unassigned each cycle.
