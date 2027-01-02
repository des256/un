use crate::{Dim, Error, Layout, ScalarKind, Shape, Size, SizeId, store::Digest};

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
        match self {
            Intrinsic::ClampGl => "clamp_gl",
            Intrinsic::Abs => "abs",
            Intrinsic::Sign => "sign",
            Intrinsic::IsNegative => "is_negative",
            Intrinsic::Copysign => "copysign",
            Intrinsic::CountOnes => "count_ones",
            Intrinsic::LeadingZeros => "leading_zeros",
            Intrinsic::TrailingZeros => "trailing_zeros",
            Intrinsic::ReverseBits => "reverse_bits",
            Intrinsic::SwapBytes => "swap_bytes",
            Intrinsic::RotateLeft => "rotate_left",
            Intrinsic::RotateRight => "rotate_right",
            Intrinsic::ExtractBits => "extract_bits",
            Intrinsic::InsertBits => "insert_bits",
            Intrinsic::CheckedAdd => "checked_add",
            Intrinsic::CheckedSub => "checked_sub",
            Intrinsic::CheckedMul => "checked_mul",
            Intrinsic::CheckedDiv => "checked_div",
            Intrinsic::CheckedRem => "checked_rem",
            Intrinsic::WrappingAdd => "wrapping_add",
            Intrinsic::WrappingSub => "wrapping_sub",
            Intrinsic::WrappingMul => "wrapping_mul",
            Intrinsic::SaturatingAdd => "saturating_add",
            Intrinsic::SaturatingSub => "saturating_sub",
            Intrinsic::SaturatingMul => "saturating_mul",
            Intrinsic::OverflowingAdd => "overflowing_add",
            Intrinsic::OverflowingSub => "overflowing_sub",
            Intrinsic::OverflowingMul => "overflowing_mul",
            Intrinsic::Pow => "pow",
            Intrinsic::DivEuclid => "div_euclid",
            Intrinsic::RemEuclid => "rem_euclid",
            Intrinsic::Ilog2 => "ilog2",
            Intrinsic::Isqrt => "isqrt",
            Intrinsic::Min => "min",
            Intrinsic::Max => "max",
            Intrinsic::Clamp => "clamp",
            Intrinsic::IsNan => "is_nan",
            Intrinsic::IsInfinite => "is_infinite",
            Intrinsic::IsFinite => "is_finite",
            Intrinsic::ToBits => "to_bits",
            Intrinsic::FromBits => "from_bits",
            Intrinsic::Floor => "floor",
            Intrinsic::Ceil => "ceil",
            Intrinsic::Round => "round",
            Intrinsic::RoundEven => "round_even",
            Intrinsic::Trunc => "trunc",
            Intrinsic::Fract => "fract",
            Intrinsic::FractGl => "fract_gl",
            Intrinsic::Modulo => "modulo",
            Intrinsic::Sqrt => "sqrt",
            Intrinsic::InverseSqrt => "inverse_sqrt",
            Intrinsic::Cbrt => "cbrt",
            Intrinsic::Recip => "recip",
            Intrinsic::Powi => "powi",
            Intrinsic::Powf => "powf",
            Intrinsic::Exp => "exp",
            Intrinsic::Exp2 => "exp2",
            Intrinsic::ExpM1 => "exp_m1",
            Intrinsic::Ln => "ln",
            Intrinsic::Log2 => "log2",
            Intrinsic::Log10 => "log10",
            Intrinsic::Ln1p => "ln_1p",
            Intrinsic::Sin => "sin",
            Intrinsic::Cos => "cos",
            Intrinsic::Tan => "tan",
            Intrinsic::Asin => "asin",
            Intrinsic::Acos => "acos",
            Intrinsic::Atan => "atan",
            Intrinsic::Atan2 => "atan2",
            Intrinsic::SinCos => "sin_cos",
            Intrinsic::Sinh => "sinh",
            Intrinsic::Cosh => "cosh",
            Intrinsic::Tanh => "tanh",
            Intrinsic::Asinh => "asinh",
            Intrinsic::Acosh => "acosh",
            Intrinsic::Atanh => "atanh",
            Intrinsic::ToRadians => "to_radians",
            Intrinsic::ToDegrees => "to_degrees",
            Intrinsic::MulAdd => "mul_add",
            Intrinsic::Hypot => "hypot",
            Intrinsic::Mix => "mix",
            Intrinsic::Step => "step",
            Intrinsic::Smoothstep => "smoothstep",
            Intrinsic::Saturate => "saturate",
            Intrinsic::Splat => "splat",
            Intrinsic::Dot => "dot",
            Intrinsic::LengthSquared => "length_squared",
            Intrinsic::DistanceSquared => "distance_squared",
            Intrinsic::MinElement => "min_element",
            Intrinsic::MaxElement => "max_element",
            Intrinsic::ElementSum => "element_sum",
            Intrinsic::ElementProduct => "element_product",
            Intrinsic::EqMask => "eq_mask",
            Intrinsic::NeMask => "ne_mask",
            Intrinsic::LtMask => "lt_mask",
            Intrinsic::LeMask => "le_mask",
            Intrinsic::GtMask => "gt_mask",
            Intrinsic::GeMask => "ge_mask",
            Intrinsic::Select => "select",
            Intrinsic::Length => "length",
            Intrinsic::Distance => "distance",
            Intrinsic::Normalize => "normalize",
            Intrinsic::TryNormalize => "try_normalize",
            Intrinsic::Reflect => "reflect",
            Intrinsic::Refract => "refract",
            Intrinsic::FaceForward => "face_forward",
            Intrinsic::ProjectOnto => "project_onto",
            Intrinsic::RejectFrom => "reject_from",
            Intrinsic::AngleBetween => "angle_between",
            Intrinsic::Extend => "extend",
            Intrinsic::Truncate => "truncate",
            Intrinsic::Cross => "cross",
            Intrinsic::Transpose => "transpose",
            Intrinsic::Determinant => "determinant",
            Intrinsic::Row => "row",
            Intrinsic::FromDiagonal => "from_diagonal",
            Intrinsic::Diagonal => "diagonal",
            Intrinsic::Trace => "trace",
            Intrinsic::MulElements => "mul_elements",
            Intrinsic::Outer => "outer",
            Intrinsic::FromAngle => "from_angle",
            Intrinsic::FromMat2x2 => "from_mat2x2",
            Intrinsic::ToMat2x2 => "to_mat2x2",
            Intrinsic::FromMat3x3 => "from_mat3x3",
            Intrinsic::ToMat3x3 => "to_mat3x3",
            Intrinsic::FromTranslation => "from_translation",
            Intrinsic::FromScale => "from_scale",
            Intrinsic::FromRotationX => "from_rotation_x",
            Intrinsic::FromRotationY => "from_rotation_y",
            Intrinsic::FromRotationZ => "from_rotation_z",
            Intrinsic::FromAxisAngle => "from_axis_angle",
            Intrinsic::FromQuat => "from_quat",
            Intrinsic::ToQuat => "to_quat",
            Intrinsic::LookAt => "look_at",
            Intrinsic::Perspective => "perspective",
            Intrinsic::Orthographic => "orthographic",
            Intrinsic::FromVec4 => "from_vec4",
            Intrinsic::ToVec4 => "to_vec4",
            Intrinsic::ToAxisAngle => "to_axis_angle",
            Intrinsic::ToMat4x4 => "to_mat4x4",
            Intrinsic::Conj => "conj",
            Intrinsic::Inverse => "inverse",
            Intrinsic::Lerp => "lerp",
            Intrinsic::Slerp => "slerp",
            Intrinsic::FromPolar => "from_polar",
            Intrinsic::ToPolar => "to_polar",
            Intrinsic::AbsSquared => "abs_squared",
            Intrinsic::Arg => "arg",
        }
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
        self.params.len() + self.steps.iter().map(|s| s.outputs.len()).sum::<usize>()
    }

    pub fn value_type(&self, value: ValueId) -> Option<Type> {
        let idx = value.0 as usize;
        if idx < self.params.len() {
            return Some(self.params[idx].clone());
        }
        let mut base = self.params.len();
        for step in &self.steps {
            let end = base + step.outputs.len();
            if idx < end {
                return Some(step.outputs[idx - base].clone());
            }
            base = end;
        }
        None
    }

    pub fn check(&self) -> Result<(), Error> {
        let region_count = self.regions.len();
        let mut available = self.params.len();

        for (idx, step) in self.steps.iter().enumerate() {
            for &input in &step.inputs {
                if (input.0 as usize) >= available {
                    return Err(Error::Malformed { step: idx });
                }
            }
            if (step.region.0 as usize) >= region_count {
                return Err(Error::Malformed { step: idx });
            }
            if !arity_ok(step) {
                return Err(Error::Malformed { step: idx });
            }
            for f in &step.functions {
                f.check().map_err(|_| Error::Malformed { step: idx })?;
            }
            available += step.outputs.len();
        }

        for &result in &self.results {
            if (result.0 as usize) >= available {
                return Err(Error::Malformed {
                    step: self.steps.len(),
                });
            }
        }

        Ok(())
    }

    pub fn digest(&self) -> Digest {
        let mut buf = Vec::new();
        write_function(&mut buf, self);
        Digest::of(&buf)
    }
}

fn arity_ok(step: &Step) -> bool {
    let ni = step.inputs.len();
    let no = step.outputs.len();
    let nf = step.functions.len();
    match &step.op {
        Op::Literal(_) => ni == 0 && no == 1 && nf == 0,
        Op::Unary(_) => ni == 1 && no == 1 && nf == 0,
        Op::Binary(_) => ni == 2 && no == 1 && nf == 0,
        Op::Select => ni == 3 && no == 1 && nf == 0,
        Op::Field(_) => ni == 1 && no == 1 && nf == 0,
        Op::Construct => no == 1 && nf == 0,
        Op::Intrinsic(_) => (no == 1 || no == 2) && nf == 0,
        Op::Constant(_) => ni == 0 && no == 1 && nf == 0,
        Op::Map => nf == 1 && ni >= 1 && no >= 1,
        Op::Conv(_) => ni == 2 && no == 1 && nf == 0,
        Op::If => nf == 2,
        Op::Loop => nf == 1,
    }
}

// ─── Digest serialization ─────────────────────────────────────────────────────

fn wu64(buf: &mut Vec<u8>, v: u64) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn wusize(buf: &mut Vec<u8>, v: usize) {
    wu64(buf, v as u64);
}

fn wstr(buf: &mut Vec<u8>, s: &str) {
    wusize(buf, s.len());
    buf.extend_from_slice(s.as_bytes());
}

fn wbool(buf: &mut Vec<u8>, v: bool) {
    buf.push(v as u8);
}

fn write_scalar_kind(buf: &mut Vec<u8>, k: ScalarKind) {
    buf.push(match k {
        ScalarKind::Bool => 0,
        ScalarKind::U8 => 1,
        ScalarKind::U16 => 2,
        ScalarKind::U32 => 3,
        ScalarKind::U64 => 4,
        ScalarKind::I8 => 5,
        ScalarKind::I16 => 6,
        ScalarKind::I32 => 7,
        ScalarKind::I64 => 8,
        ScalarKind::F32 => 9,
        ScalarKind::F64 => 10,
    });
}

fn write_layout(buf: &mut Vec<u8>, layout: &Layout) {
    match layout {
        Layout::Scalar(k) => {
            buf.push(0);
            write_scalar_kind(buf, *k);
        }
        Layout::Vector(k, dim) => {
            buf.push(1);
            write_scalar_kind(buf, *k);
            wusize(buf, *dim);
        }
        Layout::Matrix(k, dim) => {
            buf.push(2);
            write_scalar_kind(buf, *k);
            wusize(buf, *dim);
        }
        Layout::Quaternion(k) => {
            buf.push(3);
            write_scalar_kind(buf, *k);
        }
        Layout::Complex(k) => {
            buf.push(4);
            write_scalar_kind(buf, *k);
        }
        Layout::Struct { name, size, fields } => {
            buf.push(5);
            wstr(buf, name);
            wusize(buf, *size);
            wusize(buf, fields.len());
            for field in *fields {
                wstr(buf, field.name);
                wusize(buf, field.offset);
                write_layout(buf, field.layout);
            }
        }
    }
}

fn write_dim(buf: &mut Vec<u8>, dim: &Dim) {
    match dim {
        Dim::Fixed(v) => {
            buf.push(0);
            wusize(buf, *v);
        }
        Dim::Size(SizeId(id)) => {
            buf.push(1);
            wu64(buf, *id as u64);
        }
        Dim::Add(a, b) => {
            buf.push(2);
            write_dim(buf, a);
            write_dim(buf, b);
        }
        Dim::Sub(a, b) => {
            buf.push(3);
            write_dim(buf, a);
            write_dim(buf, b);
        }
        Dim::Mul(a, b) => {
            buf.push(4);
            write_dim(buf, a);
            write_dim(buf, b);
        }
        Dim::Div(a, b) => {
            buf.push(5);
            write_dim(buf, a);
            write_dim(buf, b);
        }
    }
}

fn write_shape(buf: &mut Vec<u8>, shape: &Shape) {
    wusize(buf, shape.0.len());
    for dim in &shape.0 {
        write_dim(buf, dim);
    }
}

fn write_type(buf: &mut Vec<u8>, ty: &Type) {
    match ty {
        Type::Element(layout) => {
            buf.push(0);
            write_layout(buf, layout);
        }
        Type::Tensor(layout, shape) => {
            buf.push(1);
            write_layout(buf, layout);
            write_shape(buf, shape);
        }
    }
}

fn write_literal(buf: &mut Vec<u8>, lit: &Literal) {
    match lit {
        Literal::Bool(v) => {
            buf.push(0);
            wbool(buf, *v);
        }
        Literal::Int(v) => {
            buf.push(1);
            buf.extend_from_slice(&v.to_le_bytes());
        }
        Literal::Uint(v) => {
            buf.push(2);
            wu64(buf, *v);
        }
        Literal::Float(v) => {
            buf.push(3);
            buf.extend_from_slice(&v.to_le_bytes());
        }
    }
}

fn write_unary_op(buf: &mut Vec<u8>, op: UnaryOp) {
    buf.push(match op {
        UnaryOp::Neg => 0,
        UnaryOp::Not => 1,
    });
}

fn write_binary_op(buf: &mut Vec<u8>, op: BinaryOp) {
    buf.push(match op {
        BinaryOp::Add => 0,
        BinaryOp::Sub => 1,
        BinaryOp::Mul => 2,
        BinaryOp::Div => 3,
        BinaryOp::Rem => 4,
        BinaryOp::Eq => 5,
        BinaryOp::Ne => 6,
        BinaryOp::Lt => 7,
        BinaryOp::Le => 8,
        BinaryOp::Gt => 9,
        BinaryOp::Ge => 10,
        BinaryOp::And => 11,
        BinaryOp::Or => 12,
        BinaryOp::BitAnd => 13,
        BinaryOp::BitOr => 14,
        BinaryOp::BitXor => 15,
        BinaryOp::Shl => 16,
        BinaryOp::Shr => 17,
    });
}

fn write_intrinsic(buf: &mut Vec<u8>, intr: Intrinsic) {
    wusize(buf, intr as usize);
}

fn write_digest(buf: &mut Vec<u8>, d: &Digest) {
    buf.extend_from_slice(&d.0);
}

fn write_conv(buf: &mut Vec<u8>, conv: &Conv) {
    wusize(buf, conv.stride.len());
    for &s in &conv.stride {
        wusize(buf, s);
    }
    wusize(buf, conv.padding.len());
    for &p in &conv.padding {
        wusize(buf, p);
    }
}

fn write_op(buf: &mut Vec<u8>, op: &Op) {
    match op {
        Op::Literal(lit) => {
            buf.push(0);
            write_literal(buf, lit);
        }
        Op::Unary(uop) => {
            buf.push(1);
            write_unary_op(buf, *uop);
        }
        Op::Binary(bop) => {
            buf.push(2);
            write_binary_op(buf, *bop);
        }
        Op::Select => {
            buf.push(3);
        }
        Op::Field(idx) => {
            buf.push(4);
            wusize(buf, *idx);
        }
        Op::Construct => {
            buf.push(5);
        }
        Op::Intrinsic(intr) => {
            buf.push(6);
            write_intrinsic(buf, *intr);
        }
        Op::Constant(d) => {
            buf.push(7);
            write_digest(buf, d);
        }
        Op::Map => {
            buf.push(8);
        }
        Op::Conv(conv) => {
            buf.push(9);
            write_conv(buf, conv);
        }
        Op::If => {
            buf.push(10);
        }
        Op::Loop => {
            buf.push(11);
        }
    }
}

fn write_step(buf: &mut Vec<u8>, step: &Step) {
    write_op(buf, &step.op);
    wusize(buf, step.inputs.len());
    for &ValueId(id) in &step.inputs {
        wu64(buf, id as u64);
    }
    wusize(buf, step.outputs.len());
    for ty in &step.outputs {
        write_type(buf, ty);
    }
    wusize(buf, step.functions.len());
    for f in &step.functions {
        write_function(buf, f);
    }
    wu64(buf, step.region.0 as u64);
}

fn write_licence(buf: &mut Vec<u8>, licence: &Licence) {
    match licence {
        Licence::Exact => {
            buf.push(0);
        }
        Licence::Reorderable => {
            buf.push(1);
        }
        Licence::Quant { calibration } => {
            buf.push(2);
            wstr(buf, calibration);
        }
    }
}

fn write_region(buf: &mut Vec<u8>, region: &Region) {
    wstr(buf, &region.name);
    write_licence(buf, &region.licence);
    match region.parent {
        None => buf.push(0),
        Some(RegionId(id)) => {
            buf.push(1);
            wu64(buf, id as u64);
        }
    }
}

fn write_size_info(buf: &mut Vec<u8>, size: &Size) {
    wstr(buf, &size.name);
    wusize(buf, size.min);
    wusize(buf, size.max);
}

fn write_function(buf: &mut Vec<u8>, f: &Function) {
    // name excluded per digest.1
    wusize(buf, f.params.len());
    for ty in &f.params {
        write_type(buf, ty);
    }
    wusize(buf, f.steps.len());
    for step in &f.steps {
        write_step(buf, step);
    }
    wusize(buf, f.results.len());
    for &ValueId(id) in &f.results {
        wu64(buf, id as u64);
    }
    wusize(buf, f.regions.len());
    for region in &f.regions {
        write_region(buf, region);
    }
    wusize(buf, f.sizes.len());
    for size in &f.sizes {
        write_size_info(buf, size);
    }
}
