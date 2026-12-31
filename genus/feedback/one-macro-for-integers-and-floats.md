# The single macros in the skeleton cannot hold the specified behavior

Cycle: 0002

## Involved

- Statements: [num::Scalar::min.1], [num::Scalar::min.2], [num::Scalar::max.1], [num::Scalar::max.2], [num::Scalar::clamp.1]
- Rust items: the `scalar!` macro in `genus/crates/num/scalar.rs`, the `signed!` macro in `genus/crates/num/signed.rs` and the `integer!` macro in `genus/crates/num/integer.rs`, with their invocations
- Tasks: T16, T17, T18, T19

## Root cause

Interface. The skeleton writes one macro, `scalar!`, and invokes it for the integers and for the floats. The body of `min()`, `max()` and `clamp()` is therefore the same code for both. The statements ask for different behavior: [num::Scalar::min.2] and [num::Scalar::max.2] apply to floats only (NaN handling), and the integers have no `is_nan()`. A single body that serves both is possible but contorted. The task rules say that code the skeleton writes out stays as it is, so the worker had to choose between an awkward body and changing the skeleton's structure.

## Evidence

- T16 (impl): "The skeleton used a single macro for all types, but `<$t>::min` is ambiguous between Scalar::min and Ord::min for integer types. Split into two macros: scalar_int (using Ord::min/Ord::max) and scalar_float (with explicit NaN-handling logic). The public API is unchanged."
- `crates/num/src/scalar.rs` now has `scalar_int!` and `scalar_float!`, each repeating the five constants, where `genus/crates/num/scalar.rs` has `scalar!`. The implementation no longer matches the skeleton file it was copied from in T1, and the runner accepted it because only the public API is checked through tests.
- `signed.rs` has the same shape (`signed!` for integers and floats, with [num::Signed::sign.2], [num::Signed::sign.3] and the two `copysign()` statements differing by kind). `crates/num/src/signed.rs` now has `signed_int!` and `signed_float!`. T17 made that change and reported no concern.
- `crates/num/src/integer.rs` still has one `integer!` macro, but it now takes a signedness flag (`integer!(false, u8 ...)`, `integer!(true, i8 ...)`), because [num::Integer::extract_bits.2] and [num::Integer::extract_bits.3] differ for signed and unsigned integers. T18 and T19 reported no concern about it either.

The public API is unaffected and all tests pass. The cost is that the next `skeleton` task for one of these three files compares against a skeleton the implementation has already left, and that two of the three changes were made without a word in the report.

## Options

1. **Split the macros in the skeleton where behavior differs (recommended).** Write `scalar!` and `signed!` as an integer macro and a float macro in the skeleton, as T16 and T17 did, and give `integer!` its signed and unsigned forms. The skeleton then shows where the two kinds differ, and the implementation can follow it without restructuring. Cost: the constants are written twice per file.
2. **Allow restructuring of private skeleton code.** Keep the skeleton and change the rule: private items written out in the skeleton, such as macros, may be reorganized as long as the public API is unchanged. Cost: implementation and skeleton drift apart file by file, and a later skeleton change is harder to apply.
3. **Keep the single macro and pass the differing bodies as arguments.** One macro, invoked with the `min`, `max` and `clamp` bodies per kind. No duplication of constants. Cost: the skeleton has to contain those bodies or placeholders for them, which is harder to read than two macros.
