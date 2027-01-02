# Compute Crate

## Purpose

One way to describe computation over arrays of values, so that graphics shaders, simulations, image and video processing, and model inference and training can share data and run on whatever hardware is present. A program builds a function in one IR; the function is then planned onto backends and run. This crate holds that IR, the two ways to build it from Rust, the store for large constants such as model weights, and a reference executor on the CPU that defines what every function means.

The IR has one type system for scalars, vectors, matrices, structs and tensors. An operation is recorded at the level its author wrote it: a convolution stays a convolution and a dot product stays a dot product. Each operation has a definition one level down (a tensor operation in terms of elements, a vector operation in terms of scalars as `num` states it), and breaking an operation down is something a backend asks for, never something that happens while the function is built.

This version covers the IR and the reference executor. Backends, placement, plans and their cache, baking, pipelines with clocks and state, rates, bindings and fences are designed but not yet described here.

The macros `#[region]` and `#[derive(Element)]` live in `compute_macros` and are re-exported from this crate. A kernel is written by implementing `Kernel`; the macro `#[kernel]` that will do this from an ordinary function is planned for a later version.

## Terms

- **element**: A value of a type that implements `Element`: a scalar, a vector, a matrix, a quaternion, a complex number or a struct of these.
- **tensor**: An array of elements of one type, with a shape. Elements are ordered row-major: the last dimension varies fastest.
- **value**: What a parameter or a step output stands for: one element or one tensor. Values are numbered within a function: the parameters first, then the outputs of each step in order.
- **step**: The application of one operator to values. A step has any number of inputs and any number of outputs, and may own functions.
- **operator**: One of the variants of `Op`. The set is closed: libraries compose operators and do not add any.
- **function**: Typed parameters, a list of steps, and the values that are its results. A function refers to nothing outside itself.
- **graph**: A function over tensors while it is being built, together with its store.
- **kernel**: A function over elements that an operator such as `Op::Map` applies once per element.
- **buffer**: A handle to one tensor value of a graph. A buffer does not hold data.
- **handle**: A value that refers to a graph, such as a buffer. Types built on buffers (images, tensors of a library) are handles too.
- **symbolic value**: A `Sym`: a handle to one element value of a function that is being built with a `Builder`.
- **host value**: An ordinary Rust value of an element type, as opposed to a symbolic value.
- **operand**: An argument of a method or operator on symbolic values: a symbolic value, or a host value that becomes a constant in the function.
- **checked value**: A `SymOption`: a symbolic `bool` and a symbolic value that together stand for what an `Option` is on the host. It exists only while a function is built; the IR has no `Option`.
- **mirror**: The methods and operators of `num` as they exist on symbolic values.
- **size**: A named whole number that is not known when the function is built, with a smallest and a largest allowed value.
- **dimension**: A `Dim`: the extent of a tensor in one direction, as a fixed number or an expression over sizes.
- **shape**: The dimensions of a tensor.
- **region**: A named set of steps of a function with a licence. Every step belongs to exactly one region. Regions nest.
- **licence**: What an implementation may change about the results of the steps of a region, compared to the reference executor.
- **reference executor**: `cpu::Reference`. Its results are the meaning of a function; every other way to run it is measured against it.
- **store**: A set of byte blobs, each found by the digest of its content.
- **digest**: The SHA-256 hash of a sequence of bytes.

## Features

### Elements

- [compute::ScalarElement.1] `bool`, `u8`, `u16`, `u32`, `u64`, `i8`, `i16`, `i32`, `i64`, `f32` and `f64` implement `Element` and `ScalarElement`.
- [compute::Element.1] `Vec2<T>`, `Vec3<T>`, `Vec4<T>`, `Mat2x2<T>`, `Mat3x3<T>`, `Mat4x4<T>`, `Quat<T>` and `Complex<T>` of `num` implement `Element` for every `T` that implements `ScalarElement`.
- [compute::Layout.1] The layout of a vector is `Layout::Vector` and of a matrix `Layout::Matrix`, with the kind of the component and the dimension; the layout of `Quat<T>` is `Layout::Quaternion` and of `Complex<T>` is `Layout::Complex`, with the kind of the component.
- [compute::Element.2] `Element` can be implemented by types outside this crate.
- [compute::ScalarElement::KIND.1] `ScalarElement::KIND` is the kind of the scalar, and `Element::LAYOUT` of a scalar is `Layout::Scalar` with that kind.
- [compute::Layout::size.1] `Layout::size()` returns the number of bytes `Element::write()` writes: the size of the scalar, the size of the component times the number of components of a vector, the size of the component times the square of the dimension of a matrix, four times the size of the component of a quaternion, twice the size of the component of a complex number, and the `size` of a struct.
- [compute::ScalarKind::size.1] `ScalarKind::size()` returns 1 for `Bool`, `U8` and `I8`, 2 for `U16` and `I16`, 4 for `U32`, `I32` and `F32`, and 8 for `U64`, `I64` and `F64`.
- [compute::Element::write.1] `Element::write()` writes the value to the first `LAYOUT.size()` bytes of `bytes`: a `bool` as 0 or 1, another scalar in little-endian order, a vector as its components in order, a matrix as its columns in order, a quaternion as `x`, `y`, `z` and `w`, and a complex number as `re` and `im`.
- [compute::Element::read.1] `Element::read()` returns the value that `Element::write()` wrote to `bytes`.
- [compute::Element::write.2] `Element::write()` and `Element::read()` panic when `bytes` is shorter than `LAYOUT.size()`.

### Dimensions and shapes

- [compute::Dim::from.1] `Dim::from()` returns `Dim::Fixed` with the value.
- [compute::Dim.1] The operators `+`, `-`, `*` and `/` on dimensions return `Dim::Add`, `Dim::Sub`, `Dim::Mul` and `Dim::Div` of the operands; `/` stands for division that rounds down.
- [compute::Dim.2] A dimension may have the value 0; a tensor with such a dimension has no elements, and its data is empty.
- [compute::Dim::value.1] `Dim::value()` returns the value of the dimension with each size replaced by what `sizes` returns for it.
- [compute::Dim::value.2] `Dim::value()` returns `None` when `sizes` returns `None` for a size the dimension uses, when a subtraction would go below zero, or when a division is by zero.
- [compute::Dim::bounds.1] `Dim::bounds()` returns the smallest and largest value of the dimension by interval arithmetic over the `min` and `max` of each size, where `sizes[i]` describes `SizeId(i)`.
- [compute::Dim::bounds.2] `Dim::bounds()` returns `None` when the dimension uses a size that `sizes` does not have, when a subtraction can go below zero, or when a divisor can be zero.
- [compute::Dim::same.1] `Dim::same()` returns `true` only when the two dimensions have the same value for every value of the sizes.
- [compute::Dim::same.2] `Dim::same()` returns `true` for two dimensions that differ only in the order or grouping of the operands of `+` and `*`, or in fixed numbers that are already added or multiplied together.
- [compute::Dim::same.3] `Dim::same()` may return `true` or `false` for two dimensions that have the same value for every value of the sizes in a way [compute::Dim::same.2] does not name.
- [compute::Shape::fixed.1] `Shape::fixed()` returns the shape with one `Dim::Fixed` per entry.
- [compute::Shape::rank.1] `Shape::rank()` returns the number of dimensions.
- [compute::Shape::count.1] `Shape::count()` returns the product of the dimensions, which is `Dim::Fixed(1)` for rank 0.
- [compute::Shape::same.1] `Shape::same()` returns whether the shapes have the same rank and `Dim::same()` holds for each pair of dimensions.
- [compute::Shape::value.1] `Shape::value()` returns the value of each dimension, or `None` when `Dim::value()` returns `None` for one of them.

### Errors

- [compute::Error.1] `Error` displays as `shape mismatch` for `ShapeMismatch`, `expected {expected} elements, found {found}` for `DataLength`, and `buffer belongs to another graph` for `ForeignBuffer`.
- [compute::Error.2] `Error` displays as `value {n} is not an input` for `NotInput`, `input {n} was not fed` for `MissingFeed`, `size {n} is missing` for `MissingSize` and `size {n} cannot be {value}` for `SizeOutOfRange`, with `n` the number inside the `ValueId` or `SizeId`.
- [compute::Error.3] `Error` displays as `constant {digest} is not in the store` for `MissingConstant`, with the digest as 64 lower-case hexadecimal digits.
- [compute::Error.4] `Error` displays as `step {step} is malformed` for `Malformed`.

### Store

- [compute::store::Digest::of.1] `Digest::of()` returns the digest of `bytes`.
- [compute::store::Store::put.1] `Store::put()` stores a copy of `bytes` and returns its digest.
- [compute::store::Store::put.2] `Store::put()` of bytes that are already stored changes nothing and returns the same digest.
- [compute::store::Store::get.1] `Store::get()` returns the bytes with that digest, or `None` when they are not stored.
- [compute::store::Store::contains.1] `Store::contains()` returns whether bytes with that digest are stored.
- [compute::store::Store.1] A clone of a `Store` refers to the same blobs.

### The IR

- [compute::ir::Function::value_count.1] `Function::value_count()` returns the number of parameters plus the number of outputs of all steps.
- [compute::ir::Function::value_type.1] `Function::value_type()` returns the type of the value, or `None` when the function has no such value.
- [compute::ir::Function::check.1] `Function::check()` returns `Error::Malformed` with the index of the first step that has an input that is not a parameter or an output of an earlier step, that names a region the function does not have, or that has another number of inputs, outputs or functions than its operator takes.
- [compute::ir::Function.1] A function that a step owns has no regions and no sizes of its own: the regions and sizes its steps and types name are those of the outermost function.
- [compute::ir::Step.1] In a function that a step owns, a step with the region `Function::ROOT` belongs to the region of the step that owns the function.
- [compute::ir::Function::check.2] `Function::check()` returns `Error::Malformed` with the number of steps as index when a result is not a value of the function.
- [compute::ir::Function::check.3] `Function::check()` checks the functions that steps own in the same way.
- [compute::ir::Function::digest.1] `Function::digest()` returns the same digest for two functions that are equal, and the name of the function is not part of it.
- [compute::ir::Function::digest.2] `Function::digest()` returns different digests for two functions that differ in their parameters, steps, results, regions or sizes, including a difference inside a function that a step owns.
- [compute::ir::Function::digest.3] Which bytes `Function::digest()` hashes is not specified beyond [compute::ir::Function::digest.1] and [compute::ir::Function::digest.2].
- [compute::ir::Function::ROOT.1] `Function::ROOT` is the region every function has: the name `root`, the licence `Licence::Exact` and no parent.
- [compute::ir::Op::Literal.1] `Op::Literal` takes no input and has one scalar output: `Literal::Float` converted to the float type of the output, `Literal::Int` or `Literal::Uint` converted to its integer type, or `Literal::Bool`, each conversion as the Rust `as` operator does it.
- [compute::ir::Op::Unary.1] `Op::Unary` takes one element and `Op::Binary` two, and each has one element output.
- [compute::ir::Op::Binary.1] The types an `Op::Unary` or `Op::Binary` step takes and returns are those for which `num` or Rust defines the operator of the same name: two elements of the same type, a vector, matrix, quaternion or complex number with its scalar, a matrix with its vector, and a quaternion with a `Vec3`.
- [compute::ir::BinaryOp.1] `BinaryOp::Eq`, `Ne`, `Lt`, `Le`, `Gt` and `Ge` take two scalars of the same type and have a `bool` output; `BinaryOp::And` and `BinaryOp::Or` take two `bool` values.
- [compute::ir::BinaryOp.2] `BinaryOp::BitAnd`, `BitOr` and `BitXor` take two integers of the same type or two `bool` values; `BinaryOp::Shl` and `BinaryOp::Shr` take an integer and a `u32`; `UnaryOp::Not` takes an integer or a `bool`.
- [compute::ir::Op::Select.1] `Op::Select` takes a `bool` and two elements of the same type and has one output: the second input when the first is true, the third otherwise.
- [compute::ir::Op::Field.1] `Op::Field` takes one element and has one output: the field, component or column with that index.
- [compute::ir::Op::Construct.1] `Op::Construct` takes the fields, components or columns of an element in order and has that element as output.
- [compute::ir::Intrinsic::name.1] `Intrinsic::name()` returns the name of the variant in snake case, with a digit kept next to the letters before it: `ClampGl` gives `clamp_gl`, `Atan2` gives `atan2`, `ExpM1` gives `exp_m1`, `Ln1p` gives `ln_1p`, `FromMat3x3` gives `from_mat3x3`.
- [compute::ir::Op::Intrinsic.1] `Op::Intrinsic` takes elements; its outputs are what the method or associated function of `num` with the name `Intrinsic::name()` returns for those inputs, on the type of the first input for a method and on the type of the first output for an associated function.
- [compute::ir::Op::Intrinsic.2] An `Op::Intrinsic` step has one output, or two when the `num` method returns a pair or an `Option`.
- [compute::ir::Op::Intrinsic.3] For a `num` method that returns an `Option`, the first output is a `bool` that is true when the method returns `Some`, and the second output is the value.
- [compute::ir::Op::Intrinsic.4] The value is what the method returns in `Some` when the `bool` is true.
- [compute::ir::Op::Intrinsic.5] When the `bool` is false, the value of `Intrinsic::TryNormalize` is what `normalize()` returns; of `Intrinsic::CheckedAdd`, `CheckedSub` and `CheckedMul` what `wrapping_add()`, `wrapping_sub()` and `wrapping_mul()` return; of `Intrinsic::CheckedDiv` and `CheckedRem` zero; and of `Intrinsic::Inverse` on a matrix the transpose of the matrix of cofactors with each component divided by the determinant.
- [compute::ir::Intrinsic::Row.1] `Intrinsic::Row` takes a matrix and a `u32` literal and stands for `Matrix::row()`.
- [compute::ir::Op::Constant.1] `Op::Constant` takes no input and has one tensor output whose elements are the bytes with that digest in the store, read with `Element::read()` in order.
- [compute::ir::Op::Map.1] `Op::Map` takes one or more tensors of the same shape and owns one kernel with one element parameter per input; it has one tensor output of that shape per result of the kernel.
- [compute::ir::Op::Map.2] The element at a position of an output of `Op::Map` is the matching result of the kernel for the elements of the inputs at that position.
- [compute::ir::Op::Conv.1] `Op::Conv` takes a tensor and a tensor of weights and has one tensor output.
- [compute::ir::Op::If.1] `Op::If` takes a `bool` followed by any number of values, and owns two functions whose parameters are those values and whose results have the same types; its outputs are the results of the first function when the `bool` is true and of the second otherwise.
- [compute::ir::Op::Loop.1] `Op::Loop` takes a `u32` count followed by any number of carried values, and owns one function whose parameters are a `u32` iteration number and the carried values, and whose results are a `bool` and the carried values.
- [compute::ir::Op::Loop.2] `Op::Loop` runs its function with the iteration numbers 0, 1 and so on, each time with the carried values the previous run returned, until the count is reached or a run returns `false`; its outputs are the carried values after the last run, and the inputs when the count is 0.
- [compute::ir::Op.1] `Op::If` and `Op::Loop` work on elements and on tensors alike.

### Kernels

- [compute::kernel::Builder::new.1] `Builder::new()` returns a builder for an empty function.
- [compute::kernel::Builder::param.1] `Builder::param()` adds a parameter of type `Type::Element(T::LAYOUT)` and returns a symbolic value for it.
- [compute::kernel::Builder::literal.1] `Builder::literal()` adds an `Op::Literal` step with `Literal::Float` for a float, `Literal::Int` for a signed integer, `Literal::Uint` for an unsigned integer and `Literal::Bool` for a `bool`, holding the value converted as the Rust `as` operator does it.
- [compute::kernel::Builder::select.1] `Builder::select()` adds an `Op::Select` step.
- [compute::kernel::Builder::construct.1] `Builder::construct()` adds an `Op::Construct` step with `fields` as inputs and `T` as the type of its output.
- [compute::kernel::Builder::intrinsic.1] `Builder::intrinsic()` adds an `Op::Intrinsic` step with `inputs` and `T` as the type of its output.
- [compute::kernel::Builder::intrinsic_pair.1] `Builder::intrinsic_pair()` adds an `Op::Intrinsic` step with `inputs` and two outputs of the types `A` and `B`.
- [compute::kernel::Builder.4] The values in `fields` of `Builder::construct()` and in `inputs` of `Builder::intrinsic()` and `Builder::intrinsic_pair()` are values of the innermost function that is being recorded.
- [compute::kernel::Builder::constant.1] `Builder::constant()` adds steps whose value is the host value: an `Op::Literal` step for a scalar, and `Op::Construct` steps over literals for every other element.
- [compute::kernel::Sym::field.1] `Sym::field()` adds an `Op::Field` step with `U` as the type of its output.
- [compute::kernel::Builder.1] `Builder::construct()`, `Builder::intrinsic()`, `Builder::intrinsic_pair()` and `Sym::field()` panic when the layouts do not fit the operator.
- [compute::kernel::Builder::branch.1] `Builder::branch()` calls `then` and `otherwise` once each and adds an `Op::If` step whose functions hold the steps each of them added.
- [compute::kernel::Builder::repeat.1] `Builder::repeat()` calls `body` once, with symbolic values for the iteration number and the carried value, and adds an `Op::Loop` step whose function holds the steps `body` added and returns `true`.
- [compute::kernel::Builder.2] A value that `then`, `otherwise` or `body` uses but did not add becomes an input of the step and a parameter of its function.
- [compute::kernel::Sym::value.1] `Sym::value()` returns the value the symbolic value stands for.
- [compute::kernel::Sym::value.2] The value that `Sym::value()` returns is numbered in the function the symbolic value was added to, which is not the innermost function when the symbolic value comes from outside a call of `then`, `otherwise` or `body`.
- [compute::kernel::Sym::builder.1] `Sym::builder()` returns the builder the symbolic value belongs to.
- [compute::kernel::Builder.3] Every step a `Builder` adds has the region `Function::ROOT`.
- [compute::kernel::Sym.1] A method or operator panics when its symbolic values belong to different builders.
- [compute::kernel::Sym.2] A method or operator panics when it uses a symbolic value that was added by a call of `then`, `otherwise` or `body` that has returned.
- [compute::kernel::SymOption::new.1] `SymOption::new()` returns the checked value of the two symbolic values.
- [compute::kernel::SymOption::is_some.1] `SymOption::is_some()` returns the symbolic `bool`.
- [compute::kernel::SymOption::is_none.1] `SymOption::is_none()` adds a `UnaryOp::Not` step for the symbolic `bool` and returns its output.
- [compute::kernel::SymOption::unwrap_or.1] `SymOption::unwrap_or()` adds an `Op::Select` step: the value when the `bool` is true, `fallback` otherwise.
- [compute::kernel::SymOption::unchecked.1] `SymOption::unchecked()` returns the value and adds no step.
- [compute::kernel::Operand::sym.1] `Operand::sym()` returns a symbolic value as it is, and turns a host value into a constant with `Builder::constant()`.
- [compute::kernel::Builder::finish.1] `Builder::finish()` returns the function with the given name, the parameters and steps added so far, and `result` as its only result.
- [compute::kernel::Kernel::call.1] `Kernel::call()` computes the kernel for one element on the host.
- [compute::kernel::Kernel::build.1] `Kernel::build()` adds the steps of the kernel to `builder` and returns its result, with `input` as the element.
- [compute::kernel::Kernel::NAME.1] `Kernel::NAME` is the name of the kernel.

### The mirror of `num`

The mirror is kept in two hand-written lists that have to change together with `num`: the tables in `mirror.rs`, one row per method, and the variants of `ir::Intrinsic`, one per method name. A method that is added to, removed from or renamed in `num` needs the same change in both lists, and a new type in `num` needs a layout, an `Element` implementation and its own tables. The last two statements of this section are what tests check to catch a list that was forgotten.

- [compute::kernel::Sym.3] A symbolic value of a type has a method for each method that `num` has on that type, with the same name, unless a statement below excludes it.
- [compute::kernel::Sym.4] A mirror method takes `self` and one operand per argument of the `num` method, and returns a symbolic value of the return type of the `num` method, or a pair of symbolic values when the `num` method returns a pair.
- [compute::kernel::Sym.5] A mirror method adds one `Op::Intrinsic` step with the intrinsic of its name, with `self` and the arguments in order as inputs, and adds nothing else except the constants of its host operands.
- [compute::kernel::Sym.6] An associated function of `num` that returns `Self` and takes at least one argument is an associated function of the symbolic value of that type: its first argument is a symbolic value, the others are operands, and it adds one `Op::Intrinsic` step. `Vector::select()` is one of these.
- [compute::kernel::Sym.7] A symbolic value has each operator that `num` or Rust has for its type, with a symbolic value or a host value as right operand; the operator adds one `Op::Binary` or `Op::Unary` step.
- [compute::kernel::Sym.8] `+`, `-`, `*`, `/` and `%` also exist with a host scalar as left operand and a symbolic scalar of the same type as right operand.
- [compute::Bits.1] `bool`, `u8`, `u16`, `u32`, `u64`, `i8`, `i16`, `i32` and `i64` implement `Bits`.
- [compute::kernel::Sym.9] `&`, `|`, `^` and `!` exist for symbolic values of the types that implement `Bits`.
- [compute::kernel::Sym.10] `<<` and `>>` exist for symbolic integers, with a `u32` operand.
- [compute::kernel::Sym.11] `equals()`, `differs()`, `less()`, `less_or_equal()`, `greater()` and `greater_or_equal()` of a symbolic scalar add a step with `BinaryOp::Eq`, `Ne`, `Lt`, `Le`, `Gt` and `Ge`; `and()` and `or()` of a symbolic `bool` add a step with `BinaryOp::And` and `BinaryOp::Or`.
- [compute::kernel::Sym.12] A symbolic vector, matrix, quaternion or complex number has a method with the name of each of its fields, which adds an `Op::Field` step for that field.
- [compute::kernel::Sym.13] `column()` of a symbolic matrix adds an `Op::Field` step for column `n`.
- [compute::kernel::Sym.14] `row()` of a symbolic matrix adds an `Op::Intrinsic` step with `Intrinsic::Row` and `n` as a literal.
- [compute::kernel::Sym.15] `column()` and `row()` of a symbolic matrix panic when `n` is not less than the dimension.
- [compute::kernel::Sym.16] A mirror method of a `num` method that returns an `Option` (`checked_add()`, `checked_sub()`, `checked_mul()`, `checked_div()`, `checked_rem()`, `try_normalize()`, `Matrix::inverse()`) returns a checked value and adds one `Op::Intrinsic` step with two outputs.
- [compute::kernel::Sym.17] The mirror excludes the methods of `num` that take a closure (`from_fn()`, `map()`, `zip()`, `fold()`, `compare()`), `Float::total_cmp()`, the assignment operators, indexing with `[]`, and `From<T>` of `Complex`.
- [compute::kernel::Sym.18] Every method and operator of the mirror adds its step through `Builder::step()` or `Builder::step_pair()`, with the places of its operands, so that an operand from outside a call of `then`, `otherwise` or `body` is captured.
- [compute::kernel::Sym.19] `mirror.rs` uses no private item of `kernel.rs` other than `Builder::step()`, `Builder::step_pair()` and `Sym::place()`.
- [compute::kernel::Kernel.1] A kernel whose host function and whose `build()` contain the same expression over `num` types computes the same values in the reference executor as on the host.
- [compute::ir::Intrinsic.1] For every `Intrinsic` there is at least one mirror method or associated function with the name `Intrinsic::name()`, and every mirror method or associated function that adds an `Op::Intrinsic` step has an `Intrinsic` of its name.

### Graphs and buffers

- [compute::Graph::new.1] `Graph::new()` returns an empty graph with its own empty store.
- [compute::Graph::with_store.1] `Graph::with_store()` returns an empty graph that uses `store`.
- [compute::Graph::store.1] `Graph::store()` returns the store of the graph.
- [compute::Graph.1] A clone of a `Graph` refers to the same graph.
- [compute::Graph::same.1] `Graph::same()` returns whether two values refer to the same graph.
- [compute::Handle::graph.1] `Handle::graph()` returns the graph the handle refers to.
- [compute::Graph::size.1] `Graph::size()` adds a size with the given name and range and returns `Dim::Size` for it.
- [compute::Graph::size.2] Sizes are numbered from 0 in the order they are added.
- [compute::Graph::size.3] `Graph::size()` panics when `min` is greater than `max`.
- [compute::Graph::size_info.1] `Graph::size_info()` returns a copy of the size, or `None` when the graph has no such size.
- [compute::Graph::input.1] `Graph::input()` adds a parameter of type `Type::Tensor(T::LAYOUT, shape)` and returns its buffer.
- [compute::Graph::constant.1] `Graph::constant()` puts the bytes of `data`, each element written with `Element::write()` in order, into the store, adds an `Op::Constant` step with their digest and the fixed shape, and returns its buffer.
- [compute::Graph::constant.2] `Graph::constant()` returns `Error::DataLength` when `data.len()` is not the product of `shape`.
- [compute::Buffer::value.1] `Buffer::value()` returns the value the buffer stands for.
- [compute::Buffer::shape.1] `Buffer::shape()` returns the shape of the buffer.
- [compute::Buffer::map.1] `Buffer::map()` builds the function of `kernel` with one parameter of type `K::In` and the name `K::NAME`, adds an `Op::Map` step that owns it, and returns the buffer of its output.
- [compute::Buffer::conv.1] `Buffer::conv()` adds an `Op::Conv` step with `self` and `weights` as inputs and returns the buffer of its output.
- [compute::Buffer::conv.2] `Buffer::conv()` returns `Error::ForeignBuffer` when `weights` belongs to another graph.
- [compute::Buffer::conv.3] `Buffer::conv()` returns `Error::ShapeMismatch` when the rank of `weights`, the length of `stride` or the length of `padding` differs from the rank of `self`, or when `Dim::bounds()` of a dimension of the result is `None` or has a smallest value of 0.
- [compute::Buffer::conv.4] The result of `Buffer::conv()` has the dimension `(n + 2 * p - k) / s + 1` in each direction, with `n` the dimension of `self`, `k` the dimension of `weights`, `p` the padding and `s` the stride in that direction.
- [compute::Graph::branch.1] `Graph::branch()` calls `then` and `otherwise` once each and adds an `Op::If` step whose functions hold the steps each of them added.
- [compute::Graph::branch.2] `Graph::branch()` returns `Error::ShapeMismatch` when `condition` does not have rank 0 or when `Shape::same()` does not hold for the two results.
- [compute::Graph::repeat.1] `Graph::repeat()` calls `body` once, with buffers for the iteration number and the carried tensor, and adds an `Op::Loop` step whose function holds the steps `body` added and returns `true`.
- [compute::Graph::repeat.2] `Graph::repeat()` returns `Error::ShapeMismatch` when `count` does not have rank 0 or when `Shape::same()` does not hold for `initial` and the result of `body`.
- [compute::Graph.2] A value that `then`, `otherwise` or `body` uses but did not add becomes an input of the step and a parameter of its function.
- [compute::Graph::branch.3] `Graph::branch()` and `Graph::repeat()` return `Error::ForeignBuffer` when a buffer involved belongs to another graph.
- [compute::Graph.3] A method of `Graph` or `Buffer` panics when it uses a buffer that was added by a call of `then`, `otherwise` or `body` that has returned.
- [compute::Graph::finish.1] `Graph::finish()` returns the function with the given name, the parameters, steps, regions and sizes added so far, and `results` as its results.
- [compute::Graph::digest.1] `Graph::digest()` returns the digest of the function that `Graph::finish()` would return with every value that no step uses as a result.

### Regions

- [compute::Graph::region.1] `Graph::region()` adds a region with the given name and licence, whose parent is the region that was current, calls `build` once and returns its result.
- [compute::Graph::region.2] A step belongs to the region that is current when the step is added; in a new graph `Function::ROOT` is current.
- [compute::Graph::region.3] While `build` runs, the new region is current; afterwards the region that was current before is current again.
- [compute::Graph::region_info.1] `Graph::region_info()` returns a copy of the region, or `None` when the graph has no such region.
- [compute::Graph::region.4] Regions are numbered from 0 in the order they are added, with `Function::ROOT` as number 0.
- [compute::ir::Licence.1] The licence of a region applies to the steps that belong to it, including the functions those steps own, and not to the steps of regions nested in it.
- [compute::ir::Licence::Exact.1] `Licence::Exact` allows no difference from the reference executor.
- [compute::ir::Licence::Reorderable.1] `Licence::Reorderable` allows floating-point sums and products to be evaluated in another order.
- [compute::ir::Licence::Quant.1] `Licence::Quant` allows what `Licence::Reorderable` allows, and allows values to be stored and computed with fewer bits, calibrated with the data that `calibration` names.

### Reference executor

- [compute::cpu::Reference::new.1] `Reference::new()` returns an executor for the graph, with no size set and no input fed.
- [compute::cpu::Reference::size.1] `Reference::size()` sets the value of a size.
- [compute::cpu::Reference::size.2] `Reference::size()` returns `Error::MissingSize` when the graph has no such size and `Error::SizeOutOfRange` when the value is outside the range of the size.
- [compute::cpu::Reference::feed.1] `Reference::feed()` sets the data of a parameter of the graph.
- [compute::cpu::Reference::feed.2] `Reference::feed()` returns `Error::NotInput` when the buffer is not a parameter, `Error::ForeignBuffer` when it belongs to another graph, `Error::MissingSize` when its shape uses a size that is not set, and `Error::DataLength` when `data.len()` is not the count of its shape.
- [compute::cpu::Reference::shape.1] `Reference::shape()` returns the value of each dimension of the buffer, or `Error::MissingSize` when its shape uses a size that is not set.
- [compute::cpu::Reference::read.1] `Reference::read()` computes and returns the elements of the buffer in row-major order.
- [compute::cpu::Reference::read.2] `Reference::read()` returns `Error::MissingFeed` when the buffer depends on a parameter that was not fed, `Error::MissingConstant` when it depends on a constant whose bytes are not in the store, `Error::MissingSize` when it depends on a size that is not set, and `Error::ForeignBuffer` when it belongs to another graph.
- [compute::cpu::Reference.1] The reference executor ignores licences.
- [compute::cpu::Reference.2] The reference executor evaluates the function of a kernel and does not call `Kernel::call()`.
- [compute::cpu::Reference.3] A step with a `BinaryOp` or `UnaryOp` has the value of the Rust operator of the same name on the primitive type of its operands.
- [compute::cpu::Reference.6] A step with a `BinaryOp` or `UnaryOp` whose operands are not all scalars has the value of the operator of the same name that `num` defines for the types of its operands.
- [compute::cpu::Reference.4] For `Op::Conv`, the element of the result at position `o` is the sum, over every position `w` of the weights in row-major order and starting from `ZERO`, of the element of the input at `o * s - p + w` times the element of the weights at `w`, computed per direction.
- [compute::cpu::Reference.5] For `Op::Conv`, a position outside the input contributes `ZERO`.

### Internals

These items are private. They are described so that the parts that share them agree.

- [compute::record::Recorder.1] `Recorder` is what `kernel::Builder` and `Graph` record into; each of them owns one.
- [compute::record::Recorder.2] A `Recorder` holds a stack of scopes, one per function that is being recorded; the outermost scope is always there.
- [compute::record::Recorder::param.1] `Recorder::param()` adds a parameter to the innermost scope and `Recorder::step()` a step, with the current region; both return the places of the new values.
- [compute::record::Place.1] A `Place` is a value together with the serial number of the scope it was added to. Serial numbers count from 0 in the order scopes are opened and are never used twice.
- [compute::record::Recorder::resolve.1] `Recorder::resolve()` returns the value a place has in the innermost scope: the value itself when the place belongs to that scope, and otherwise a parameter that is added to every scope between the scope of the place and the innermost one, once per place and scope.
- [compute::record::Recorder::resolve.2] `Recorder::resolve()` panics when the scope of the place is not on the stack.
- [compute::record::Recorder::step.1] `Recorder::step()` resolves its inputs.
- [compute::record::Recorder::open.1] `Recorder::open()` pushes a new scope, and `Recorder::close()` pops it and returns its function, with `results` resolved, together with the places in the scope below that its captured parameters stand for, in the order of those parameters.
- [compute::record::Recorder.3] The parameters that `Recorder::param()` adds to a scope come before the parameters that captures add.
- [compute::record::Recorder::finish.1] `Recorder::finish()` returns the function of the outermost scope with the regions and sizes, and panics when another scope is open.
- [compute::record::Recorder::add_region.1] `Recorder::add_region()` and `Recorder::add_size()` add to the tables of the outermost function and return the number of the new entry.
- [compute::record::Recorder::set_region.1] `Recorder::set_region()` makes a region current and returns the one that was.
- [compute::record::Recorder::regions.1] `Recorder::regions()` and `Recorder::sizes()` return the tables of the outermost function.
- [compute::record::Recorder::value_type.1] `Recorder::value_type()` returns the type of the value of a place, and panics when the scope of the place is not on the stack.
- [compute::kernel::Builder::step.1] `Builder::step()` adds a step with the given operator to the recorder of the builder, with `inputs` as the places of its inputs and one output of type `Type::Element(T::LAYOUT)`, and returns the symbolic value of that output.
- [compute::kernel::Builder::step_pair.1] `Builder::step_pair()` adds a step in the same way with two outputs, of the types `Type::Element(A::LAYOUT)` and `Type::Element(B::LAYOUT)`, and returns their symbolic values.
- [compute::kernel::Sym::place.1] `Sym::place()` returns the place of the symbolic value.
- [compute::eval::Value.1] `eval::Value` holds an element as the bytes `Element::write()` writes, and a tensor as those bytes for each element in row-major order with the value of each dimension.
- [compute::eval::needed.1] `eval::needed()` returns, for each step of the function, whether a wanted value is an output of it or of a step that uses its outputs, directly or through other steps.
- [compute::eval::eval.1] `eval::eval()` evaluates the needed steps in order and returns the wanted values.
- [compute::eval::eval.2] `eval::eval()` returns `Error::MissingFeed` with the number of the parameter when a needed step or a wanted value uses a parameter whose argument is `None`.
- [compute::eval::eval_step.1] `eval::eval_step()` evaluates one step; for `Op::Map`, `Op::If` and `Op::Loop` it calls `eval::eval()` for the functions the step owns.
- [compute::eval.1] `eval::unary()`, `eval::binary()` and `eval::intrinsic()` ask `eval_scalar`, `eval_vector`, `eval_matrix`, `eval_quat` and `eval_complex` in that order and return the first result that is not `None`; they panic when every one returns `None`.
- [compute::eval.2] The function of each of these five modules returns `None` when the operator or intrinsic does not exist for the layouts given, where the layout of the first input decides for a method and the layout of the first output for an associated function.
- [compute::eval.3] Each of these five modules computes by reading the inputs with `Element::read()`, calling the operator or method of `num`, and writing the result with `Element::write()`.
- [compute::cpu::Reference::read.3] `Reference::read()` evaluates the function of the graph anew on each call.

## External Dependencies

- `num`: the scalar traits and the vector, matrix, quaternion and complex number types.
- `compute_macros`: the macros this crate re-exports.

## Open Questions

- Whether the two lists of the mirror should become one, generated by a macro or a tool, is undecided. They are separate now so that the skeleton stays readable.
- A checked value cannot be stored in a buffer or a struct, passed to another kernel or matched with a pattern; `Option` is deliberately not a type of the IR.
- `num` does not state how `Matrix::inverse()` computes the inverse. The value of `Intrinsic::Inverse` for a matrix without an inverse is stated here as a formula; for exact results `num` has to state the same formula for a matrix that has one.
- A backend may only use the matrix inverse of the device where the licence allows a difference from the reference executor.
- The methods of `num` that take a closure could exist on symbolic values by calling the closure once while the function is built. Integers have no `min()` and `max()` in `num`, so they have none in the mirror either.
- The constants of `num` (`Vec3::X`, `Mat4x4::IDENTITY`, `Float::PI`) are host values. They work as operands, but not as the receiver of a method or the left operand of an operator, except for scalars on the left of an arithmetic operator.
- A vector or matrix cannot be indexed by a symbolic value.
- `Builder::construct()`, `Builder::intrinsic()` and `Builder::intrinsic_pair()` take a `ValueId`, which says nothing about the function it belongs to, so they cannot capture a value from outside a call of `then`, `otherwise` or `body`; only the methods that take symbolic values can. Whether these three should take symbolic values instead is undecided.
- `Kernel` has one element as input and one as output, while the IR allows any number. Tuples as elements, coordinates, neighbourhoods (stencils) and tensors bound to a kernel as read-only resources through `&self` are not described.
- `Graph::branch()` and `Graph::repeat()` return and carry one buffer, while `Op::If` and `Op::Loop` allow any number of values. They need a form for tuples of handles. `repeat()` also has no way to stop early, although `Op::Loop` has.
- Sizes are only declared. A step whose output size depends on data (filtering, non-maximum suppression, values collected per iteration of a loop) needs to define a size with an upper bound; no operator does that yet.
- When two shapes have to be the same and `Shape::same()` cannot show it, building fails. There is no way yet to assert it and have it checked when the function runs.
- `Function::check()` does not check types: that the inputs of each step have the layouts and shapes its operator requires.
- `Kernel::call()` and the function must agree, but only the planned `#[kernel]` macro can guarantee that; for a hand-written `Kernel` nothing checks it.
- Integer overflow and division by zero in a kernel: the Rust operators panic depending on the build profile, and device code cannot.
- `Op::Conv` has no channels, groups or dilation, and only zero padding. Borders should become one concept shared with stencils.
- A tensor of vectors and a tensor of scalars with one more dimension hold the same bytes. An operator that converts between them without copying is needed to join image and model code.
- The digest is the key of the plan cache. Whether small constants and the ranges of sizes are part of it, or passed as data so that they do not force a new plan, is undecided.
- `Licence` may need a level between `Exact` and `Reorderable` that bounds the floating-point difference, as the default for image work.
- `Graph` and `Store` are single-threaded (`Rc`). Pipelines on several threads will need otherwise.
- `Store` keeps blobs in memory. Weights of many gigabytes need memory-mapped files and a lock file of digests.
- `Element::write()` defines one host byte format. The encoding a backend uses for the same element (alignment rules, quantized forms, half precision) is not described. `f16` as an element waits for Rust to support it.
