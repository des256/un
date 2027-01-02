use compute::{Element, Layout, ScalarKind};
use num::Vec2;

// Struct with a single field — tests minimal case.
#[derive(Element, Copy, Clone, PartialEq, Debug)]
struct Single {
    x: f32,
}

// Struct with mixed primitive field types — tests offset accumulation.
#[derive(Element, Copy, Clone, PartialEq, Debug)]
struct Multi {
    a: f32,
    b: u32,
    c: i16,
}

// Struct that contains a vector field — tests non-scalar element types as fields.
#[derive(Element, Copy, Clone, PartialEq, Debug)]
struct WithVec {
    pos: Vec2<f32>,
    scale: f64,
}

// Inner struct used to test nested (struct-of-struct) case.
#[derive(Element, Copy, Clone, PartialEq, Debug)]
struct InnerNested {
    x: u8,
    y: u16,
}

// Outer struct whose first field is itself a derived Element struct.
#[derive(Element, Copy, Clone, PartialEq, Debug)]
struct OuterNested {
    inner: InnerNested,
    tail: f32,
}

// [compute_macros::Element.1]
#[test]
fn derive_implements_element_single_field() {
    let v = Single { x: 2.5 };
    let size = Single::LAYOUT.size();
    let mut buf = vec![0u8; size];
    v.write(&mut buf);
    assert_eq!(Single::read(&buf), v);
}

// [compute_macros::Element.1]
#[test]
fn derive_implements_element_multi_field() {
    let v = Multi {
        a: 1.0,
        b: 2,
        c: -3,
    };
    let size = Multi::LAYOUT.size();
    let mut buf = vec![0u8; size];
    v.write(&mut buf);
    assert_eq!(Multi::read(&buf), v);
}

// [compute_macros::Element.1]
#[test]
fn derive_implements_element_with_vector_field() {
    let v = WithVec {
        pos: Vec2 {
            x: 1.0_f32,
            y: 2.0_f32,
        },
        scale: 3.0_f64,
    };
    let size = WithVec::LAYOUT.size();
    let mut buf = vec![0u8; size];
    v.write(&mut buf);
    assert_eq!(WithVec::read(&buf), v);
}

// [compute_macros::Element.2]
#[test]
fn layout_variant_is_struct() {
    assert!(matches!(Single::LAYOUT, Layout::Struct { .. }));
    assert!(matches!(Multi::LAYOUT, Layout::Struct { .. }));
    assert!(matches!(WithVec::LAYOUT, Layout::Struct { .. }));
}

// [compute_macros::Element.2]
#[test]
fn layout_struct_name_is_struct_name() {
    match Single::LAYOUT {
        Layout::Struct { name, .. } => assert_eq!(name, "Single"),
        _ => panic!("expected Layout::Struct"),
    }
    match Multi::LAYOUT {
        Layout::Struct { name, .. } => assert_eq!(name, "Multi"),
        _ => panic!("expected Layout::Struct"),
    }
}

// [compute_macros::Element.2]
#[test]
fn layout_has_one_field_per_struct_field() {
    match Single::LAYOUT {
        Layout::Struct { fields, .. } => assert_eq!(fields.len(), 1),
        _ => panic!("expected Layout::Struct"),
    }
    match Multi::LAYOUT {
        Layout::Struct { fields, .. } => assert_eq!(fields.len(), 3),
        _ => panic!("expected Layout::Struct"),
    }
}

// [compute_macros::Element.2]
#[test]
fn layout_fields_are_in_declaration_order() {
    match Multi::LAYOUT {
        Layout::Struct { fields, .. } => {
            assert_eq!(fields[0].name, "a");
            assert_eq!(fields[1].name, "b");
            assert_eq!(fields[2].name, "c");
        }
        _ => panic!("expected Layout::Struct"),
    }
}

// [compute_macros::Element.2]
#[test]
fn layout_field_layouts_match_field_types() {
    match Multi::LAYOUT {
        Layout::Struct { fields, .. } => {
            assert_eq!(*fields[0].layout, Layout::Scalar(ScalarKind::F32));
            assert_eq!(*fields[1].layout, Layout::Scalar(ScalarKind::U32));
            assert_eq!(*fields[2].layout, Layout::Scalar(ScalarKind::I16));
        }
        _ => panic!("expected Layout::Struct"),
    }
}

// [compute_macros::Element.2]
#[test]
fn layout_field_layout_reflects_vector_type() {
    match WithVec::LAYOUT {
        Layout::Struct { fields, .. } => {
            assert_eq!(*fields[0].layout, Layout::Vector(ScalarKind::F32, 2));
            assert_eq!(*fields[1].layout, Layout::Scalar(ScalarKind::F64));
        }
        _ => panic!("expected Layout::Struct"),
    }
}

// [compute_macros::Element.3]
#[test]
fn first_field_offset_is_zero() {
    match Multi::LAYOUT {
        Layout::Struct { fields, .. } => assert_eq!(fields[0].offset, 0),
        _ => panic!("expected Layout::Struct"),
    }
}

// [compute_macros::Element.3]
#[test]
fn each_field_offset_is_sum_of_preceding_field_sizes() {
    // a: f32 (4 bytes) offset 0, b: u32 (4 bytes) offset 4, c: i16 (2 bytes) offset 8
    match Multi::LAYOUT {
        Layout::Struct { fields, .. } => {
            assert_eq!(fields[0].offset, 0);
            assert_eq!(fields[1].offset, 4);
            assert_eq!(fields[2].offset, 8);
        }
        _ => panic!("expected Layout::Struct"),
    }
}

// [compute_macros::Element.3]
#[test]
fn struct_size_is_sum_of_all_field_sizes() {
    match Multi::LAYOUT {
        Layout::Struct { size, fields, .. } => {
            let computed: usize = fields.iter().map(|f| f.layout.size()).sum();
            assert_eq!(size, computed);
        }
        _ => panic!("expected Layout::Struct"),
    }
}

// [compute_macros::Element.3]
#[test]
fn layout_size_returns_sum_of_field_sizes() {
    // f32(4) + u32(4) + i16(2) = 10
    assert_eq!(Multi::LAYOUT.size(), 10);
}

// [compute_macros::Element.3]
#[test]
fn nested_struct_field_offset_uses_full_inner_size() {
    // InnerNested: u8(1) + u16(2) = 3 bytes
    // OuterNested: inner at offset 0, tail(f32) at offset 3, total = 7
    match OuterNested::LAYOUT {
        Layout::Struct { fields, size, .. } => {
            let inner_size = InnerNested::LAYOUT.size();
            assert_eq!(fields[0].offset, 0);
            assert_eq!(fields[1].offset, inner_size);
            assert_eq!(size, inner_size + 4);
        }
        _ => panic!("expected Layout::Struct"),
    }
}

// [compute_macros::Element.4]
#[test]
fn write_stores_each_field_at_its_offset() {
    let v = Multi {
        a: 1.0_f32,
        b: 42_u32,
        c: -7_i16,
    };
    let mut bytes = vec![0u8; Multi::LAYOUT.size()];
    v.write(&mut bytes);

    let a: [u8; 4] = bytes[0..4].try_into().unwrap();
    assert_eq!(f32::from_le_bytes(a), 1.0_f32);

    let b: [u8; 4] = bytes[4..8].try_into().unwrap();
    assert_eq!(u32::from_le_bytes(b), 42_u32);

    let c: [u8; 2] = bytes[8..10].try_into().unwrap();
    assert_eq!(i16::from_le_bytes(c), -7_i16);
}

// [compute_macros::Element.4]
#[test]
fn read_loads_each_field_from_its_offset() {
    let mut bytes = [0u8; 10];
    bytes[0..4].copy_from_slice(&1.5_f32.to_le_bytes());
    bytes[4..8].copy_from_slice(&999_u32.to_le_bytes());
    bytes[8..10].copy_from_slice(&(-3_i16).to_le_bytes());

    let v = Multi::read(&bytes);
    assert_eq!(v.a, 1.5_f32);
    assert_eq!(v.b, 999_u32);
    assert_eq!(v.c, -3_i16);
}

// [compute_macros::Element.4]
#[test]
fn write_read_roundtrip() {
    let original = Multi {
        a: 3.14_f32,
        b: 1_000_000_u32,
        c: -50_i16,
    };
    let mut bytes = vec![0u8; Multi::LAYOUT.size()];
    original.write(&mut bytes);
    assert_eq!(Multi::read(&bytes), original);
}

// [compute_macros::Element.4]
#[test]
fn nested_struct_write_read_roundtrip() {
    let original = OuterNested {
        inner: InnerNested { x: 200, y: 1000 },
        tail: -1.5_f32,
    };
    let mut bytes = vec![0u8; OuterNested::LAYOUT.size()];
    original.write(&mut bytes);
    assert_eq!(OuterNested::read(&bytes), original);
}

// [compute_macros::Element.4]
#[test]
fn write_does_not_touch_bytes_outside_field_regions() {
    // Only the first 10 bytes should be touched for Multi; extra bytes stay zero
    let v = Multi {
        a: 0.0_f32,
        b: 0_u32,
        c: 0_i16,
    };
    let mut bytes = vec![0xffu8; 20];
    v.write(&mut bytes[..10]);
    // The bytes at positions [0..10] are now overwritten by write()
    // We verify the values are correct at offsets
    let a: [u8; 4] = bytes[0..4].try_into().unwrap();
    assert_eq!(f32::from_le_bytes(a), 0.0_f32);
    let b: [u8; 4] = bytes[4..8].try_into().unwrap();
    assert_eq!(u32::from_le_bytes(b), 0_u32);
    let c: [u8; 2] = bytes[8..10].try_into().unwrap();
    assert_eq!(i16::from_le_bytes(c), 0_i16);
    // bytes after offset 10 untouched
    assert!(bytes[10..].iter().all(|&b| b == 0xff));
}
