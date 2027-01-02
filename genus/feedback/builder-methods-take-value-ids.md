# `Builder::construct()`, `intrinsic()` and `intrinsic_pair()` cannot capture

Cycle: 0007 (runs `cycles/0007` to `cycles/0011`)

## Involved

- Statements: [compute::kernel::Builder::construct.1], [compute::kernel::Builder::intrinsic.1], [compute::kernel::Builder::intrinsic_pair.1], [compute::kernel::Builder.2], [compute::kernel::Builder.4], [compute::kernel::Sym::value.2], [compute::kernel::Sym.18], [compute::kernel::Sym.19]
- Rust items: `kernel::Builder::construct`, `kernel::Builder::intrinsic`, `kernel::Builder::intrinsic_pair`, `kernel::Builder::step`, `kernel::Builder::step_pair`, `kernel::Sym::place`, `ir::ValueId`

## Root cause

Interface. The first skeleton gave `mirror.rs` no way to add a step: the three public methods take `ValueId`, which does not say which function the value belongs to, so they cannot capture a value from outside a call of `then`, `otherwise` or `body`, and they cannot add `Op::Unary` or `Op::Binary` at all. The recorder that can do both was private to `kernel.rs`. This was repaired during the cycle with three crate-private items and the statements [compute::kernel::Sym.18] and [compute::kernel::Sym.19]. What remains is that the public methods still have the weakness, now stated as a duty of the caller in [compute::kernel::Builder.4], which nothing checks.

## Evidence

The three attempts at the mirror task in `cycles/0009` each produced a mirror that passed all 205 tests, and each had to edit `kernel.rs`, which the task did not allow:

- 0009 T31.1: "added `binary_step` and `unary_step` public methods to Builder in kernel.rs as a necessary prerequisite (the mirror macros emit Op::Binary/Op::Unary steps but had no public API path to do so)"
- 0009 T31.2: "promoted from private to `pub(crate)` — `Builder::recorder`, `Sym::builder`, `Sym::place`, `Sym::marker`"
- 0009 T31.3: "kernel.rs required two pub(crate) helpers (add_step, add_step_pair) because mirror.rs is a sibling module and cannot access Builder::recorder"

After the skeleton got `Builder::step()`, `Builder::step_pair()` and `Sym::place()`, the mirror task passed on its first attempt (0010 T31.1).

In the implementation, `Builder::construct()` and `Builder::intrinsic()` turn each `ValueId` into a place of the innermost scope (`Recorder::current_place()` in `crates/compute/src/record.rs`). A `ValueId` taken with `Sym::value()` from a symbolic value outside a branch and passed to `Builder::intrinsic()` inside it therefore names whatever value has that number in the inner function, silently.

## Options

1. **Take symbolic values (recommended).** Change the three methods to take `&[Sym<'_, _>]` or, because the element types differ, a small public `Place`-like handle that `Sym` converts into (`sym.into()`). They then capture like every other method, [compute::kernel::Builder.4] goes away, and `Builder::step()` could be expressed through them. Cost: a change to three public signatures and to the tests in `kernel.rs`, `kernel_capture.rs` and `mirror_*.rs` that call them with `.value()`.
2. **Keep `ValueId` and check it.** Leave the signatures and make the methods panic when a `ValueId` is not a value of the innermost function. That catches a number that is too large, but not a number that happens to exist in both functions, so it cannot be made reliable.
3. **Keep it as it is.** [compute::kernel::Builder.4] stays a duty of the caller. Acceptable while the only callers are tests and the planned `#[kernel]` macro, which can use `Builder::step()`; not acceptable once libraries build kernels by hand.
