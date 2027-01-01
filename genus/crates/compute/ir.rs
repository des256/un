use crate::{Error, Layout, Shape, Size, store::Digest};

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct ValueId(pub u32);

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct RegionId(pub u32);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Type {
    Element(Layout),
    Tensor(Layout, Shape),
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Literal {
    Bool(bool),
    Int(i64),
    Uint(u64),
    Float(f64),
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Intrinsic {
    ClampGl,
    Abs,
    Sign,
    IsNegative,
    Copysign,
    CountOnes,
    LeadingZeros,
    TrailingZeros,
    ReverseBits,
    SwapBytes,
    RotateLeft,
    RotateRight,
    ExtractBits,
    InsertBits,
    CheckedAdd,
    CheckedSub,
    CheckedMul,
    CheckedDiv,
    CheckedRem,
    WrappingAdd,
    WrappingSub,
    WrappingMul,
    SaturatingAdd,
    SaturatingSub,
    SaturatingMul,
    OverflowingAdd,
    OverflowingSub,
    OverflowingMul,
    Pow,
    DivEuclid,
    RemEuclid,
    Ilog2,
    Isqrt,
    Min,
    Max,
    Clamp,
    IsNan,
    IsInfinite,
    IsFinite,
    ToBits,
    FromBits,
    Floor,
    Ceil,
    Round,
    RoundEven,
    Trunc,
    Fract,
    FractGl,
    Modulo,
    Sqrt,
    InverseSqrt,
    Cbrt,
    Recip,
    Powi,
    Powf,
    Exp,
    Exp2,
    ExpM1,
    Ln,
    Log2,
    Log10,
    Ln1p,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Atan2,
    SinCos,
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
    ToRadians,
    ToDegrees,
    MulAdd,
    Hypot,
    Mix,
    Step,
    Smoothstep,
    Saturate,
    Splat,
    Dot,
    LengthSquared,
    DistanceSquared,
    MinElement,
    MaxElement,
    ElementSum,
    ElementProduct,
    EqMask,
    NeMask,
    LtMask,
    LeMask,
    GtMask,
    GeMask,
    Select,
    Length,
    Distance,
    Normalize,
    TryNormalize,
    Reflect,
    Refract,
    FaceForward,
    ProjectOnto,
    RejectFrom,
    AngleBetween,
    Extend,
    Truncate,
    Cross,
    Transpose,
    Determinant,
    Row,
    FromDiagonal,
    Diagonal,
    Trace,
    MulElements,
    Outer,
    FromAngle,
    FromMat2x2,
    ToMat2x2,
    FromMat3x3,
    ToMat3x3,
    FromTranslation,
    FromScale,
    FromRotationX,
    FromRotationY,
    FromRotationZ,
    FromAxisAngle,
    FromQuat,
    ToQuat,
    LookAt,
    Perspective,
    Orthographic,
    FromVec4,
    ToVec4,
    ToAxisAngle,
    ToMat4x4,
    Conj,
    Inverse,
    Lerp,
    Slerp,
    FromPolar,
    ToPolar,
    AbsSquared,
    Arg,
}

impl Intrinsic {
    pub fn name(self) -> &'static str {
        todo!()
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Conv {
    pub stride: Vec<usize>,
    pub padding: Vec<usize>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Op {
    Literal(Literal),
    Unary(UnaryOp),
    Binary(BinaryOp),
    Select,
    Field(usize),
    Construct,
    Intrinsic(Intrinsic),
    Constant(Digest),
    Map,
    Conv(Conv),
    If,
    Loop,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Step {
    pub op: Op,
    pub inputs: Vec<ValueId>,
    pub outputs: Vec<Type>,
    pub functions: Vec<Function>,
    pub region: RegionId,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Licence {
    Exact,
    Reorderable,
    Quant { calibration: String },
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Region {
    pub name: String,
    pub licence: Licence,
    pub parent: Option<RegionId>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Function {
    pub name: String,
    pub params: Vec<Type>,
    pub steps: Vec<Step>,
    pub results: Vec<ValueId>,
    pub regions: Vec<Region>,
    pub sizes: Vec<Size>,
}

impl Function {
    pub const ROOT: RegionId = RegionId(0);

    pub fn value_count(&self) -> usize {
        todo!()
    }

    pub fn value_type(&self, value: ValueId) -> Option<Type> {
        todo!()
    }

    pub fn check(&self) -> Result<(), Error> {
        todo!()
    }

    pub fn digest(&self) -> Digest {
        todo!()
    }
}
