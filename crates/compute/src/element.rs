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
        match self {
            ScalarKind::Bool | ScalarKind::U8 | ScalarKind::I8 => 1,
            ScalarKind::U16 | ScalarKind::I16 => 2,
            ScalarKind::U32 | ScalarKind::I32 | ScalarKind::F32 => 4,
            ScalarKind::U64 | ScalarKind::I64 | ScalarKind::F64 => 8,
        }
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
        match self {
            Layout::Scalar(k) => k.size(),
            Layout::Vector(k, n) => k.size() * n,
            Layout::Matrix(k, n) => k.size() * n * n,
            Layout::Quaternion(k) => k.size() * 4,
            Layout::Complex(k) => k.size() * 2,
            Layout::Struct { size, .. } => *size,
        }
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

fn read_component<E: Element>(bytes: &[u8], stride: usize, index: usize) -> E {
    E::read(&bytes[index * stride..(index + 1) * stride])
}

macro_rules! build_element {
    ($v:ident, $bytes:ident, $stride:ident, 2) => {
        $v {
            x: read_component($bytes, $stride, 0),
            y: read_component($bytes, $stride, 1),
        }
    };
    ($v:ident, $bytes:ident, $stride:ident, 3) => {
        $v {
            x: read_component($bytes, $stride, 0),
            y: read_component($bytes, $stride, 1),
            z: read_component($bytes, $stride, 2),
        }
    };
    ($v:ident, $bytes:ident, $stride:ident, 4) => {
        $v {
            x: read_component($bytes, $stride, 0),
            y: read_component($bytes, $stride, 1),
            z: read_component($bytes, $stride, 2),
            w: read_component($bytes, $stride, 3),
        }
    };
}

macro_rules! write_components {
    ($self:ident, $bytes:ident, $stride:ident, 2) => {
        $self.x.write(&mut $bytes[0..$stride]);
        $self.y.write(&mut $bytes[$stride..2 * $stride]);
    };
    ($self:ident, $bytes:ident, $stride:ident, 3) => {
        $self.x.write(&mut $bytes[0..$stride]);
        $self.y.write(&mut $bytes[$stride..2 * $stride]);
        $self.z.write(&mut $bytes[2 * $stride..3 * $stride]);
    };
    ($self:ident, $bytes:ident, $stride:ident, 4) => {
        $self.x.write(&mut $bytes[0..$stride]);
        $self.y.write(&mut $bytes[$stride..2 * $stride]);
        $self.z.write(&mut $bytes[2 * $stride..3 * $stride]);
        $self.w.write(&mut $bytes[3 * $stride..4 * $stride]);
    };
}

macro_rules! composite_write_body {
    ($self:ident, $bytes:ident, Quaternion) => {{
        let s = T::KIND.size();
        assert!($bytes.len() >= 4 * s, "buffer too short");
        $self.x.write(&mut $bytes[0..s]);
        $self.y.write(&mut $bytes[s..2 * s]);
        $self.z.write(&mut $bytes[2 * s..3 * s]);
        $self.w.write(&mut $bytes[3 * s..4 * s]);
    }};
    ($self:ident, $bytes:ident, Complex) => {{
        let s = T::KIND.size();
        assert!($bytes.len() >= 2 * s, "buffer too short");
        $self.re.write(&mut $bytes[0..s]);
        $self.im.write(&mut $bytes[s..2 * s]);
    }};
}

macro_rules! composite_read_body {
    ($v:ident, $bytes:ident, Quaternion) => {{
        let s = T::KIND.size();
        assert!($bytes.len() >= 4 * s, "buffer too short");
        $v {
            x: read_component($bytes, s, 0),
            y: read_component($bytes, s, 1),
            z: read_component($bytes, s, 2),
            w: read_component($bytes, s, 3),
        }
    }};
    ($v:ident, $bytes:ident, Complex) => {{
        let s = T::KIND.size();
        assert!($bytes.len() >= 2 * s, "buffer too short");
        $v {
            re: read_component($bytes, s, 0),
            im: read_component($bytes, s, 1),
        }
    }};
}

macro_rules! scalar_element {
    (bool => Bool) => {
        impl Element for bool {
            const LAYOUT: Layout = Layout::Scalar(ScalarKind::Bool);

            fn write(self, bytes: &mut [u8]) {
                assert!(bytes.len() >= 1, "buffer too short");
                bytes[0] = self as u8;
            }

            fn read(bytes: &[u8]) -> Self {
                assert!(bytes.len() >= 1, "buffer too short");
                bytes[0] != 0
            }
        }

        impl ScalarElement for bool {
            const KIND: ScalarKind = ScalarKind::Bool;
        }
    };
    ($($t:ty => $kind:ident)*) => {$(
        impl Element for $t {
            const LAYOUT: Layout = Layout::Scalar(ScalarKind::$kind);

            fn write(self, bytes: &mut [u8]) {
                let b = self.to_le_bytes();
                assert!(bytes.len() >= b.len(), "buffer too short");
                bytes[..b.len()].copy_from_slice(&b);
            }

            fn read(bytes: &[u8]) -> Self {
                let s = ::core::mem::size_of::<Self>();
                assert!(bytes.len() >= s, "buffer too short");
                Self::from_le_bytes(bytes[..s].try_into().unwrap())
            }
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
    ($($v:ident => $layout:ident $dim:tt)*) => {$(
        impl<T: ScalarElement> Element for $v<T> {
            const LAYOUT: Layout = Layout::$layout(T::KIND, $dim);

            fn write(self, bytes: &mut [u8]) {
                let stride = Self::LAYOUT.size() / $dim;
                assert!(bytes.len() >= Self::LAYOUT.size(), "buffer too short");
                write_components!(self, bytes, stride, $dim);
            }

            fn read(bytes: &[u8]) -> Self {
                let stride = Self::LAYOUT.size() / $dim;
                assert!(bytes.len() >= Self::LAYOUT.size(), "buffer too short");
                build_element!($v, bytes, stride, $dim)
            }
        }
    )*};
}

vector_element!(Vec2 => Vector 2 Vec3 => Vector 3 Vec4 => Vector 4);
vector_element!(Mat2x2 => Matrix 2 Mat3x3 => Matrix 3 Mat4x4 => Matrix 4);

macro_rules! composite_element {
    ($($v:ident => $layout:ident)*) => {$(
        impl<T: ScalarElement> Element for $v<T> {
            const LAYOUT: Layout = Layout::$layout(T::KIND);

            fn write(self, bytes: &mut [u8]) {
                composite_write_body!(self, bytes, $layout);
            }

            fn read(bytes: &[u8]) -> Self {
                composite_read_body!($v, bytes, $layout)
            }
        }
    )*};
}

composite_element!(Quat => Quaternion Complex => Complex);
