use num::{Complex, Mat2x2, Mat3x3, Mat4x4, Quat, Vec2, Vec3, Vec4};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ScalarKind {
    Bool,
    U8,
    U16,
    U32,
    U64,
    I8,
    I16,
    I32,
    I64,
    F32,
    F64,
}

impl ScalarKind {
    pub fn size(self) -> usize {
        todo!()
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Field {
    pub name: &'static str,
    pub offset: usize,
    pub layout: &'static Layout,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Layout {
    Scalar(ScalarKind),
    Vector(ScalarKind, usize),
    Matrix(ScalarKind, usize),
    Quaternion(ScalarKind),
    Complex(ScalarKind),
    Struct {
        name: &'static str,
        size: usize,
        fields: &'static [Field],
    },
}

impl Layout {
    pub fn size(&self) -> usize {
        todo!()
    }
}

pub trait Element: Copy + 'static {
    const LAYOUT: Layout;

    fn write(self, bytes: &mut [u8]);

    fn read(bytes: &[u8]) -> Self;
}

pub trait ScalarElement: Element {
    const KIND: ScalarKind;
}

macro_rules! scalar_element {
    ($($t:ty => $kind:ident)*) => {$(
        impl Element for $t {
            const LAYOUT: Layout = Layout::Scalar(ScalarKind::$kind);

            fn write(self, bytes: &mut [u8]) { todo!() }

            fn read(bytes: &[u8]) -> Self { todo!() }
        }

        impl ScalarElement for $t {
            const KIND: ScalarKind = ScalarKind::$kind;
        }
    )*};
}

scalar_element!(bool => Bool);
scalar_element!(u8 => U8 u16 => U16 u32 => U32 u64 => U64);
scalar_element!(i8 => I8 i16 => I16 i32 => I32 i64 => I64);
scalar_element!(f32 => F32 f64 => F64);

macro_rules! vector_element {
    ($($v:ident => $layout:ident $dim:literal)*) => {$(
        impl<T: ScalarElement> Element for $v<T> {
            const LAYOUT: Layout = Layout::$layout(T::KIND, $dim);

            fn write(self, bytes: &mut [u8]) { todo!() }

            fn read(bytes: &[u8]) -> Self { todo!() }
        }
    )*};
}

vector_element!(Vec2 => Vector 2 Vec3 => Vector 3 Vec4 => Vector 4);
vector_element!(Mat2x2 => Matrix 2 Mat3x3 => Matrix 3 Mat4x4 => Matrix 4);

macro_rules! composite_element {
    ($($v:ident => $layout:ident)*) => {$(
        impl<T: ScalarElement> Element for $v<T> {
            const LAYOUT: Layout = Layout::$layout(T::KIND);

            fn write(self, bytes: &mut [u8]) { todo!() }

            fn read(bytes: &[u8]) -> Self { todo!() }
        }
    )*};
}

composite_element!(Quat => Quaternion Complex => Complex);
