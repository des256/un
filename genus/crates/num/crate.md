# Num Crate

## Purpose

The numeric vocabulary of the library: traits that classify the primitive number types, and small fixed-size vector, matrix, complex number and quaternion types built on them, with the operations that shader languages offer. Everything in this crate is a `Copy` value; nothing allocates.

A method that has the name of a method of the Rust primitives behaves as that method does. Where GLSL 4.60 defines the same operation differently, the GLSL form is a separate method with the suffix `_gl`, so that code can be moved between shaders and Rust without changing results.

## Terms

- **primitive**: One of the Rust number types `u8`, `u16`, `u32`, `u64`, `usize`, `i8`, `i16`, `i32`, `i64`, `isize`, `f32` and `f64`.
- **scalar**: A value of a type that implements `Scalar`.
- **component**: One of the scalars a vector is made of. Components are numbered from 0 in field order, so `x`, `y`, `z` and `w` are components 0, 1, 2 and 3.
- **component-wise**: An operation on vectors is component-wise when component `i` of the result is computed from component `i` of each operand and from nothing else.
- **transcendental method**: One of the `Float` methods `cbrt()`, `powi()`, `powf()`, `exp()`, `exp2()`, `exp_m1()`, `ln()`, `log2()`, `log10()`, `ln_1p()`, `sin()`, `cos()`, `tan()`, `asin()`, `acos()`, `atan()`, `atan2()`, `sin_cos()`, `sinh()`, `cosh()`, `tanh()`, `asinh()`, `acosh()`, `atanh()` and `hypot()`.
- **view space**: The coordinate system of the viewer, in which the arguments of `Mat4x4::perspective()` and `Mat4x4::orthographic()` are given and into which `Mat4x4::look_at()` transforms.
- **clip space**: The coordinate system into which `Mat4x4::perspective()` and `Mat4x4::orthographic()` transform.
- **mask**: A vector with `bool` components that holds the outcome of a component-wise test.

## Features

### Primitives

- [num::Scalar.1] Every primitive implements `Scalar`.
- [num::Signed.1] `i8`, `i16`, `i32`, `i64`, `isize`, `f32` and `f64` implement `Signed`.
- [num::Integer.1] `u8`, `u16`, `u32`, `u64`, `usize`, `i8`, `i16`, `i32`, `i64` and `isize` implement `Integer`.
- [num::Float.1] `f32` and `f64` implement `Float`.
- [num::Float::Bits.1] `Float::Bits` is `u32` for `f32` and `u64` for `f64`.
- [num.1] `Scalar`, `Signed`, `Integer` and `Float` can be implemented by types outside this crate.
- [num.2] The operators that `Scalar`, `Signed` and `Integer` require are the primitive's own operators; this crate does not change what they do, including when they panic.
- [num.3] Whether an integer operator, `abs()` or `pow()` panics on overflow depends on the build profile, as it does in Rust.
- [num.4] Tests do not exercise integer overflow of an operator, `abs()` or `pow()`.
- [num.5] A method of `Scalar`, `Signed`, `Integer` or `Float` that has the name of a method the primitive has itself behaves as that method does.
- [num.6] A method whose name ends in `_gl` behaves as GLSL 4.60 defines the operation.
- [num.7] Where a statement gives a float result as an expression, the result is that expression evaluated as written, with its operations in the order shown.
- [num.8] Where such an expression uses a transcendental method, each result of that method may be any value that [num::Float.7] and [num::Float.8] allow, and the rest of the expression is evaluated as written.

### `Scalar`

- [num::Scalar::ZERO.1] `ZERO` is the value 0.
- [num::Scalar::ONE.1] `ONE` is the value 1.
- [num::Scalar::TWO.1] `TWO` is the value 2.
- [num::Scalar::MIN.1] `MIN` is the smallest finite value of the type.
- [num::Scalar::MAX.1] `MAX` is the largest finite value of the type.
- [num::Scalar::clamp_gl.1] `clamp_gl()` takes `lo` when `self` is less than `lo` and `self` otherwise, and returns `hi` when `hi` is less than that value and that value otherwise.
- [num::Scalar::clamp_gl.2] `clamp_gl()` does not panic when `lo` is greater than `hi`.

### `Signed`

- [num::Signed::NEG_ONE.1] `NEG_ONE` is the value -1.
- [num::Signed::abs.1] `abs()` returns the absolute value, with the behavior of the primitive's own `abs()`.
- [num::Signed::sign.1] `sign()` returns -1 for a value below zero, 0 for zero and 1 for a value above zero.
- [num::Signed::sign.2] For a float, `sign()` returns zero for both positive and negative zero.
- [num::Signed::sign.3] For a float, `sign()` returns NaN for NaN.
- [num::Signed::is_negative.1] `is_negative()` returns whether the value is less than `ZERO`.
- [num::Signed::copysign.1] For a float, `copysign()` has the behavior of the primitive's own `copysign()`.
- [num::Signed::copysign.2] For an integer, `copysign()` returns `-self.abs()` when `other` is less than zero and `self.abs()` otherwise.

### `Integer`

- [num::Integer::BITS.1] `BITS` is the size of the type in bits.
- [num::Integer.2] `count_ones()`, `leading_zeros()`, `trailing_zeros()`, `reverse_bits()`, `swap_bytes()`, `rotate_left()`, `rotate_right()`, `pow()`, `div_euclid()`, `rem_euclid()`, `ilog2()`, `isqrt()` and every method whose name starts with `checked_`, `wrapping_`, `saturating_` or `overflowing_` have the behavior of the primitive's own method of the same name, including when it panics.
- [num::Integer::extract_bits.1] `extract_bits()` returns bits `offset` up to but not including `offset + count` of `self`, moved to the least significant bits of the result.
- [num::Integer::extract_bits.2] For a signed integer, `extract_bits()` fills the remaining bits of the result with copies of the most significant extracted bit.
- [num::Integer::extract_bits.3] For an unsigned integer, `extract_bits()` fills the remaining bits of the result with zeros.
- [num::Integer::extract_bits.4] `extract_bits()` returns zero when `count` is zero.
- [num::Integer::insert_bits.1] `insert_bits()` returns `self` with bits `offset` up to but not including `offset + count` replaced by the `count` least significant bits of `other`.
- [num::Integer::insert_bits.2] `insert_bits()` returns `self` when `count` is zero.
- [num::Integer::extract_bits.5] `extract_bits()` panics when `offset + count` is greater than `BITS`.
- [num::Integer::insert_bits.3] `insert_bits()` panics when `offset + count` is greater than `BITS`.

### `Float`

- [num::Float::HALF.1] `HALF` is the value 0.5.
- [num::Float.2] `EPSILON`, `MIN_POSITIVE`, `INFINITY`, `NEG_INFINITY`, `NAN`, `PI`, `TAU`, `E`, `SQRT_2`, `LN_2`, `LN_10`, `FRAC_PI_2`, `FRAC_1_PI` and `FRAC_1_SQRT_2` are the standard library's constants of the same name for the primitive.
- [num::Float.3] `min()`, `max()`, `clamp()`, `is_nan()`, `is_infinite()`, `is_finite()`, `to_bits()`, `from_bits()`, `total_cmp()`, `floor()`, `ceil()`, `round()`, `trunc()`, `fract()`, `sqrt()`, `cbrt()`, `recip()`, `powf()`, `exp()`, `exp2()`, `exp_m1()`, `ln()`, `log2()`, `log10()`, `ln_1p()`, `sin()`, `cos()`, `tan()`, `asin()`, `acos()`, `atan()`, `atan2()`, `sin_cos()`, `sinh()`, `cosh()`, `tanh()`, `asinh()`, `acosh()`, `atanh()`, `to_radians()`, `to_degrees()`, `mul_add()` and `hypot()` have the behavior of the primitive's own method of the same name, including when it panics.
- [num::Float.4] Angles are in radians.
- [num::Float.5] The results of the transcendental methods are not required to be bit-identical on every platform.
- [num::Float.6] For a method that is not a transcendental method, [num::Float.3] means that its result is equal under `==` to the result of the primitive's own method, or is NaN where that result is NaN.
- [num::Float.7] For a transcendental method, [num::Float.3] means that it returns a result `r` for which `(r - p).abs()` is at most `4 * EPSILON * p.abs()`, where `p` is the result of the primitive's own method.
- [num::Float.8] Where the primitive's own method returns NaN, zero or an infinity, a transcendental method returns the same.
- [num::Float::round.1] `round()` rounds a value halfway between two integers away from zero.
- [num::Float::round_even.1] `round_even()` rounds to the nearest integer, and a value halfway between two integers to the even one.
- [num::Float::fract_gl.1] `fract_gl()` returns `self - self.floor()`.
- [num::Float::modulo.1] `modulo()` returns `self - other * (self / other).floor()`.
- [num::Float::inverse_sqrt.1] `inverse_sqrt()` returns `1 / self.sqrt()`.
- [num::Float::powi.1] `powi()` returns `self` raised to the integer power `n`.
- [num::Float::mix.1] `mix()` returns `self * (1 - t) + other * t`.
- [num::Float::mix.2] `mix()` does not restrict `t` to the range 0 to 1.
- [num::Float::step.1] `step()` returns 0 when `self` is less than `edge` and 1 otherwise.
- [num::Float::smoothstep.1] `smoothstep()` returns `t * t * (3 - 2 * t)`, where `t` is `((self - lo) / (hi - lo)).clamp(0, 1)`.
- [num::Float::saturate.1] `saturate()` returns `self.clamp(0, 1)`.

### `Vector`

- [num::Vector::DIM.1] `DIM` is the number of components.
- [num::Vector::ZERO.1] `ZERO` is the vector whose components are all `Scalar::ZERO`.
- [num::Vector::Mask.1] `Mask` is the mask with the same number of components.
- [num::Vector.1] Indexing with `i` gives component `i`.
- [num::Vector.2] Indexing panics when the index is not less than `DIM`.
- [num::Vector.3] `+`, `-`, `*`, `/` and `%` between two vectors are component-wise and apply the scalar operator of the same name.
- [num::Vector.4] `*`, `/` and `%` between a vector and a scalar apply the scalar operator to each component, with the scalar as the right operand.
- [num::Vector.5] Each assigning operator leaves the left operand with the value the matching non-assigning operator returns.
- [num::Vector::from_fn.1] `from_fn()` returns the vector whose component `i` is `f(i)`.
- [num::Vector::from_fn.2] `from_fn()` calls `f` once for each component, in increasing component order.
- [num::Vector::map.1] `map()` returns the vector whose component `i` is `f` applied to component `i` of `self`.
- [num::Vector::zip.1] `zip()` returns the vector whose component `i` is `f` applied to component `i` of `self` and component `i` of `other`.
- [num::Vector::fold.1] `fold()` starts with `init` and replaces it with `f` applied to it and each component in turn, in increasing component order, and returns the final value.
- [num::Vector::compare.1] `compare()` returns the mask whose component `i` is `f` applied to component `i` of `self` and component `i` of `other`.
- [num::Vector::select.1] `select()` returns the vector whose component `i` is component `i` of `a` where component `i` of `mask` is `true`, and component `i` of `b` otherwise.
- [num::Vector::splat.1] `splat()` returns the vector whose components are all `n`.
- [num::Vector::dot.1] `dot()` returns the sum of the products of the matching components of `self` and `other`.
- [num::Vector::length_squared.1] `length_squared()` returns `self.dot(self)`.
- [num::Vector::distance_squared.1] `distance_squared()` returns `(self - other).length_squared()`.
- [num::Vector::min_element.1] `min_element()` returns the smallest component.
- [num::Vector::max_element.1] `max_element()` returns the largest component.
- [num::Vector::element_sum.1] `element_sum()` returns the sum of the components.
- [num::Vector::element_product.1] `element_product()` returns the product of the components.
- [num::Vector.6] `eq_mask()`, `ne_mask()`, `lt_mask()`, `le_mask()`, `gt_mask()` and `ge_mask()` return `compare()` with the operators `==`, `!=`, `<`, `<=`, `>` and `>=`.
- [num::Vector::min.1] `min()` returns the vector whose component `i` is component `i` of `other` when that is less than component `i` of `self`, and component `i` of `self` otherwise.
- [num::Vector::max.1] `max()` returns the vector whose component `i` is component `i` of `other` when component `i` of `self` is less than it, and component `i` of `self` otherwise.
- [num::Vector::clamp.1] `clamp()` returns `self.clamp_gl(lo, hi)` when no component of `lo` is greater than the matching component of `hi`.
- [num::Vector::clamp.2] `clamp()` panics when a component of `lo` is greater than the matching component of `hi`.
- [num::Vector.7] `clamp_gl()`, `abs()`, `sign()`, `copysign()`, `step()`, `smoothstep()`, `saturate()`, `floor()`, `ceil()`, `round()`, `round_even()`, `trunc()`, `fract()`, `fract_gl()`, `modulo()`, `sqrt()`, `inverse_sqrt()`, `recip()`, `powf()`, `exp()`, `exp2()`, `exp_m1()`, `ln()`, `log2()`, `sin()`, `cos()`, `tan()`, `asin()`, `acos()`, `atan()`, `atan2()`, `sinh()`, `cosh()`, `tanh()`, `asinh()`, `acosh()`, `atanh()`, `to_radians()`, `to_degrees()` and `mul_add()` are component-wise and apply the `Scalar`, `Signed` or `Float` method of the same name.
- [num::Vector::mix.1] `mix()` applies `Float::mix()` to each pair of matching components, with the same `t` for every component.
- [num::Vector::is_nan.1] `is_nan()` returns the mask whose component `i` is `Float::is_nan()` applied to component `i`.
- [num::Vector::is_finite.1] `is_finite()` returns the mask whose component `i` is `Float::is_finite()` applied to component `i`.
- [num::Vector::length.1] `length()` returns `self.length_squared().sqrt()`.
- [num::Vector::distance.1] `distance()` returns `(self - other).length()`.
- [num::Vector::normalize.1] `normalize()` returns `self / self.length()`.
- [num::Vector::normalize.2] `normalize()` does not panic for a vector of length zero.
- [num::Vector::try_normalize.1] `try_normalize()` returns `None` when `self.length()` is zero or not finite, and `Some(self.normalize())` otherwise.
- [num::Vector::reflect.1] `reflect()` returns `self - normal * (2 * normal.dot(self))`.
- [num::Vector::refract.1] `refract()` computes `d = normal.dot(self)` and `k = 1 - eta * eta * (1 - d * d)`, and returns `Vector::ZERO` when `k` is less than zero and `self * eta - normal * (eta * d + k.sqrt())` otherwise.
- [num::Vector::face_forward.1] `face_forward()` returns `self` when `reference.dot(incident)` is less than zero and `-self` otherwise.
- [num::Vector::project_onto.1] `project_onto()` returns `other * (self.dot(other) / other.dot(other))`.
- [num::Vector::reject_from.1] `reject_from()` returns `self - self.project_onto(other)`.
- [num::Vector::angle_between.1] `angle_between()` returns `(self.dot(other) / (self.length() * other.length())).clamp(-1, 1).acos()`.

### `Vec2`

- [num::Vec2.1] `Vec2<T>` implements `Vector` for every `T` that implements `Scalar`, with `T` as its `Scalar` and `Vec2<bool>` as its `Mask`.
- [num::Vec2.2] `Vec2<T>` stores `x` followed by `y`, with the layout of a C struct.
- [num::Vec2.3] `Vec2<T>` has the assigning forms of `*`, `/` and `%` with a `T` as the right operand.
- [num::Vec2::X.1] `Vec2::X` is the vector `(1, 0)`.
- [num::Vec2::Y.1] `Vec2::Y` is the vector `(0, 1)`.
- [num::Vec2.4] `-` applied to a single `Vec2<T>` negates each component, for every `T` that implements `Signed`.
- [num::Vec2::extend.1] `extend()` returns the `Vec3<T>` `(self.x, self.y, z)`.

### `Vec3`

- [num::Vec3.1] `Vec3<T>` implements `Vector` for every `T` that implements `Scalar`, with `T` as its `Scalar` and `Vec3<bool>` as its `Mask`.
- [num::Vec3.2] `Vec3<T>` stores `x` followed by `y` followed by `z`, with the layout of a C struct.
- [num::Vec3.3] `Vec3<T>` has the assigning forms of `*`, `/` and `%` with a `T` as the right operand.
- [num::Vec3::X.1] `Vec3::X` is the vector `(1, 0, 0)`.
- [num::Vec3::Y.1] `Vec3::Y` is the vector `(0, 1, 0)`.
- [num::Vec3::Z.1] `Vec3::Z` is the vector `(0, 0, 1)`.
- [num::Vec3.4] `-` applied to a single `Vec3<T>` negates each component, for every `T` that implements `Signed`.
- [num::Vec3::extend.1] `extend()` returns the `Vec4<T>` `(self.x, self.y, self.z, w)`.
- [num::Vec3::truncate.1] `truncate()` returns the `Vec2<T>` `(self.x, self.y)`.
- [num::Vec3::cross.1] `cross()` returns the vector `(self.y * other.z - self.z * other.y, self.z * other.x - self.x * other.z, self.x * other.y - self.y * other.x)`.

### `Vec4`

- [num::Vec4.1] `Vec4<T>` implements `Vector` for every `T` that implements `Scalar`, with `T` as its `Scalar` and `Vec4<bool>` as its `Mask`.
- [num::Vec4.2] `Vec4<T>` stores `x` followed by `y` followed by `z` followed by `w`, with the layout of a C struct.
- [num::Vec4.3] `Vec4<T>` has the assigning forms of `*`, `/` and `%` with a `T` as the right operand.
- [num::Vec4::X.1] `Vec4::X` is the vector `(1, 0, 0, 0)`.
- [num::Vec4::Y.1] `Vec4::Y` is the vector `(0, 1, 0, 0)`.
- [num::Vec4::Z.1] `Vec4::Z` is the vector `(0, 0, 1, 0)`.
- [num::Vec4::W.1] `Vec4::W` is the vector `(0, 0, 0, 1)`.
- [num::Vec4.4] `-` applied to a single `Vec4<T>` negates each component, for every `T` that implements `Signed`.
- [num::Vec4::truncate.1] `truncate()` returns the `Vec3<T>` `(self.x, self.y, self.z)`.

### `Matrix`

- [num::Matrix.1] A matrix has as many columns as rows.
- [num::Matrix::IDENTITY.1] `IDENTITY` is the matrix with `Scalar::ONE` on the diagonal and `Scalar::ZERO` everywhere else.
- [num::Matrix.2] `*` between two matrices is the matrix product.
- [num::Matrix.3] `*` between a matrix and a vector treats the vector as a column and returns the product.
- [num::Matrix.4] `+` and `-` between two matrices apply the vector operator of the same name to each pair of matching columns.
- [num::Matrix.5] `*`, `/` and `%` between a matrix and a scalar apply the vector operator of the same name to each column, with the scalar as the right operand.
- [num::Matrix.6] Each assigning operator leaves the left operand with the value the matching non-assigning operator returns.
- [num::Matrix.7] Indexing with `i` gives column `i`.
- [num::Matrix.8] Indexing panics when the index is not less than the number of columns.
- [num::Matrix::from_fn.1] `from_fn()` returns the matrix whose column `i` is `f(i)`.
- [num::Matrix::from_fn.2] `from_fn()` calls `f` once for each column, in increasing column order.
- [num::Matrix::column.1] `column()` returns column `n`.
- [num::Matrix::row.1] `row()` returns the vector whose component `i` is component `n` of column `i`.
- [num::Matrix::column.2] `column()` panics when `n` is not less than the number of columns.
- [num::Matrix::row.2] `row()` panics when `n` is not less than the number of columns.
- [num::Matrix::transpose.1] `transpose()` returns the matrix with rows and columns exchanged.
- [num::Matrix::determinant.1] `determinant()` returns the determinant.
- [num::Matrix::inverse.1] `inverse()` returns `None` when `determinant()` is zero or not finite, and the inverse otherwise.
- [num::Matrix::inverse.2] `inverse()` compares the determinant with zero exactly, without a tolerance.
- [num::Matrix::inverse.3] `inverse()` does not reject a matrix whose determinant is close to zero; the components of the result can then be very large or inaccurate.
- [num::Matrix::from_diagonal.1] `from_diagonal()` returns the matrix whose column `i` has component `i` of `d` as its component `i` and `Scalar::ZERO` as every other component.
- [num::Matrix::diagonal.1] `diagonal()` returns the vector whose component `i` is component `i` of column `i`.
- [num::Matrix::trace.1] `trace()` returns the sum of the components of `diagonal()`.
- [num::Matrix::mul_elements.1] `mul_elements()` returns the matrix in which each component is the product of the components of `self` and `other` at the same column and row.
- [num::Matrix::outer.1] `outer()` returns the matrix whose column `i` is `column` multiplied by component `i` of `row`.

### `Mat2x2`

- [num::Mat2x2.1] `Mat2x2<T>` implements `Matrix` for every `T` that implements `Scalar`, with `T` as its `Scalar` and `Vec2<T>` as its `Vector`.
- [num::Mat2x2.2] `Mat2x2<T>` stores column 0 as `x` followed by column 1 as `y`, with the layout of a C struct.
- [num::Mat2x2.3] `-` applied to a single `Mat2x2<T>` negates each column, for every `T` that implements `Signed`.
- [num::Mat2x2::from_angle.1] `from_angle()` returns the matrix with column 0 equal to `(radians.cos(), radians.sin())` and column 1 equal to `(-radians.sin(), radians.cos())`.

### `Mat3x3`

- [num::Mat3x3.1] `Mat3x3<T>` implements `Matrix` for every `T` that implements `Scalar`, with `T` as its `Scalar` and `Vec3<T>` as its `Vector`.
- [num::Mat3x3.2] `Mat3x3<T>` stores column 0 as `x`, followed by column 1 as `y`, followed by column 2 as `z`, with the layout of a C struct.
- [num::Mat3x3.3] `-` applied to a single `Mat3x3<T>` negates each column, for every `T` that implements `Signed`.
- [num::Mat3x3::from_mat2x2.1] `from_mat2x2()` returns the matrix with column 0 equal to `m.x.extend(0)`, column 1 equal to `m.y.extend(0)` and column 2 equal to `(0, 0, 1)`.
- [num::Mat3x3::to_mat2x2.1] `to_mat2x2()` returns the `Mat2x2<T>` with column 0 equal to `self.x.truncate()` and column 1 equal to `self.y.truncate()`.
- [num::Mat3x3::from_rotation_x.1] `from_rotation_x()` returns, with `c` equal to `radians.cos()` and `s` equal to `radians.sin()`, the matrix with column 0 equal to `(1, 0, 0)`, column 1 equal to `(0, c, s)` and column 2 equal to `(0, -s, c)`.
- [num::Mat3x3::from_rotation_y.1] `from_rotation_y()` returns, with `c` equal to `radians.cos()` and `s` equal to `radians.sin()`, the matrix with column 0 equal to `(c, 0, -s)`, column 1 equal to `(0, 1, 0)` and column 2 equal to `(s, 0, c)`.
- [num::Mat3x3::from_rotation_z.1] `from_rotation_z()` returns, with `c` equal to `radians.cos()` and `s` equal to `radians.sin()`, the matrix with column 0 equal to `(c, s, 0)`, column 1 equal to `(-s, c, 0)` and column 2 equal to `(0, 0, 1)`.
- [num::Mat3x3::from_axis_angle.1] `from_axis_angle()` returns, with `c` equal to `radians.cos()`, `s` equal to `radians.sin()`, `t` equal to `1 - c` and `(x, y, z)` the components of `axis`, the matrix with column 0 equal to `(t * x * x + c, t * x * y + s * z, t * x * z - s * y)`, column 1 equal to `(t * x * y - s * z, t * y * y + c, t * y * z + s * x)` and column 2 equal to `(t * x * z + s * y, t * y * z - s * x, t * z * z + c)`.
- [num::Mat3x3::from_axis_angle.2] `from_axis_angle()` uses `axis` as given and does not normalize it.
- [num::Mat3x3::from_quat.1] `from_quat()` returns `q.to_mat3x3()`.
- [num::Mat3x3::to_quat.1] `to_quat()` returns `Quat::from_mat3x3(self)`.

### `Mat4x4`

- [num::Mat4x4.1] `Mat4x4<T>` implements `Matrix` for every `T` that implements `Scalar`, with `T` as its `Scalar` and `Vec4<T>` as its `Vector`.
- [num::Mat4x4.2] `Mat4x4<T>` stores column 0 as `x`, followed by column 1 as `y`, followed by column 2 as `z`, followed by column 3 as `w`, with the layout of a C struct.
- [num::Mat4x4.3] `-` applied to a single `Mat4x4<T>` negates each column, for every `T` that implements `Signed`.
- [num::Mat4x4::from_mat3x3.1] `from_mat3x3()` returns the matrix with column 0 equal to `m.x.extend(0)`, column 1 equal to `m.y.extend(0)`, column 2 equal to `m.z.extend(0)` and column 3 equal to `(0, 0, 0, 1)`.
- [num::Mat4x4::to_mat3x3.1] `to_mat3x3()` returns the `Mat3x3<T>` with column 0 equal to `self.x.truncate()`, column 1 equal to `self.y.truncate()` and column 2 equal to `self.z.truncate()`.
- [num::Mat4x4::from_translation.1] `from_translation()` returns the matrix with columns 0, 1 and 2 equal to those of `Matrix::IDENTITY` and column 3 equal to `translation.extend(1)`.
- [num::Mat4x4::from_scale.1] `from_scale()` returns `Matrix::from_diagonal(scale.extend(1))`.
- [num::Mat4x4::from_rotation_x.1] `from_rotation_x()` returns `Mat4x4::from_mat3x3(Mat3x3::from_rotation_x(radians))`.
- [num::Mat4x4::from_rotation_y.1] `from_rotation_y()` returns `Mat4x4::from_mat3x3(Mat3x3::from_rotation_y(radians))`.
- [num::Mat4x4::from_rotation_z.1] `from_rotation_z()` returns `Mat4x4::from_mat3x3(Mat3x3::from_rotation_z(radians))`.
- [num::Mat4x4::from_axis_angle.1] `from_axis_angle()` returns `Mat4x4::from_mat3x3(Mat3x3::from_axis_angle(axis, radians))`.
- [num::Mat4x4::from_quat.1] `from_quat()` returns `q.to_mat4x4()`.
- [num::Mat4x4.4] View space is right-handed: x points right, y points up, and the viewer looks along negative z.
- [num::Mat4x4.5] In clip space after division by `w`, x and y keep the direction they have in view space.
- [num::Mat4x4.6] In clip space after division by `w`, depth runs from 0 at the near plane to 1 at the far plane.
- [num::Mat4x4::look_at.1] `look_at()` computes `f = (target - eye).normalize()`, `r = f.cross(up).normalize()` and `u = r.cross(f)`, and returns the matrix with column 0 equal to `(r.x, u.x, -f.x, 0)`, column 1 equal to `(r.y, u.y, -f.y, 0)`, column 2 equal to `(r.z, u.z, -f.z, 0)` and column 3 equal to `(-r.dot(eye), -u.dot(eye), f.dot(eye), 1)`.
- [num::Mat4x4::perspective.1] `perspective()` computes `h = 1 / (fov_y / 2).tan()` and `d = far / (near - far)`, and returns the matrix with column 0 equal to `(h / aspect, 0, 0, 0)`, column 1 equal to `(0, h, 0, 0)`, column 2 equal to `(0, 0, d, -1)` and column 3 equal to `(0, 0, d * near, 0)`.
- [num::Mat4x4::perspective.2] In `perspective()`, `fov_y` is the vertical field of view.
- [num::Mat4x4::perspective.3] In `perspective()`, `aspect` is the width of the view divided by its height.
- [num::Mat4x4::perspective.4] In `perspective()`, `near` and `far` are the positive distances from the viewer to the near and far planes.
- [num::Mat4x4::orthographic.1] `orthographic()` computes `w = 1 / (right - left)`, `h = 1 / (top - bottom)` and `d = 1 / (near - far)`, and returns the matrix with column 0 equal to `(2 * w, 0, 0, 0)`, column 1 equal to `(0, 2 * h, 0, 0)`, column 2 equal to `(0, 0, d, 0)` and column 3 equal to `(-(right + left) * w, -(top + bottom) * h, d * near, 1)`.
- [num::Mat4x4::orthographic.2] In `orthographic()`, `left`, `right`, `bottom` and `top` are the view space coordinates of the sides of the viewed box.
- [num::Mat4x4::orthographic.3] In `orthographic()`, `near` and `far` are the positive distances from the viewer to the near and far planes.

### `Complex`

- [num::Complex.1] `Complex<T>` stores `re` followed by `im`, with the layout of a C struct.
- [num::Complex::ZERO.1] `Complex::ZERO` has `re` equal to 0 and `im` equal to 0.
- [num::Complex::ONE.1] `Complex::ONE` has `re` equal to 1 and `im` equal to 0.
- [num::Complex::I.1] `Complex::I` has `re` equal to 0 and `im` equal to 1.
- [num::Complex.2] `+` and `-` between two `Complex<T>` apply the scalar operator of the same name to the two `re` and to the two `im`.
- [num::Complex.3] `*` between two `Complex<T>` returns the complex number with `re` equal to `self.re * other.re - self.im * other.im` and `im` equal to `self.re * other.im + self.im * other.re`.
- [num::Complex.4] `/` between two `Complex<T>` returns, with `d` equal to `other.abs_squared()`, the complex number with `re` equal to `(self.re * other.re + self.im * other.im) / d` and `im` equal to `(self.im * other.re - self.re * other.im) / d`.
- [num::Complex.5] `*` and `/` between a `Complex<T>` and a `T` apply the scalar operator to `re` and to `im`, with the scalar as the right operand.
- [num::Complex.6] Each assigning operator leaves the left operand with the value the matching non-assigning operator returns.
- [num::Complex.7] `-` applied to a single `Complex<T>` negates `re` and `im`.
- [num::Complex.8] Converting a `T` with `From` returns the complex number with `re` equal to the value and `im` equal to 0.
- [num::Complex::from_polar.1] `from_polar()` returns the complex number with `re` equal to `abs * arg.cos()` and `im` equal to `abs * arg.sin()`.
- [num::Complex::to_polar.1] `to_polar()` returns `(self.abs(), self.arg())`.
- [num::Complex::abs.1] `abs()` returns `self.re.hypot(self.im)`.
- [num::Complex::abs_squared.1] `abs_squared()` returns `self.re * self.re + self.im * self.im`.
- [num::Complex::arg.1] `arg()` returns `self.im.atan2(self.re)`.
- [num::Complex::conj.1] `conj()` returns the complex number with `re` equal to `self.re` and `im` equal to `-self.im`.
- [num::Complex::recip.1] `recip()` returns, with `d` equal to `self.abs_squared()`, the complex number with `re` equal to `self.re / d` and `im` equal to `-self.im / d`.
- [num::Complex::exp.1] `exp()` returns `Complex::from_polar(self.re.exp(), self.im)`.
- [num::Complex::ln.1] `ln()` returns the complex number with `re` equal to `self.abs().ln()` and `im` equal to `self.arg()`.
- [num::Complex::sqrt.1] `sqrt()` returns `Complex::from_polar(self.abs().sqrt(), self.arg() / 2)`.
- [num::Complex::powi.1] `powi()` returns `Complex::from_polar(self.abs().powi(n), self.arg() * m)`, where `m` is `n` converted to `T`.
- [num::Complex::powf.1] `powf()` returns `Complex::from_polar(self.abs().powf(n), self.arg() * n)`.
- [num::Complex::is_nan.1] `is_nan()` returns whether `re` or `im` is NaN.
- [num::Complex::is_finite.1] `is_finite()` returns whether `re` and `im` are both finite.

### `Quat`

- [num::Quat.1] `Quat<T>` stores `x` followed by `y` followed by `z` followed by `w`, with the layout of a C struct.
- [num::Quat::IDENTITY.1] `Quat::IDENTITY` has `x`, `y` and `z` equal to 0 and `w` equal to 1.
- [num::Quat.2] `+` and `-` between two `Quat<T>` apply the scalar operator of the same name to each pair of fields with the same name.
- [num::Quat.3] `*` between two `Quat<T>` returns the quaternion with `x` equal to `self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y`, `y` equal to `self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x`, `z` equal to `self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w` and `w` equal to `self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z`.
- [num::Quat.4] `*` between a `Quat<T>` and a `Vec3<T>` computes, with `u` the vector `(self.x, self.y, self.z)`, `t = u.cross(other) * 2`, and returns `other + t * self.w + u.cross(t)`.
- [num::Quat.5] `*` and `/` between a `Quat<T>` and a `T` apply the scalar operator to each field, with the scalar as the right operand.
- [num::Quat.6] Each assigning operator leaves the left operand with the value the matching non-assigning operator returns.
- [num::Quat.7] `-` applied to a single `Quat<T>` negates each field.
- [num::Quat::from_vec4.1] `from_vec4()` returns the quaternion whose fields are equal to the fields of `v` with the same name.
- [num::Quat::to_vec4.1] `to_vec4()` returns the `Vec4<T>` whose fields are equal to the fields of `self` with the same name.
- [num::Quat::from_axis_angle.1] `from_axis_angle()` computes `h = radians / 2` and `s = h.sin()`, and returns the quaternion with `x` equal to `axis.x * s`, `y` equal to `axis.y * s`, `z` equal to `axis.z * s` and `w` equal to `h.cos()`.
- [num::Quat::from_axis_angle.2] `from_axis_angle()` uses `axis` as given and does not normalize it.
- [num::Quat::to_axis_angle.1] `to_axis_angle()` computes `s = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()` and returns `(Vec3::X, 0)` when `s` is zero, and otherwise the vector `(self.x / s, self.y / s, self.z / s)` together with the angle `2 * s.atan2(self.w)`.
- [num::Quat::from_rotation_x.1] `from_rotation_x()` returns `Quat::from_axis_angle(Vec3::X, radians)`.
- [num::Quat::from_rotation_y.1] `from_rotation_y()` returns `Quat::from_axis_angle(Vec3::Y, radians)`.
- [num::Quat::from_rotation_z.1] `from_rotation_z()` returns `Quat::from_axis_angle(Vec3::Z, radians)`.
- [num::Quat::to_mat3x3.1] `to_mat3x3()` returns, with `x`, `y`, `z` and `w` the fields of `self`, the matrix with column 0 equal to `(1 - 2 * (y * y + z * z), 2 * (x * y + w * z), 2 * (x * z - w * y))`, column 1 equal to `(2 * (x * y - w * z), 1 - 2 * (x * x + z * z), 2 * (y * z + w * x))` and column 2 equal to `(2 * (x * z + w * y), 2 * (y * z - w * x), 1 - 2 * (x * x + y * y))`.
- [num::Quat::to_mat3x3.2] `to_mat3x3()` uses `self` as given and does not normalize it.
- [num::Quat::to_mat4x4.1] `to_mat4x4()` returns `Mat4x4::from_mat3x3(self.to_mat3x3())`.
- [num::Quat::from_mat3x3.1] When, with `t` equal to `m.x.x + m.y.y + m.z.z`, `t` is greater than zero, `from_mat3x3()` computes `s = (t + 1).sqrt() * 2` and returns the quaternion with `x` equal to `(m.y.z - m.z.y) / s`, `y` equal to `(m.z.x - m.x.z) / s`, `z` equal to `(m.x.y - m.y.x) / s` and `w` equal to `s / 4`.
- [num::Quat::from_mat3x3.2] When, with `t` equal to `m.x.x + m.y.y + m.z.z`, `t` is not greater than zero and `m.x.x` is greater than both `m.y.y` and `m.z.z`, `from_mat3x3()` computes `s = (1 + m.x.x - m.y.y - m.z.z).sqrt() * 2` and returns the quaternion with `x` equal to `s / 4`, `y` equal to `(m.y.x + m.x.y) / s`, `z` equal to `(m.z.x + m.x.z) / s` and `w` equal to `(m.y.z - m.z.y) / s`.
- [num::Quat::from_mat3x3.3] When, with `t` equal to `m.x.x + m.y.y + m.z.z`, `t` is not greater than zero, `m.x.x` is not greater than both `m.y.y` and `m.z.z`, and `m.y.y` is greater than `m.z.z`, `from_mat3x3()` computes `s = (1 + m.y.y - m.x.x - m.z.z).sqrt() * 2` and returns the quaternion with `x` equal to `(m.y.x + m.x.y) / s`, `y` equal to `s / 4`, `z` equal to `(m.z.y + m.y.z) / s` and `w` equal to `(m.z.x - m.x.z) / s`.
- [num::Quat::from_mat3x3.4] In every other case, `from_mat3x3()` computes `s = (1 + m.z.z - m.x.x - m.y.y).sqrt() * 2` and returns the quaternion with `x` equal to `(m.z.x + m.x.z) / s`, `y` equal to `(m.z.y + m.y.z) / s`, `z` equal to `s / 4` and `w` equal to `(m.x.y - m.y.x) / s`.
- [num::Quat::from_mat3x3.5] `from_mat3x3()` does not check that `m` is a rotation.
- [num::Quat::dot.1] `dot()` returns `self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w`.
- [num::Quat::length_squared.1] `length_squared()` returns `self.dot(self)`.
- [num::Quat::length.1] `length()` returns `self.length_squared().sqrt()`.
- [num::Quat::normalize.1] `normalize()` returns `self / self.length()`.
- [num::Quat::conj.1] `conj()` returns the quaternion with `x`, `y` and `z` negated and `w` unchanged.
- [num::Quat::inverse.1] `inverse()` returns `self.conj() / self.length_squared()`.
- [num::Quat::lerp.1] `lerp()` returns `self * (1 - t) + other * t`.
- [num::Quat::lerp.2] `lerp()` does not normalize its result.
- [num::Quat::slerp.1] `slerp()` computes `d = self.dot(other)`, replaces `d` by `-d` and takes `b = -other` when `d` is less than zero and `b = other` otherwise, computes `a = d.clamp(-1, 1).acos()` and `s = a.sin()`, and returns `self` when `s` is zero and `self * (((1 - t) * a).sin() / s) + b * ((t * a).sin() / s)` otherwise.
- [num::Quat::is_nan.1] `is_nan()` returns whether any field is NaN.
- [num::Quat::is_finite.1] `is_finite()` returns whether every field is finite.

## External Dependencies

none.

## Open Questions

- [num.1], `Scalar`, `Signed`, `Integer`, `Float`: many statements define a method as "the behavior of the primitive's own method" or start with "for a float" or "for an integer"; what must an implementation for a type that is not a primitive satisfy?
- [num::Complex::powi.1], `Complex::powi`: the statement multiplies the argument by `n` converted to `T`, but no item of `Float` converts an `i32`; should `powi()` be removed, or should a conversion be added?
