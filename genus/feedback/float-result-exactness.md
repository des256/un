# The specification does not say how exactly a float result must match

Cycle: 0002

## Involved

- Statements: [num::Float.3], [num::Float.5], [num::Float::mix.1], [num::Vector.7], and every statement that gives a float result as a formula ([num::Float::fract.1], [num::Float::modulo.1], [num::Float::smoothstep.1], [num::Vector::reflect.1], [num::Vector::refract.1], [num::Matrix::inverse.1] and others)
- Rust items: `num::Float` and its implementations for `f32` and `f64`
- Tests: `crates/num/tests/float.rs` (`cosh_matches_primitive_f32` and the other `*_matches_primitive_*` tests), `crates/num/tests/vector_componentwise.rs`, `crates/num/tests/float_shader.rs`
- Tasks: T6, T7, T11, T20

## Root cause

Ambiguous. [num::Float.3] says the methods "have the behavior of the primitive's own method of the same name", and the formula statements say a method "returns" an expression. Neither says whether a test may demand the identical bits, the same expression evaluated in the same order, or a value within some distance. [num::Float.5] only rules out bit-identity between platforms. Test workers filled the gap with bit-equality, and that turned out not to hold even on one platform and one build.

## Evidence

- T6 (test) compared every delegating method with `assert_eq!`:

      assert_eq!(Float::cosh(v), v.cosh(), "cosh({v})");

- T20 (impl) delegated `Float::cosh` to `f32::cosh` and the test still failed in the release profile: "LLVM constant-folds direct calls (v.cosh()) using double-precision intermediate giving 1.5430807, while a non-inlined wrapper issues a runtime coshf call that returns 1.5430806. Adding #[inline] to all methods makes both call sites fold identically and the test passes."
- Reproduced after the cycle: with the 96 `#[inline]` attributes removed from `crates/num/src/float.rs`, `cargo test -p num --release --test float` fails with

      assertion `left == right` failed: cosh(1)
        left: 1.5430806
       right: 1.5430807

  and the debug profile passes. The implementation that fails is the one the statement describes.
- T11 (test) reasoned from [num::Float.5]: "The note num::Float.5 only concerns cross-platform bit-identity, not within-platform consistency, so assert_eq! is appropriate here." The reproduction above shows that this does not follow.
- T7 (test) on [num::Float::mix.1]: "An implementation using the alternative form [`self + (other - self) * t`] would pass these cases; picking inputs where the two forms diverge would make the test too strict given the spec only states the mathematical formula." The worker chose inputs on which both forms agree, so the test does not tell them apart.

The current tests pass only because of the `#[inline]` attributes, which is a property of the optimizer and not of the specification. A compiler update can turn them red without any change to the code.

## Options

1. **State a tolerance for transcendental methods and exactness for the rest (recommended).** Add crate statements: the methods the standard library computes exactly (`floor`, `ceil`, `round`, `trunc`, `sqrt`, `recip`, `mul_add`, `to_bits`, `from_bits`, the classification methods) match the primitive's own result exactly; the transcendental methods match it within a stated relative distance; a formula is evaluated as written. Tests become robust and still catch a wrong function. Cost: a number has to be chosen, and "evaluated as written" forbids algebraically equal rewrites such as the other form of `mix`.
2. **A tolerance everywhere.** One statement: every float result is within a stated relative distance of the described value. Simplest to state and to test. Cost: it permits small deviations where exact results are cheap and expected, for example `floor`, and tests for special values (NaN, infinities, signed zero) need their own wording.
3. **Require bit-equality and specify how to get it.** Keep the present reading and add that the delegating methods are `#[inline]`. Cost: it specifies an implementation detail, depends on compiler behavior that is not guaranteed, and does nothing for the formula statements.
