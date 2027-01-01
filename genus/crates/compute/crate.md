# Compute Crate

## Purpose

One way to describe computation over arrays of values, so that graphics shaders, simulations, image and video processing, and model inference and training can share data and run on whatever hardware is present. A program builds a function in one IR; the function is then planned onto backends and run. This crate holds that IR, the two ways to build it from Rust, the store for large constants such as model weights, and a reference executor on the CPU that defines what every function means.

The IR has one type system for scalars, vectors, matrices, structs and tensors. An operation is recorded at the level its author wrote it: a convolution stays a convolution and a dot product stays a dot product. Each operation has a definition one level down (a tensor operation in terms of elements, a vector operation in terms of scalars as `num` states it), and breaking an operation down is something a backend asks for, never something that happens while the function is built.

This version covers the IR and the reference executor. Backends, placement, plans and their cache, baking, pipelines with clocks and state, rates, bindings and fences are designed but not yet described here.

The macros `#[kernel]`, `#[region]` and `#[derive(Element)]` live in `compute_macros` and are re-exported from this crate.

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

- `bool`, `u8`, `u16`, `u32`, `u64`, `i8`, `i16`, `i32`, `i64`, `f32` and `f64` implement `Element` and `ScalarElement`.
- `Vec2<T>`, `Vec3<T>`, `Vec4<T>`, `Mat2x2<T>`, `Mat3x3<T>`, `Mat4x4<T>`, `Quat<T>` and `Complex<T>` of `num` implement `Element` for every `T` that implements `ScalarElement`.
- The layout of a vector is `Layout::Vector` and of a matrix `Layout::Matrix`, with the kind of the component and the dimension; the layout of `Quat<T>` is `Layout::Quaternion` and of `Complex<T>` is `Layout::Complex`, with the kind of the component.
- `Element` can be implemented by types outside this crate.
- `Layout::size()` returns the number of bytes `Element::write()` writes: the size of the scalar, the size of the component times the number of components of a vector, the size of the component times the square of the dimension of a matrix, four times the size of the component of a quaternion, twice the size of the component of a complex number, and the `size` of a struct.
- `ScalarKind::size()` returns 1 for `Bool`, `U8` and `I8`, 2 for `U16` and `I16`, 4 for `U32`, `I32` and `F32`, and 8 for `U64`, `I64` and `F64`.
- `Element::write()` writes the value to the first `LAYOUT.size()` bytes of `bytes`: a `bool` as 0 or 1, another scalar in little-endian order, a vector as its components in order, a matrix as its columns in order, a quaternion as `x`, `y`, `z` and `w`, and a complex number as `re` and `im`.
- `Element::read()` returns the value that `Element::write()` wrote to `bytes`.
- `Element::write()` and `Element::read()` panic when `bytes` is shorter than `LAYOUT.size()`.

### Dimensions and shapes

- `Dim::from()` returns `Dim::Fixed` with the value.
- The operators `+`, `-`, `*` and `/` on dimensions return `Dim::Add`, `Dim::Sub`, `Dim::Mul` and `Dim::Div` of the operands; `/` stands for division that rounds down.
- `Dim::value()` returns the value of the dimension with each size replaced by what `sizes` returns for it.
- `Dim::value()` returns `None` when `sizes` returns `None` for a size the dimension uses, when a subtraction would go below zero, or when a division is by zero.
- `Dim::bounds()` returns the smallest and largest value of the dimension by interval arithmetic over the `min` and `max` of each size, where `sizes[i]` describes `SizeId(i)`.
- `Dim::bounds()` returns `None` when the dimension uses a size that `sizes` does not have, when a subtraction can go below zero, or when a divisor can be zero.
- `Dim::same()` returns `true` only when the two dimensions have the same value for every value of the sizes.
- `Dim::same()` returns `true` for two dimensions that differ only in the order or grouping of the operands of `+` and `*`, or in fixed numbers that are already added or multiplied together.
- `Shape::fixed()` returns the shape with one `Dim::Fixed` per entry.
- `Shape::rank()` returns the number of dimensions.
- `Shape::count()` returns the product of the dimensions, which is `Dim::Fixed(1)` for rank 0.
- `Shape::same()` returns whether the shapes have the same rank and `Dim::same()` holds for each pair of dimensions.
- `Shape::value()` returns the value of each dimension, or `None` when `Dim::value()` returns `None` for one of them.

### Store

- `Digest::of()` returns the digest of `bytes`.
- `Store::put()` stores a copy of `bytes` and returns its digest.
- `Store::put()` of bytes that are already stored changes nothing and returns the same digest.
- `Store::get()` returns the bytes with that digest, or `None` when they are not stored.
- `Store::contains()` returns whether bytes with that digest are stored.
- A clone of a `Store` refers to the same blobs.

### The IR

- `Function::value_count()` returns the number of parameters plus the number of outputs of all steps.
- `Function::value_type()` returns the type of the value, or `None` when the function has no such value.
- `Function::check()` returns `Error::Malformed` with the index of the first step that has an input that is not a parameter or an output of an earlier step, that names a region the function does not have, or that has another number of inputs, outputs or functions than its operator takes.
- `Function::check()` returns `Error::Malformed` with the number of steps as index when a result is not a value of the function.
- `Function::check()` checks the functions that steps own in the same way.
- `Function::digest()` returns the same digest for two functions that are equal, and the name of the function is not part of it.
- `Function::ROOT` is the region every function has: the name `root`, the licence `Licence::Exact` and no parent.
- `Op::Literal` takes no input and has one element output with the given value.
- `Op::Unary` takes one element and `Op::Binary` two, and each has one element output.
- The types an `Op::Unary` or `Op::Binary` step takes and returns are those for which `num` or Rust defines the operator of the same name: two elements of the same type, a vector, matrix, quaternion or complex number with its scalar, a matrix with its vector, and a quaternion with a `Vec3`.
- `BinaryOp::Eq`, `Ne`, `Lt`, `Le`, `Gt` and `Ge` take two scalars of the same type and have a `bool` output; `BinaryOp::And` and `BinaryOp::Or` take two `bool` values.
- `BinaryOp::BitAnd`, `BitOr` and `BitXor` take two integers of the same type or two `bool` values; `BinaryOp::Shl` and `BinaryOp::Shr` take an integer and a `u32`; `UnaryOp::Not` takes an integer or a `bool`.
- `Op::Select` takes a `bool` and two elements of the same type and has one output: the second input when the first is true, the third otherwise.
- `Op::Field` takes one element and has one output: the field, component or column with that index.
- `Op::Construct` takes the fields, components or columns of an element in order and has that element as output.
- `Intrinsic::name()` returns the name of the variant in snake case, with a digit kept next to the letters before it: `ClampGl` gives `clamp_gl`, `Atan2` gives `atan2`, `ExpM1` gives `exp_m1`, `Ln1p` gives `ln_1p`, `FromMat3x3` gives `from_mat3x3`.
- `Op::Intrinsic` takes elements; its outputs are what the method or associated function of `num` with the name `Intrinsic::name()` returns for those inputs, on the type of the first input for a method and on the type of the first output for an associated function.
- An `Op::Intrinsic` step has one output, or two when the `num` method returns a pair or an `Option`.
- For a `num` method that returns an `Option`, the first output is a `bool` that is true when the method returns `Some`, and the second output is the value.
- The value is what the method returns in `Some` when the `bool` is true.
- When the `bool` is false, the value of `Intrinsic::TryNormalize` is what `normalize()` returns; of `Intrinsic::CheckedAdd`, `CheckedSub` and `CheckedMul` what `wrapping_add()`, `wrapping_sub()` and `wrapping_mul()` return; of `Intrinsic::CheckedDiv` and `CheckedRem` zero; and of `Intrinsic::Inverse` on a matrix the transpose of the matrix of cofactors with each component divided by the determinant.
- `Intrinsic::Row` takes a matrix and a `u32` literal and stands for `Matrix::row()`.
- `Op::Constant` takes no input and has one tensor output whose elements are the bytes with that digest in the store, read with `Element::read()` in order.
- `Op::Map` takes one or more tensors of the same shape and owns one kernel with one element parameter per input; it has one tensor output of that shape per result of the kernel.
- `Op::Conv` takes a tensor and a tensor of weights and has one tensor output.
- `Op::If` takes a `bool` followed by any number of values, and owns two functions whose parameters are those values and whose results have the same types; its outputs are the results of the first function when the `bool` is true and of the second otherwise.
- `Op::Loop` takes a `u32` count followed by any number of carried values, and owns one function whose parameters are a `u32` iteration number and the carried values, and whose results are a `bool` and the carried values.
- `Op::Loop` runs its function with the iteration numbers 0, 1 and so on, each time with the carried values the previous run returned, until the count is reached or a run returns `false`; its outputs are the carried values after the last run, and the inputs when the count is 0.
- `Op::If` and `Op::Loop` work on elements and on tensors alike.

### Kernels

- `Builder::new()` returns a builder for an empty function.
- `Builder::param()` adds a parameter of type `Type::Element(T::LAYOUT)` and returns a symbolic value for it.
- `Builder::literal()` adds an `Op::Literal` step.
- `Builder::select()` adds an `Op::Select` step.
- `Builder::construct()` adds an `Op::Construct` step with `fields` as inputs and `T` as the type of its output.
- `Builder::intrinsic()` adds an `Op::Intrinsic` step with `inputs` and `T` as the type of its output.
- `Builder::intrinsic_pair()` adds an `Op::Intrinsic` step with `inputs` and two outputs of the types `A` and `B`.
- `Builder::constant()` adds steps whose value is the host value: an `Op::Literal` step for a scalar, and `Op::Construct` steps over literals for every other element.
- `Sym::field()` adds an `Op::Field` step with `U` as the type of its output.
- `Builder::construct()`, `Builder::intrinsic()`, `Builder::intrinsic_pair()` and `Sym::field()` panic when the layouts do not fit the operator.
- `Builder::branch()` calls `then` and `otherwise` once each and adds an `Op::If` step whose functions hold the steps each of them added.
- `Builder::repeat()` calls `body` once, with symbolic values for the iteration number and the carried value, and adds an `Op::Loop` step whose function holds the steps `body` added and returns `true`.
- A value that `then`, `otherwise` or `body` uses but did not add becomes an input of the step and a parameter of its function.
- `Sym::value()` returns the value the symbolic value stands for, and `Sym::builder()` the builder it belongs to.
- `SymOption::new()` returns the checked value of the two symbolic values.
- `SymOption::is_some()` returns the symbolic `bool`, and `SymOption::is_none()` adds a `UnaryOp::Not` step for it.
- `SymOption::unwrap_or()` adds an `Op::Select` step: the value when the `bool` is true, `fallback` otherwise.
- `SymOption::unchecked()` returns the value and adds no step.
- `Operand::sym()` returns a symbolic value as it is, and turns a host value into a constant with `Builder::constant()`.
- `Builder::finish()` returns the function with the given name, the parameters and steps added so far, and `result` as its only result.
- `Kernel::call()` computes the kernel for one element on the host.
- `Kernel::build()` adds the steps of the kernel to `builder` and returns its result, with `input` as the element.

### The mirror of `num`

The mirror is kept in two hand-written lists that have to change together with `num`: the tables in `mirror.rs`, one row per method, and the variants of `ir::Intrinsic`, one per method name. A method that is added to, removed from or renamed in `num` needs the same change in both lists, and a new type in `num` needs a layout, an `Element` implementation and its own tables. The last two statements of this section are what tests check to catch a list that was forgotten.

- A symbolic value of a type has a method for each method that `num` has on that type, with the same name, unless a statement below excludes it.
- A mirror method takes `self` and one operand per argument of the `num` method, and returns a symbolic value of the return type of the `num` method, or a pair of symbolic values when the `num` method returns a pair.
- A mirror method adds one `Op::Intrinsic` step with the intrinsic of its name, with `self` and the arguments in order as inputs, and adds nothing else except the constants of its host operands.
- An associated function of `num` that returns `Self` and takes at least one argument is an associated function of the symbolic value of that type: its first argument is a symbolic value, the others are operands, and it adds one `Op::Intrinsic` step. `Vector::select()` is one of these.
- A symbolic value has each operator that `num` or Rust has for its type, with a symbolic value or a host value as right operand; the operator adds one `Op::Binary` or `Op::Unary` step.
- `+`, `-`, `*`, `/` and `%` also exist with a host scalar as left operand and a symbolic scalar of the same type as right operand.
- `&`, `|`, `^` and `!` exist for the types that implement `Bits`: `bool` and the integers. `<<` and `>>` exist for the integers, with a `u32` operand.
- `equals()`, `differs()`, `less()`, `less_or_equal()`, `greater()` and `greater_or_equal()` of a symbolic scalar add a step with `BinaryOp::Eq`, `Ne`, `Lt`, `Le`, `Gt` and `Ge`; `and()` and `or()` of a symbolic `bool` add a step with `BinaryOp::And` and `BinaryOp::Or`.
- A symbolic vector, matrix, quaternion or complex number has a method with the name of each of its fields, which adds an `Op::Field` step for that field.
- `column()` of a symbolic matrix adds an `Op::Field` step for column `n`, and `row()` adds an `Op::Intrinsic` step with `Intrinsic::Row` and `n` as a literal. Both panic when `n` is not less than the dimension.
- A mirror method of a `num` method that returns an `Option` (`checked_add()`, `checked_sub()`, `checked_mul()`, `checked_div()`, `checked_rem()`, `try_normalize()`, `Matrix::inverse()`) returns a checked value and adds one `Op::Intrinsic` step with two outputs.
- The mirror excludes the methods of `num` that take a closure (`from_fn()`, `map()`, `zip()`, `fold()`, `compare()`), `Float::total_cmp()`, the assignment operators, indexing with `[]`, and `From<T>` of `Complex`.
- A kernel whose host function and whose `build()` contain the same expression over `num` types computes the same values in the reference executor as on the host.
- For every `Intrinsic` there is at least one mirror method or associated function with the name `Intrinsic::name()`, and every mirror method or associated function that adds an `Op::Intrinsic` step has an `Intrinsic` of its name.

### Graphs and buffers

- `Graph::new()` returns an empty graph with its own empty store.
- `Graph::with_store()` returns an empty graph that uses `store`.
- `Graph::store()` returns the store of the graph.
- A clone of a `Graph` refers to the same graph, and `Graph::same()` returns whether two values refer to the same graph.
- `Graph::size()` adds a size with the given name and range and returns `Dim::Size` for it. Sizes are numbered from 0 in the order they are added.
- `Graph::size()` panics when `min` is greater than `max`.
- `Graph::size_info()` returns a copy of the size, or `None` when the graph has no such size.
- `Graph::input()` adds a parameter of type `Type::Tensor(T::LAYOUT, shape)` and returns its buffer.
- `Graph::constant()` puts the bytes of `data`, each element written with `Element::write()` in order, into the store, adds an `Op::Constant` step with their digest and the fixed shape, and returns its buffer.
- `Graph::constant()` returns `Error::DataLength` when `data.len()` is not the product of `shape`.
- `Buffer::value()` returns the value the buffer stands for, and `Buffer::shape()` its shape.
- `Buffer::map()` builds the function of `kernel` with one parameter of type `K::In` and the name `K::NAME`, adds an `Op::Map` step that owns it, and returns the buffer of its output.
- `Buffer::conv()` adds an `Op::Conv` step with `self` and `weights` as inputs and returns the buffer of its output.
- `Buffer::conv()` returns `Error::ForeignBuffer` when `weights` belongs to another graph.
- `Buffer::conv()` returns `Error::ShapeMismatch` when the rank of `weights`, the length of `stride` or the length of `padding` differs from the rank of `self`, or when `Dim::bounds()` of a dimension of the result is `None` or has a smallest value of 0.
- The result of `Buffer::conv()` has the dimension `(n + 2 * p - k) / s + 1` in each direction, with `n` the dimension of `self`, `k` the dimension of `weights`, `p` the padding and `s` the stride in that direction.
- `Graph::branch()` calls `then` and `otherwise` once each and adds an `Op::If` step whose functions hold the steps each of them added.
- `Graph::branch()` returns `Error::ShapeMismatch` when `condition` does not have rank 0 or when `Shape::same()` does not hold for the two results.
- `Graph::repeat()` calls `body` once, with buffers for the iteration number and the carried tensor, and adds an `Op::Loop` step whose function holds the steps `body` added and returns `true`.
- `Graph::repeat()` returns `Error::ShapeMismatch` when `count` does not have rank 0 or when `Shape::same()` does not hold for `initial` and the result of `body`.
- A value that `then`, `otherwise` or `body` uses but did not add becomes an input of the step and a parameter of its function.
- `Graph::branch()` and `Graph::repeat()` return `Error::ForeignBuffer` when a buffer involved belongs to another graph.
- `Graph::finish()` returns the function with the given name, the parameters, steps, regions and sizes added so far, and `results` as its results.
- `Graph::digest()` returns the digest of the function that `Graph::finish()` would return with every value that no step uses as a result.

### Regions

- `Graph::region()` adds a region with the given name and licence, whose parent is the region that was current, calls `build` once and returns its result.
- A step belongs to the region that is current when the step is added; in a new graph `Function::ROOT` is current.
- While `build` runs, the new region is current; afterwards the region that was current before is current again.
- `Graph::region_info()` returns a copy of the region, or `None` when the graph has no such region. Regions are numbered from 0 in the order they are added.
- The licence of a region applies to the steps that belong to it, including the functions those steps own, and not to the steps of regions nested in it.
- `Licence::Exact` allows no difference from the reference executor.
- `Licence::Reorderable` allows floating-point sums and products to be evaluated in another order.
- `Licence::Quant` allows what `Licence::Reorderable` allows, and allows values to be stored and computed with fewer bits, calibrated with the data that `calibration` names.

### Reference executor

- `Reference::new()` returns an executor for the graph, with no size set and no input fed.
- `Reference::size()` sets the value of a size.
- `Reference::size()` returns `Error::MissingSize` when the graph has no such size and `Error::SizeOutOfRange` when the value is outside the range of the size.
- `Reference::feed()` sets the data of a parameter of the graph.
- `Reference::feed()` returns `Error::NotInput` when the buffer is not a parameter, `Error::ForeignBuffer` when it belongs to another graph, `Error::MissingSize` when its shape uses a size that is not set, and `Error::DataLength` when `data.len()` is not the count of its shape.
- `Reference::shape()` returns the value of each dimension of the buffer, or `Error::MissingSize` when its shape uses a size that is not set.
- `Reference::read()` computes and returns the elements of the buffer in row-major order.
- `Reference::read()` returns `Error::MissingFeed` when the buffer depends on a parameter that was not fed, `Error::MissingConstant` when it depends on a constant whose bytes are not in the store, `Error::MissingSize` when it depends on a size that is not set, and `Error::ForeignBuffer` when it belongs to another graph.
- The reference executor ignores licences.
- The reference executor evaluates the function of a kernel and does not call `Kernel::call()`.
- A step with a `BinaryOp` or `UnaryOp` has the value of the Rust operator of the same name on the primitive type of its operands.
- For `Op::Conv`, the element of the result at position `o` is the sum, over every position `w` of the weights in row-major order and starting from `ZERO`, of the element of the input at `o * s - p + w` times the element of the weights at `w`, computed per direction.
- For `Op::Conv`, a position outside the input contributes `ZERO`.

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
- `Kernel` has one element as input and one as output, while the IR allows any number. Tuples as elements, coordinates, neighbourhoods (stencils) and tensors bound to a kernel as read-only resources through `&self` are not described.
- `Graph::branch()` and `Graph::repeat()` return and carry one buffer, while `Op::If` and `Op::Loop` allow any number of values. They need a form for tuples of handles. `repeat()` also has no way to stop early, although `Op::Loop` has.
- Sizes are only declared. A step whose output size depends on data (filtering, non-maximum suppression, values collected per iteration of a loop) needs to define a size with an upper bound; no operator does that yet.
- When two shapes have to be the same and `Shape::same()` cannot show it, building fails. There is no way yet to assert it and have it checked when the function runs.
- `Dim::same()` is only required to see through reordering and regrouping. How much more it should prove (division, subtraction that cancels) is undecided.
- `Function::check()` does not check types: that the inputs of each step have the layouts and shapes its operator requires.
- `Kernel::call()` and the function must agree, but only the macro can guarantee that; for a hand-written `Kernel` nothing checks it.
- Integer overflow and division by zero in a kernel: the Rust operators panic depending on the build profile, and device code cannot.
- `Op::Conv` has no channels, groups or dilation, and only zero padding. Borders should become one concept shared with stencils.
- A tensor of vectors and a tensor of scalars with one more dimension hold the same bytes. An operator that converts between them without copying is needed to join image and model code.
- The digest is the key of the plan cache. Whether small constants and the ranges of sizes are part of it, or passed as data so that they do not force a new plan, is undecided.
- `Licence` may need a level between `Exact` and `Reorderable` that bounds the floating-point difference, as the default for image work.
- `Graph` and `Store` are single-threaded (`Rc`). Pipelines on several threads will need otherwise.
- `Store` keeps blobs in memory. Weights of many gigabytes need memory-mapped files and a lock file of digests.
- `Element::write()` defines one host byte format. The encoding a backend uses for the same element (alignment rules, quantized forms, half precision) is not described. `f16` as an element waits for Rust to support it.
