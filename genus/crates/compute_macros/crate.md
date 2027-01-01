# Compute Macros Crate

## Purpose

The procedural macros of `compute`. They exist as a separate crate only because Rust requires it; programs use them through the re-exports of `compute`, and the code they generate refers to items of `compute` by the path `::compute`.

`#[region]` leaves the function body as it is and only labels the steps it adds to the graph. `#[derive(Element)]` makes a struct usable as an element.

A third macro, `#[kernel]`, is planned and not part of this version: it will translate a function that computes one element into a `compute` kernel, and it is the only macro that translates code. Until it exists, a kernel is written by implementing `Kernel` by hand. What is known about it is kept under Open Questions.

## Terms

The terms of `compute` are used here with the same meaning, qualified as "compute kernel", "compute region" and so on.

- **licence argument**: The argument of `#[region]`: nothing, `exact`, `reorderable` or `quant(calib = "...")`.

## Features

### `#[derive(Element)]`

- [compute_macros::Element.1] `#[derive(Element)]` on a struct with named fields whose types all implement `Element` implements `Element` for the struct.
- [compute_macros::Element.2] The layout is `Layout::Struct` with the name of the struct and one `Field` per field in declaration order.
- [compute_macros::Element.3] The offset of a field is the sum of the sizes of the fields before it, and the size of the struct is the sum of the sizes of its fields.
- [compute_macros::Element.4] `write()` writes each field at its offset, and `read()` reads each field from its offset.
- [compute_macros::Element.5] `#[derive(Element)]` on anything else is a compile error that names the problem.
- [compute_macros::Element.6] The text of a compile error of `#[derive(Element)]` is not specified.

### `#[region]`

- [compute_macros::region.1] `#[region]` on a function whose first parameter is a compute handle replaces the body by a call of `Graph::region()` on the graph of that parameter, with the name of the function, the licence of the licence argument, and the original body as `build`.
- [compute_macros::region.2] Without a licence argument the licence is `Licence::Exact`; `exact` gives `Licence::Exact`, `reorderable` gives `Licence::Reorderable`, and `quant(calib = "...")` gives `Licence::Quant` with the string as `calibration`.
- [compute_macros::region.3] The signature of the function is unchanged.
- [compute_macros::region.4] `#[region]` on anything else than a function with at least one parameter, or with another licence argument, is a compile error that names the problem.
- [compute_macros::region.5] `#[region]` does not check that the first parameter is a compute handle; when it is not, the error is the one Rust gives for the generated call.

## External Dependencies

none.

## Open Questions

- `#[region]` takes the graph from the first parameter. A region function without a handle parameter, such as one that only creates inputs, has no graph to take.
- Without outside libraries the macros parse Rust tokens themselves. That is little work for `#[region]` and `#[derive(Element)]`; for `#[kernel]` it means a parser for a part of Rust's expressions, and whether `genus/principles.md` makes an exception for that is undecided.
- `#[derive(Element)]` does not yet give symbolic values of the struct a method per field, nor a way to build one from its fields. Both are planned with `#[kernel]`; until then `Sym::field()` and `Builder::construct()` are used directly. The methods need an extension trait, and how that trait is named and imported is undecided.

### Planned: `#[kernel]`

The intended behaviour, not yet statements:

- `#[kernel]` on a function with one parameter of an `Element` type and an `Element` return type replaces it by a unit struct of the same name and visibility that implements `Kernel`, with the parameter type as `In`, the return type as `Out` and the name of the function as `NAME`.
- `Kernel::call()` of that struct is the host function.
- The struct can be called like the function was: `name(value)` calls the host function.
- `Kernel::build()` of that struct adds steps that compute, for every input, the value the host function returns for it.
- The body of the function may use `let` bindings, literals, the operators `+`, `-`, `*`, `/`, `%`, unary `-`, `!`, `&&`, `||`, the comparison operators, field access, struct literals, method calls, and `if` with `else` as an expression.
- An `if` becomes an `Op::If` step through `Builder::branch()`.
- A field access becomes a call of the method with the name of the field, and a struct literal becomes an `Op::Construct` step.
- A call `name(arguments)` of a plain name is the call of another kernel and adds the steps of that kernel.
- A call `Type::function(arguments)` becomes the call of the associated function of the same name on symbolic values of that type.
- A method call, an arithmetic or bit operator and a literal are left as written: the compute mirror gives them their meaning on symbolic values.
- A comparison operator becomes the call of `equals()`, `differs()`, `less()`, `less_or_equal()`, `greater()` or `greater_or_equal()`, and `&&` and `||` become the calls of `and()` and `or()`.
- A function body that uses anything else is a compile error that names the construct.

Still undecided:

- The struct that replaces a `#[kernel]` function is callable because it dereferences to a function pointer. This compiles with Rust 1.100, but it is an unusual construction; the alternative is that host code writes `name.call(value)`.
- `#[kernel]` on an `impl` block (an environment through `&self`, and roles such as vertex and fragment through the methods of a trait) is the general form and is not described yet.
- A host constant cannot be the receiver of a method on symbolic values. The intended rule: a path whose last segment is written in upper case, such as `Vec3::X` or `RADIUS`, is a constant and is wrapped in `Builder::constant()`. A literal that is used as a receiver could be wrapped in the same way, and then needs a type suffix where nothing else fixes its type.
- `&&` and `||` do not evaluate their right side on the host when the left side decides the result; as `and()` and `or()` both sides are always part of the function. Whether they should become `Op::If` steps is undecided.
- A call `Type::function(arguments)` cannot be told apart from a call on a type that is not an element, and the compute mirror needs its first argument to be a symbolic value. A literal that stands alone, as in `let x = 2.0;`, stays a host value, which is only an operand.
- Loops, `match` and mutable bindings inside a kernel.
- A kernel written inline as a closure. Rust has no attributes on closure expressions, and a function-like macro named `kernel!` cannot exist next to the attribute `#[kernel]`, so it needs another name or is left out.
