# Trait methods that share a name with a primitive's own method

Cycle: 0002

## Involved

- Statements: [num::Float::fract.1], [num::Scalar::clamp.1], [num::Scalar::clamp.2], [num::Scalar::min.1], [num::Scalar::max.1], [num::Vector.7], [num::Float.3]
- Rust items: `num::Float::fract`, `num::Scalar::min`, `num::Scalar::max`, `num::Scalar::clamp`
- Tests: `crates/num/tests/vector_componentwise.rs` (`vec2_fract_componentwise`), `crates/num/tests/float_shader.rs` (`fract_self_minus_floor_f32`)
- Tasks: T11, T16, T20, T21, T25

## Root cause

Interface. Most methods of `Scalar`, `Signed`, `Integer` and `Float` have the same name as a method the primitive already has, and for most of them the behavior is the same. For a few it is not, and Rust's method lookup then works against the trait:

- On a primitive, an inherent method wins over a trait method. With `Float` in scope, `(-2.25f32).fract()` and `f32::fract(-2.25)` call Rust's `fract` and return `-0.25`. Only `Float::fract(-2.25f32)` or generic code reaches the trait method, which returns `0.75`.
- `Scalar::clamp` differs from `f32::clamp` and `Ord::clamp` in the same way: the trait method returns a value when `lo` is greater than `hi`, the primitive's own method panics.
- For integers, `min`, `max` and `clamp` come from `Ord`, which is a trait and always in scope. With `Scalar` also in scope, `5u8.min(3)` does not compile: `error[E0034]: multiple applicable items in scope`.

So a reader who knows Rust sees `fract` and writes the primitive's behavior, and nothing in the name tells them otherwise.

## Evidence

Three workers ran into it independently.

- T20 (impl) implemented `Float::fract` by delegating to `f32::fract`. T21 found and corrected it: "The only defect was fract() delegating to f32::fract/f64::fract (which computes self - self.trunc()) instead of self - self.floor() as the spec requires."
- T11 (test) wrote the expectation for `Vector::fract` with the primitive's method:

      assert_eq!(r.y, f32::fract(v.y));

  [num::Vector.7] says `Vector::fract` applies `Float::fract`. T25 (impl) was BLOCKED on this: "`Float::fract` cannot simultaneously equal `self - self.floor()` and `f32::fract` = `self - self.trunc()` for negative inputs." The first integration run failed in both profiles because of it; the test was corrected by hand to `<f32 as Float>::fract(v.y)` and T25 then passed.
- T16 (impl): "`<$t>::min` is ambiguous between Scalar::min and Ord::min for integer types."

Checked after the cycle against the finished implementation: `(-2.25f32).fract()` is `-0.25` and `Float::fract(-2.25f32)` is `0.75` with `num::Float` imported; `5.0f32.clamp(3.0, 1.0)` panics while `Scalar::clamp(5.0f32, 3.0, 1.0)` returns `1.0`; `5u8.min(3)` fails to compile with `num::Scalar` imported.

## Options

1. **Same name means same behavior; rename what differs (recommended).** Add a crate statement that a trait method with the name of a primitive's own method behaves exactly like it. Give the GLSL `fract` a name of its own (for example `fract_floor`), and either let `clamp` panic as Rust's does or rename the non-panicking form. `Vector` follows the same names. This removes the silent wrong result, which is the dangerous case. Cost: `fract` no longer carries its GLSL name, and the ambiguity of `min`, `max` and `clamp` on integers stays, because it comes from `Ord` and not from a difference in behavior.
2. **Rename every colliding method that causes trouble.** As option 1, and also rename `Scalar::min`, `max` and `clamp` (for example `min_of`, `max_of`, `clamp_to`) so that integer code compiles with `Scalar` in scope. Cost: the names move away from both Rust and GLSL, and `Vector::min` and `Vector::max` either follow or differ from their scalar counterparts.
3. **Keep the names and state the trap.** Add statements that say which methods differ from the primitive's own and that they must be called as `Float::fract(x)`. No skeleton change. Cost: the trap stays for every user of the crate; this cycle shows that workers who had the statement in front of them still wrote the primitive's behavior.
