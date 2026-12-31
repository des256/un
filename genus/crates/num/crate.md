# Num Crate

## Purpose

The numeric vocabulary of the library: traits that classify the primitive number types, and small fixed-size vector and matrix types built on them, with the operations that shader languages offer. Everything in this crate is a `Copy` value; nothing allocates.

Where Rust and GLSL disagree on what an operation means, this crate follows GLSL 4.60, so that code can be moved between shaders and Rust without changing results.

## Terms

- **primitive**: One of the Rust number types `u8`, `u16`, `u32`, `u64`, `usize`, `i8`, `i16`, `i32`, `i64`, `isize`, `f32` and `f64`.
- **component**: One of the scalars a vector is made of. Components are numbered from 0 in field order, so `x` is component 0 and `y` is component 1.
- **component-wise**: An operation on vectors is component-wise when component `i` of the result is computed from component `i` of each operand and from nothing else.
- **mask**: A vector with `bool` components that holds the outcome of a component-wise test.

## Features

### Primitives

- Every primitive implements `Scalar`.
- `i8`, `i16`, `i32`, `i64`, `isize`, `f32` and `f64` implement `Signed`.
- `u8`, `u16`, `u32`, `u64`, `usize`, `i8`, `i16`, `i32`, `i64` and `isize` implement `Integer`.
- `f32` and `f64` implement `Float`.
- `Float::Bits` is `u32` for `f32` and `u64` for `f64`.
- `Scalar`, `Signed`, `Integer` and `Float` can be implemented by types outside this crate.
- The operators that `Scalar`, `Signed` and `Integer` require are the primitive's own operators; this crate does not change what they do, including when they panic.
- Whether an integer operator, `abs()` or `pow()` panics on overflow depends on the build profile, as it does in Rust.
- Tests do not exercise integer overflow of an operator, `abs()` or `pow()`.

### `Scalar`

- `ZERO`, `ONE` and `TWO` are the values 0, 1 and 2.
- `MIN` and `MAX` are the smallest and largest finite values of the type.
- `min()` returns the smaller of the two values.
- `max()` returns the larger of the two values.
- For a float, when exactly one operand of `min()` or `max()` is NaN, the other operand is returned.
- `clamp()` returns `self.max(lo).min(hi)`.
- `clamp()` does not panic when `lo` is greater than `hi`.

### `Signed`

- `NEG_ONE` is the value -1.
- `abs()` returns the absolute value, with the behavior of the primitive's own `abs()`.
- `sign()` returns -1 for a value below zero, 0 for zero and 1 for a value above zero.
- For a float, `sign()` returns zero for both positive and negative zero.
- For a float, `sign()` returns NaN for NaN.
- `is_negative()` returns whether the value is less than `ZERO`.
- For a float, `copysign()` has the behavior of the primitive's own `copysign()`.
- For an integer, `copysign()` returns `-self.abs()` when `other` is less than zero and `self.abs()` otherwise.

### `Integer`

- `BITS` is the size of the type in bits.
- `count_ones()`, `leading_zeros()`, `trailing_zeros()`, `reverse_bits()`, `swap_bytes()`, `rotate_left()`, `rotate_right()`, `pow()`, `div_euclid()`, `rem_euclid()`, `ilog2()`, `isqrt()` and every method whose name starts with `checked_`, `wrapping_`, `saturating_` or `overflowing_` have the behavior of the primitive's own method of the same name, including when it panics.
- Where the primitive's own method takes or returns a `u32` count, the `Integer` method takes or returns the same value as a `usize`.
- `extract_bits()` returns bits `offset` up to but not including `offset + count` of `self`, moved to the least significant bits of the result.
- For a signed integer, `extract_bits()` fills the remaining bits of the result with copies of the most significant extracted bit.
- For an unsigned integer, `extract_bits()` fills the remaining bits of the result with zeros.
- `extract_bits()` returns zero when `count` is zero.
- `insert_bits()` returns `self` with bits `offset` up to but not including `offset + count` replaced by the `count` least significant bits of `other`.
- `insert_bits()` returns `self` when `count` is zero.
- `extract_bits()` and `insert_bits()` panic when `offset + count` is greater than `BITS`.

### `Float`

- `HALF` is the value 0.5.
- `EPSILON`, `MIN_POSITIVE`, `INFINITY`, `NEG_INFINITY`, `NAN`, `PI`, `TAU`, `E`, `SQRT_2`, `LN_2`, `LN_10`, `FRAC_PI_2`, `FRAC_1_PI` and `FRAC_1_SQRT_2` are the standard library's constants of the same name for the primitive.
- `is_nan()`, `is_infinite()`, `is_finite()`, `to_bits()`, `from_bits()`, `total_cmp()`, `floor()`, `ceil()`, `round()`, `trunc()`, `sqrt()`, `cbrt()`, `recip()`, `powf()`, `exp()`, `exp2()`, `exp_m1()`, `ln()`, `log2()`, `log10()`, `ln_1p()`, `sin()`, `cos()`, `tan()`, `asin()`, `acos()`, `atan()`, `atan2()`, `sin_cos()`, `sinh()`, `cosh()`, `tanh()`, `asinh()`, `acosh()`, `atanh()`, `to_radians()`, `to_degrees()`, `mul_add()` and `hypot()` have the behavior of the primitive's own method of the same name.
- Angles are in radians.
- The results of the transcendental methods (`sin()`, `exp()`, `ln()` and the like) are not required to be bit-identical on every platform.
- `round()` rounds a value halfway between two integers away from zero.
- `round_even()` rounds to the nearest integer, and a value halfway between two integers to the even one.
- `fract()` returns `self - self.floor()`.
- `modulo()` returns `self - other * (self / other).floor()`.
- `inverse_sqrt()` returns `1 / self.sqrt()`.
- `powi()` returns `self` raised to the integer power `n`.
- `mix()` returns `self * (1 - t) + other * t`.
- `mix()` does not restrict `t` to the range 0 to 1.
- `step()` returns 0 when `self` is less than `edge` and 1 otherwise.
- `smoothstep()` returns `t * t * (3 - 2 * t)`, where `t` is `((self - lo) / (hi - lo)).clamp(0, 1)`.
- `saturate()` returns `self.clamp(0, 1)`.

### `Vector`

- `DIM` is the number of components.
- `ZERO` is the vector whose components are all `Scalar::ZERO`.
- `Mask` is the mask with the same number of components.
- Indexing with `i` gives component `i`.
- Indexing panics when the index is not less than `DIM`.
- `+`, `-`, `*`, `/` and `%` between two vectors are component-wise and apply the scalar operator of the same name.
- `*`, `/` and `%` between a vector and a scalar apply the scalar operator to each component, with the scalar as the right operand.
- Each assigning operator leaves the left operand with the value the matching non-assigning operator returns.
- `from_fn()` returns the vector whose component `i` is `f(i)`.
- `from_fn()` calls `f` once for each component, in increasing component order.
- `map()` returns the vector whose component `i` is `f` applied to component `i` of `self`.
- `zip()` returns the vector whose component `i` is `f` applied to component `i` of `self` and component `i` of `other`.
- `fold()` starts with `init` and replaces it with `f` applied to it and each component in turn, in increasing component order, and returns the final value.
- `compare()` returns the mask whose component `i` is `f` applied to component `i` of `self` and component `i` of `other`.
- `select()` returns the vector whose component `i` is component `i` of `a` where component `i` of `mask` is `true`, and component `i` of `b` otherwise.
- `splat()` returns the vector whose components are all `n`.
- `dot()` returns the sum of the products of the matching components of `self` and `other`.
- `length_squared()` returns `self.dot(self)`.
- `distance_squared()` returns `(self - other).length_squared()`.
- `min_element()` and `max_element()` return the smallest and the largest component.
- `element_sum()` and `element_product()` return the sum and the product of the components.
- `eq_mask()`, `ne_mask()`, `lt_mask()`, `le_mask()`, `gt_mask()` and `ge_mask()` return `compare()` with the operators `==`, `!=`, `<`, `<=`, `>` and `>=`.
- `min()`, `max()`, `clamp()`, `abs()`, `sign()`, `copysign()`, `step()`, `smoothstep()`, `saturate()`, `floor()`, `ceil()`, `round()`, `round_even()`, `trunc()`, `fract()`, `modulo()`, `sqrt()`, `inverse_sqrt()`, `recip()`, `powf()`, `exp()`, `exp2()`, `exp_m1()`, `ln()`, `log2()`, `sin()`, `cos()`, `tan()`, `asin()`, `acos()`, `atan()`, `atan2()`, `sinh()`, `cosh()`, `tanh()`, `asinh()`, `acosh()`, `atanh()`, `to_radians()`, `to_degrees()` and `mul_add()` are component-wise and apply the `Scalar`, `Signed` or `Float` method of the same name.
- `mix()` applies `Float::mix()` to each pair of matching components, with the same `t` for every component.
- `is_nan()` and `is_finite()` return the mask whose component `i` is the `Float` method of the same name applied to component `i`.
- `length()` returns `self.length_squared().sqrt()`.
- `distance()` returns `(self - other).length()`.
- `normalize()` returns `self / self.length()`.
- `normalize()` does not panic for a vector of length zero.
- `try_normalize()` returns `None` when `self.length()` is zero or not finite, and `Some(self.normalize())` otherwise.
- `reflect()` returns `self - normal * (2 * normal.dot(self))`.
- `refract()` computes `d = normal.dot(self)` and `k = 1 - eta * eta * (1 - d * d)`, and returns `Vector::ZERO` when `k` is less than zero and `self * eta - normal * (eta * d + k.sqrt())` otherwise.
- `face_forward()` returns `self` when `reference.dot(incident)` is less than zero and `-self` otherwise.
- `project_onto()` returns `other * (self.dot(other) / other.dot(other))`.
- `reject_from()` returns `self - self.project_onto(other)`.
- `angle_between()` returns `(self.dot(other) / (self.length() * other.length())).clamp(-1, 1).acos()`.

### `Vec2`

- `Vec2<T>` implements `Vector` for every `T` that implements `Scalar`, with `T` as its `Scalar` and `Vec2<bool>` as its `Mask`.
- `Vec2<T>` stores `x` followed by `y`, with the layout of a C struct.
- `Vec2<T>` has the assigning forms of `*`, `/` and `%` with a `T` as the right operand.
- `Vec2::X` is the vector `(1, 0)` and `Vec2::Y` is the vector `(0, 1)`.
- `-` applied to a single `Vec2<T>` negates each component, for every `T` that implements `Signed`.

### `Matrix`

- A matrix has as many columns as rows.
- `IDENTITY` is the matrix with `Scalar::ONE` on the diagonal and `Scalar::ZERO` everywhere else.
- `*` between two matrices is the matrix product.
- `*` between a matrix and a vector treats the vector as a column and returns the product.
- `+` and `-` between two matrices apply the vector operator of the same name to each pair of matching columns.
- `*`, `/` and `%` between a matrix and a scalar apply the vector operator of the same name to each column, with the scalar as the right operand.
- Each assigning operator leaves the left operand with the value the matching non-assigning operator returns.
- Indexing with `i` gives column `i`.
- Indexing panics when the index is not less than the number of columns.
- `from_fn()` returns the matrix whose column `i` is `f(i)`.
- `from_fn()` calls `f` once for each column, in increasing column order.
- `column()` returns column `n`.
- `row()` returns the vector whose component `i` is component `n` of column `i`.
- `column()` and `row()` panic when `n` is not less than the number of columns.
- `transpose()` returns the matrix with rows and columns exchanged.
- `determinant()` returns the determinant.
- `inverse()` returns `None` when `determinant()` is zero or not finite, and the inverse otherwise.
- `inverse()` compares the determinant with zero exactly, without a tolerance.
- `from_diagonal()` returns the matrix whose column `i` has component `i` of `d` as its component `i` and `Scalar::ZERO` as every other component.
- `diagonal()` returns the vector whose component `i` is component `i` of column `i`.
- `trace()` returns the sum of the components of `diagonal()`.
- `mul_elements()` returns the matrix in which each component is the product of the components of `self` and `other` at the same column and row.
- `outer()` returns the matrix whose column `i` is `column` multiplied by component `i` of `row`.

### `Mat2x2`

- `Mat2x2<T>` implements `Matrix` for every `T` that implements `Scalar`, with `T` as its `Scalar` and `Vec2<T>` as its `Vector`.
- `Mat2x2<T>` stores column 0 as `x` followed by column 1 as `y`, with the layout of a C struct.
- `-` applied to a single `Mat2x2<T>` negates each column, for every `T` that implements `Signed`.
- `from_angle()` returns the matrix with column 0 equal to `(radians.cos(), radians.sin())` and column 1 equal to `(-radians.sin(), radians.cos())`.

## External Dependencies

none.
