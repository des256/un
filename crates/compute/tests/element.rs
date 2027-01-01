use compute::{Element, Field, Layout, ScalarElement, ScalarKind};
use num::{Complex, Mat2x2, Mat3x3, Mat4x4, Quat, Vec2, Vec3, Vec4};

fn assert_element<T: Element>() {}
fn assert_scalar_element<T: ScalarElement>() {}

// [compute::ScalarElement.1]
#[test]
fn scalar_element_impls() {
    assert_element::<bool>();
    assert_element::<u8>();
    assert_element::<u16>();
    assert_element::<u32>();
    assert_element::<u64>();
    assert_element::<i8>();
    assert_element::<i16>();
    assert_element::<i32>();
    assert_element::<i64>();
    assert_element::<f32>();
    assert_element::<f64>();

    assert_scalar_element::<bool>();
    assert_scalar_element::<u8>();
    assert_scalar_element::<u16>();
    assert_scalar_element::<u32>();
    assert_scalar_element::<u64>();
    assert_scalar_element::<i8>();
    assert_scalar_element::<i16>();
    assert_scalar_element::<i32>();
    assert_scalar_element::<i64>();
    assert_scalar_element::<f32>();
    assert_scalar_element::<f64>();
}

// [compute::Element.1]
#[test]
fn composite_element_impls() {
    assert_element::<Vec2<f32>>();
    assert_element::<Vec3<f32>>();
    assert_element::<Vec4<f32>>();
    assert_element::<Mat2x2<f32>>();
    assert_element::<Mat3x3<f32>>();
    assert_element::<Mat4x4<f32>>();
    assert_element::<Quat<f32>>();
    assert_element::<Complex<f32>>();

    assert_element::<Vec2<u32>>();
    assert_element::<Vec3<i64>>();
    assert_element::<Mat2x2<f64>>();
    assert_element::<Quat<f64>>();
    assert_element::<Complex<f64>>();
}

// [compute::Layout.1]
#[test]
fn vector_layouts() {
    assert_eq!(Vec2::<f32>::LAYOUT, Layout::Vector(ScalarKind::F32, 2));
    assert_eq!(Vec3::<f32>::LAYOUT, Layout::Vector(ScalarKind::F32, 3));
    assert_eq!(Vec4::<f32>::LAYOUT, Layout::Vector(ScalarKind::F32, 4));
    assert_eq!(Vec2::<i32>::LAYOUT, Layout::Vector(ScalarKind::I32, 2));
    assert_eq!(Vec3::<u8>::LAYOUT, Layout::Vector(ScalarKind::U8, 3));
}

#[test]
fn matrix_layouts() {
    assert_eq!(Mat2x2::<f32>::LAYOUT, Layout::Matrix(ScalarKind::F32, 2));
    assert_eq!(Mat3x3::<f32>::LAYOUT, Layout::Matrix(ScalarKind::F32, 3));
    assert_eq!(Mat4x4::<f32>::LAYOUT, Layout::Matrix(ScalarKind::F32, 4));
    assert_eq!(Mat2x2::<f64>::LAYOUT, Layout::Matrix(ScalarKind::F64, 2));
    assert_eq!(Mat3x3::<i32>::LAYOUT, Layout::Matrix(ScalarKind::I32, 3));
}

#[test]
fn quat_layout() {
    assert_eq!(Quat::<f32>::LAYOUT, Layout::Quaternion(ScalarKind::F32));
    assert_eq!(Quat::<f64>::LAYOUT, Layout::Quaternion(ScalarKind::F64));
}

#[test]
fn complex_layout() {
    assert_eq!(Complex::<f32>::LAYOUT, Layout::Complex(ScalarKind::F32));
    assert_eq!(Complex::<f64>::LAYOUT, Layout::Complex(ScalarKind::F64));
}

// [compute::Element.2]
#[derive(Copy, Clone)]
struct ExternalElement {
    val: u32,
}

impl Element for ExternalElement {
    const LAYOUT: Layout = Layout::Scalar(ScalarKind::U32);

    fn write(self, bytes: &mut [u8]) {
        bytes[..4].copy_from_slice(&self.val.to_le_bytes());
    }

    fn read(bytes: &[u8]) -> Self {
        ExternalElement {
            val: u32::from_le_bytes(bytes[..4].try_into().unwrap()),
        }
    }
}

#[test]
fn external_element_impl_compiles_and_works() {
    let e = ExternalElement { val: 99 };
    let mut buf = [0u8; 4];
    e.write(&mut buf);
    let e2 = ExternalElement::read(&buf);
    assert_eq!(e2.val, 99);
}

// [compute::ScalarElement::KIND.1]
#[test]
fn scalar_element_kind_values() {
    assert_eq!(<bool as ScalarElement>::KIND, ScalarKind::Bool);
    assert_eq!(<u8 as ScalarElement>::KIND, ScalarKind::U8);
    assert_eq!(<u16 as ScalarElement>::KIND, ScalarKind::U16);
    assert_eq!(<u32 as ScalarElement>::KIND, ScalarKind::U32);
    assert_eq!(<u64 as ScalarElement>::KIND, ScalarKind::U64);
    assert_eq!(<i8 as ScalarElement>::KIND, ScalarKind::I8);
    assert_eq!(<i16 as ScalarElement>::KIND, ScalarKind::I16);
    assert_eq!(<i32 as ScalarElement>::KIND, ScalarKind::I32);
    assert_eq!(<i64 as ScalarElement>::KIND, ScalarKind::I64);
    assert_eq!(<f32 as ScalarElement>::KIND, ScalarKind::F32);
    assert_eq!(<f64 as ScalarElement>::KIND, ScalarKind::F64);
}

#[test]
fn scalar_element_layout_is_scalar_with_kind() {
    assert_eq!(<bool as Element>::LAYOUT, Layout::Scalar(ScalarKind::Bool));
    assert_eq!(<u8 as Element>::LAYOUT, Layout::Scalar(ScalarKind::U8));
    assert_eq!(<u16 as Element>::LAYOUT, Layout::Scalar(ScalarKind::U16));
    assert_eq!(<u32 as Element>::LAYOUT, Layout::Scalar(ScalarKind::U32));
    assert_eq!(<u64 as Element>::LAYOUT, Layout::Scalar(ScalarKind::U64));
    assert_eq!(<i8 as Element>::LAYOUT, Layout::Scalar(ScalarKind::I8));
    assert_eq!(<i16 as Element>::LAYOUT, Layout::Scalar(ScalarKind::I16));
    assert_eq!(<i32 as Element>::LAYOUT, Layout::Scalar(ScalarKind::I32));
    assert_eq!(<i64 as Element>::LAYOUT, Layout::Scalar(ScalarKind::I64));
    assert_eq!(<f32 as Element>::LAYOUT, Layout::Scalar(ScalarKind::F32));
    assert_eq!(<f64 as Element>::LAYOUT, Layout::Scalar(ScalarKind::F64));
}

// [compute::ScalarKind::size.1]
#[test]
fn scalar_kind_sizes() {
    assert_eq!(ScalarKind::Bool.size(), 1);
    assert_eq!(ScalarKind::U8.size(), 1);
    assert_eq!(ScalarKind::I8.size(), 1);
    assert_eq!(ScalarKind::U16.size(), 2);
    assert_eq!(ScalarKind::I16.size(), 2);
    assert_eq!(ScalarKind::U32.size(), 4);
    assert_eq!(ScalarKind::I32.size(), 4);
    assert_eq!(ScalarKind::F32.size(), 4);
    assert_eq!(ScalarKind::U64.size(), 8);
    assert_eq!(ScalarKind::I64.size(), 8);
    assert_eq!(ScalarKind::F64.size(), 8);
}

// [compute::Layout::size.1]
#[test]
fn layout_size_scalar() {
    assert_eq!(Layout::Scalar(ScalarKind::Bool).size(), 1);
    assert_eq!(Layout::Scalar(ScalarKind::U8).size(), 1);
    assert_eq!(Layout::Scalar(ScalarKind::I8).size(), 1);
    assert_eq!(Layout::Scalar(ScalarKind::U16).size(), 2);
    assert_eq!(Layout::Scalar(ScalarKind::I16).size(), 2);
    assert_eq!(Layout::Scalar(ScalarKind::U32).size(), 4);
    assert_eq!(Layout::Scalar(ScalarKind::I32).size(), 4);
    assert_eq!(Layout::Scalar(ScalarKind::F32).size(), 4);
    assert_eq!(Layout::Scalar(ScalarKind::U64).size(), 8);
    assert_eq!(Layout::Scalar(ScalarKind::I64).size(), 8);
    assert_eq!(Layout::Scalar(ScalarKind::F64).size(), 8);
}

#[test]
fn layout_size_vector() {
    assert_eq!(Layout::Vector(ScalarKind::F32, 2).size(), 8);
    assert_eq!(Layout::Vector(ScalarKind::F32, 3).size(), 12);
    assert_eq!(Layout::Vector(ScalarKind::F32, 4).size(), 16);
    assert_eq!(Layout::Vector(ScalarKind::F64, 2).size(), 16);
    assert_eq!(Layout::Vector(ScalarKind::U8, 4).size(), 4);
    assert_eq!(Layout::Vector(ScalarKind::U16, 3).size(), 6);
}

#[test]
fn layout_size_matrix() {
    assert_eq!(Layout::Matrix(ScalarKind::F32, 2).size(), 16);
    assert_eq!(Layout::Matrix(ScalarKind::F32, 3).size(), 36);
    assert_eq!(Layout::Matrix(ScalarKind::F32, 4).size(), 64);
    assert_eq!(Layout::Matrix(ScalarKind::F64, 2).size(), 32);
    assert_eq!(Layout::Matrix(ScalarKind::U8, 3).size(), 9);
}

#[test]
fn layout_size_quaternion() {
    assert_eq!(Layout::Quaternion(ScalarKind::F32).size(), 16);
    assert_eq!(Layout::Quaternion(ScalarKind::F64).size(), 32);
    assert_eq!(Layout::Quaternion(ScalarKind::U32).size(), 16);
}

#[test]
fn layout_size_complex() {
    assert_eq!(Layout::Complex(ScalarKind::F32).size(), 8);
    assert_eq!(Layout::Complex(ScalarKind::F64).size(), 16);
    assert_eq!(Layout::Complex(ScalarKind::U16).size(), 4);
}

#[test]
fn layout_size_struct_uses_size_field() {
    let layout = Layout::Struct {
        name: "Foo",
        size: 42,
        fields: &[],
    };
    assert_eq!(layout.size(), 42);

    let layout2 = Layout::Struct {
        name: "Bar",
        size: 0,
        fields: &[],
    };
    assert_eq!(layout2.size(), 0);
}

// [compute::Element::write.1]
#[test]
fn write_bool_false_is_zero() {
    let mut buf = [0xffu8; 1];
    false.write(&mut buf);
    assert_eq!(buf[0], 0);
}

#[test]
fn write_bool_true_is_one() {
    let mut buf = [0u8; 1];
    true.write(&mut buf);
    assert_eq!(buf[0], 1);
}

#[test]
fn write_u8_little_endian() {
    let mut buf = [0u8; 1];
    0xABu8.write(&mut buf);
    assert_eq!(buf[0], 0xAB);
}

#[test]
fn write_u16_little_endian() {
    let mut buf = [0u8; 2];
    0xABCDu16.write(&mut buf);
    assert_eq!(buf, 0xABCDu16.to_le_bytes());
}

#[test]
fn write_u32_little_endian() {
    let mut buf = [0u8; 4];
    0x12345678u32.write(&mut buf);
    assert_eq!(buf, 0x12345678u32.to_le_bytes());
}

#[test]
fn write_u64_little_endian() {
    let mut buf = [0u8; 8];
    0xDEADBEEFCAFEBABEu64.write(&mut buf);
    assert_eq!(buf, 0xDEADBEEFCAFEBABEu64.to_le_bytes());
}

#[test]
fn write_i32_little_endian() {
    let mut buf = [0u8; 4];
    (-1i32).write(&mut buf);
    assert_eq!(buf, (-1i32).to_le_bytes());
}

#[test]
fn write_f32_little_endian() {
    let mut buf = [0u8; 4];
    3.14f32.write(&mut buf);
    assert_eq!(buf, 3.14f32.to_le_bytes());
}

#[test]
fn write_f64_little_endian() {
    let mut buf = [0u8; 8];
    2.718281828459045f64.write(&mut buf);
    assert_eq!(buf, 2.718281828459045f64.to_le_bytes());
}

#[test]
fn write_vec2_components_in_order() {
    let v = Vec2::<f32> { x: 1.0, y: 2.0 };
    let mut buf = [0u8; 8];
    v.write(&mut buf);
    assert_eq!(&buf[0..4], &1.0f32.to_le_bytes());
    assert_eq!(&buf[4..8], &2.0f32.to_le_bytes());
}

#[test]
fn write_vec3_components_in_order() {
    let v = Vec3::<f32> {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };
    let mut buf = [0u8; 12];
    v.write(&mut buf);
    assert_eq!(&buf[0..4], &1.0f32.to_le_bytes());
    assert_eq!(&buf[4..8], &2.0f32.to_le_bytes());
    assert_eq!(&buf[8..12], &3.0f32.to_le_bytes());
}

#[test]
fn write_vec4_components_in_order() {
    let v = Vec4::<f32> {
        x: 1.0,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    };
    let mut buf = [0u8; 16];
    v.write(&mut buf);
    assert_eq!(&buf[0..4], &1.0f32.to_le_bytes());
    assert_eq!(&buf[4..8], &2.0f32.to_le_bytes());
    assert_eq!(&buf[8..12], &3.0f32.to_le_bytes());
    assert_eq!(&buf[12..16], &4.0f32.to_le_bytes());
}

#[test]
fn write_mat2x2_columns_in_order() {
    let m = Mat2x2::<f32> {
        x: Vec2 { x: 1.0, y: 2.0 },
        y: Vec2 { x: 3.0, y: 4.0 },
    };
    let mut buf = [0u8; 16];
    m.write(&mut buf);
    assert_eq!(&buf[0..4], &1.0f32.to_le_bytes());
    assert_eq!(&buf[4..8], &2.0f32.to_le_bytes());
    assert_eq!(&buf[8..12], &3.0f32.to_le_bytes());
    assert_eq!(&buf[12..16], &4.0f32.to_le_bytes());
}

#[test]
fn write_quat_xyzw_order() {
    let q = Quat::<f32> {
        x: 1.0,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    };
    let mut buf = [0u8; 16];
    q.write(&mut buf);
    assert_eq!(&buf[0..4], &1.0f32.to_le_bytes());
    assert_eq!(&buf[4..8], &2.0f32.to_le_bytes());
    assert_eq!(&buf[8..12], &3.0f32.to_le_bytes());
    assert_eq!(&buf[12..16], &4.0f32.to_le_bytes());
}

#[test]
fn write_complex_re_then_im() {
    let c = Complex::<f32> { re: 1.0, im: 2.0 };
    let mut buf = [0u8; 8];
    c.write(&mut buf);
    assert_eq!(&buf[0..4], &1.0f32.to_le_bytes());
    assert_eq!(&buf[4..8], &2.0f32.to_le_bytes());
}

// [compute::Element::read.1]
#[test]
fn read_bool_roundtrip() {
    let mut buf = [0u8; 1];
    false.write(&mut buf);
    assert!(!bool::read(&buf));

    true.write(&mut buf);
    assert!(bool::read(&buf));
}

#[test]
fn read_u8_roundtrip() {
    let mut buf = [0u8; 1];
    200u8.write(&mut buf);
    assert_eq!(u8::read(&buf), 200u8);
}

#[test]
fn read_u16_roundtrip() {
    let mut buf = [0u8; 2];
    0xABCDu16.write(&mut buf);
    assert_eq!(u16::read(&buf), 0xABCDu16);
}

#[test]
fn read_u32_roundtrip() {
    let mut buf = [0u8; 4];
    0x12345678u32.write(&mut buf);
    assert_eq!(u32::read(&buf), 0x12345678u32);
}

#[test]
fn read_u64_roundtrip() {
    let mut buf = [0u8; 8];
    0xDEADBEEFCAFEBABEu64.write(&mut buf);
    assert_eq!(u64::read(&buf), 0xDEADBEEFCAFEBABEu64);
}

#[test]
fn read_i32_roundtrip() {
    let mut buf = [0u8; 4];
    (-42i32).write(&mut buf);
    assert_eq!(i32::read(&buf), -42i32);
}

#[test]
fn read_f32_roundtrip() {
    let mut buf = [0u8; 4];
    3.14f32.write(&mut buf);
    assert_eq!(f32::read(&buf), 3.14f32);
}

#[test]
fn read_f64_roundtrip() {
    let mut buf = [0u8; 8];
    2.718281828459045f64.write(&mut buf);
    assert_eq!(f64::read(&buf), 2.718281828459045f64);
}

#[test]
fn read_vec2_roundtrip() {
    let v = Vec2::<f32> { x: 1.5, y: -2.5 };
    let mut buf = [0u8; 8];
    v.write(&mut buf);
    let v2 = Vec2::<f32>::read(&buf);
    assert_eq!(v2.x, 1.5f32);
    assert_eq!(v2.y, -2.5f32);
}

#[test]
fn read_vec3_roundtrip() {
    let v = Vec3::<i32> {
        x: 10,
        y: -20,
        z: 30,
    };
    let mut buf = [0u8; 12];
    v.write(&mut buf);
    let v2 = Vec3::<i32>::read(&buf);
    assert_eq!(v2.x, 10);
    assert_eq!(v2.y, -20);
    assert_eq!(v2.z, 30);
}

#[test]
fn read_mat2x2_roundtrip() {
    let m = Mat2x2::<f32> {
        x: Vec2 { x: 1.0, y: 2.0 },
        y: Vec2 { x: 3.0, y: 4.0 },
    };
    let mut buf = [0u8; 16];
    m.write(&mut buf);
    let m2 = Mat2x2::<f32>::read(&buf);
    assert_eq!(m2.x.x, 1.0f32);
    assert_eq!(m2.x.y, 2.0f32);
    assert_eq!(m2.y.x, 3.0f32);
    assert_eq!(m2.y.y, 4.0f32);
}

#[test]
fn read_quat_roundtrip() {
    let q = Quat::<f32> {
        x: 0.1,
        y: 0.2,
        z: 0.3,
        w: 0.9,
    };
    let mut buf = [0u8; 16];
    q.write(&mut buf);
    let q2 = Quat::<f32>::read(&buf);
    assert_eq!(q2.x, q.x);
    assert_eq!(q2.y, q.y);
    assert_eq!(q2.z, q.z);
    assert_eq!(q2.w, q.w);
}

#[test]
fn read_complex_roundtrip() {
    let c = Complex::<f64> { re: 1.5, im: -2.5 };
    let mut buf = [0u8; 16];
    c.write(&mut buf);
    let c2 = Complex::<f64>::read(&buf);
    assert_eq!(c2.re, c.re);
    assert_eq!(c2.im, c.im);
}

// [compute::Element::write.2]
#[test]
#[should_panic]
fn write_u32_panics_on_short_buffer() {
    let mut buf = [0u8; 3];
    42u32.write(&mut buf);
}

#[test]
#[should_panic]
fn read_u32_panics_on_short_buffer() {
    let buf = [0u8; 3];
    let _ = u32::read(&buf);
}

#[test]
#[should_panic]
fn write_u64_panics_on_short_buffer() {
    let mut buf = [0u8; 7];
    42u64.write(&mut buf);
}

#[test]
#[should_panic]
fn read_u64_panics_on_short_buffer() {
    let buf = [0u8; 7];
    let _ = u64::read(&buf);
}

#[test]
#[should_panic]
fn write_vec2_f32_panics_on_short_buffer() {
    let v = Vec2::<f32> { x: 1.0, y: 2.0 };
    let mut buf = [0u8; 7];
    v.write(&mut buf);
}

#[test]
#[should_panic]
fn read_vec2_f32_panics_on_short_buffer() {
    let buf = [0u8; 7];
    let _ = Vec2::<f32>::read(&buf);
}

#[test]
#[should_panic]
fn write_quat_f32_panics_on_short_buffer() {
    let q = Quat::<f32> {
        x: 1.0,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    };
    let mut buf = [0u8; 15];
    q.write(&mut buf);
}

#[test]
#[should_panic]
fn read_quat_f32_panics_on_short_buffer() {
    let buf = [0u8; 15];
    let _ = Quat::<f32>::read(&buf);
}

#[test]
#[should_panic]
fn write_bool_panics_on_empty_buffer() {
    let mut buf = [];
    false.write(&mut buf);
}

#[test]
#[should_panic]
fn read_bool_panics_on_empty_buffer() {
    let buf = [];
    let _ = bool::read(&buf);
}

// Also verify that write does NOT panic when buffer is exactly the right size
#[test]
fn write_exact_size_does_not_panic() {
    let mut buf = vec![0u8; u32::LAYOUT.size()];
    42u32.write(&mut buf);

    let mut buf = vec![0u8; Vec2::<f32>::LAYOUT.size()];
    Vec2::<f32> { x: 1.0, y: 2.0 }.write(&mut buf);

    let mut buf = vec![0u8; Quat::<f64>::LAYOUT.size()];
    Quat::<f64> {
        x: 1.0,
        y: 2.0,
        z: 3.0,
        w: 4.0,
    }
    .write(&mut buf);
}

#[test]
fn read_exact_size_does_not_panic() {
    let buf = vec![0u8; u32::LAYOUT.size()];
    let _ = u32::read(&buf);

    let buf = vec![0u8; Vec2::<f32>::LAYOUT.size()];
    let _ = Vec2::<f32>::read(&buf);
}

// Verify layout size matches the actual number of bytes written
#[test]
fn layout_size_equals_write_size_for_element_types() {
    assert_eq!(<bool as Element>::LAYOUT.size(), 1);
    assert_eq!(<u8 as Element>::LAYOUT.size(), 1);
    assert_eq!(<u16 as Element>::LAYOUT.size(), 2);
    assert_eq!(<u32 as Element>::LAYOUT.size(), 4);
    assert_eq!(<u64 as Element>::LAYOUT.size(), 8);
    assert_eq!(<i8 as Element>::LAYOUT.size(), 1);
    assert_eq!(<i16 as Element>::LAYOUT.size(), 2);
    assert_eq!(<i32 as Element>::LAYOUT.size(), 4);
    assert_eq!(<i64 as Element>::LAYOUT.size(), 8);
    assert_eq!(<f32 as Element>::LAYOUT.size(), 4);
    assert_eq!(<f64 as Element>::LAYOUT.size(), 8);
    assert_eq!(<Vec2<f32> as Element>::LAYOUT.size(), 8);
    assert_eq!(<Vec3<f32> as Element>::LAYOUT.size(), 12);
    assert_eq!(<Vec4<f32> as Element>::LAYOUT.size(), 16);
    assert_eq!(<Mat2x2<f32> as Element>::LAYOUT.size(), 16);
    assert_eq!(<Mat3x3<f32> as Element>::LAYOUT.size(), 36);
    assert_eq!(<Mat4x4<f32> as Element>::LAYOUT.size(), 64);
    assert_eq!(<Quat<f32> as Element>::LAYOUT.size(), 16);
    assert_eq!(<Complex<f32> as Element>::LAYOUT.size(), 8);
    assert_eq!(<Quat<f64> as Element>::LAYOUT.size(), 32);
    assert_eq!(<Complex<f64> as Element>::LAYOUT.size(), 16);
}

// Verify Field is publicly accessible (part of [compute::Element.2])
#[test]
fn field_is_accessible() {
    let f = Field {
        name: "x",
        offset: 0,
        layout: &Layout::Scalar(ScalarKind::F32),
    };
    assert_eq!(f.name, "x");
    assert_eq!(f.offset, 0);
}
