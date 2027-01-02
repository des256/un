use {
    crate::{
        Element, Layout, ScalarElement, ScalarKind,
        ir::{Function, Intrinsic, Literal, Op, Type, UnaryOp, ValueId},
        record::{Place, Recorder},
    },
    std::{cell::RefCell, marker::PhantomData},
};

// ─── helpers ──────────────────────────────────────────────────────────────────

fn scalar_to_literal<T: ScalarElement>(value: T) -> Literal {
    let mut buf = [0u8; 8];
    value.write(&mut buf[..T::LAYOUT.size()]);
    literal_from_bytes(T::KIND, &buf[..T::LAYOUT.size()])
}

fn literal_from_bytes(kind: ScalarKind, bytes: &[u8]) -> Literal {
    match kind {
        ScalarKind::Bool => Literal::Bool(bytes[0] != 0),
        ScalarKind::I8 => Literal::Int(i8::from_le_bytes([bytes[0]]) as i64),
        ScalarKind::I16 => Literal::Int(i16::from_le_bytes(bytes[..2].try_into().unwrap()) as i64),
        ScalarKind::I32 => Literal::Int(i32::from_le_bytes(bytes[..4].try_into().unwrap()) as i64),
        ScalarKind::I64 => Literal::Int(i64::from_le_bytes(bytes[..8].try_into().unwrap())),
        ScalarKind::U8 => Literal::Uint(bytes[0] as u64),
        ScalarKind::U16 => Literal::Uint(u16::from_le_bytes(bytes[..2].try_into().unwrap()) as u64),
        ScalarKind::U32 => Literal::Uint(u32::from_le_bytes(bytes[..4].try_into().unwrap()) as u64),
        ScalarKind::U64 => Literal::Uint(u64::from_le_bytes(bytes[..8].try_into().unwrap())),
        ScalarKind::F32 => {
            Literal::Float(f32::from_le_bytes(bytes[..4].try_into().unwrap()) as f64)
        }
        ScalarKind::F64 => Literal::Float(f64::from_le_bytes(bytes[..8].try_into().unwrap())),
    }
}

fn component_count(layout: &Layout) -> usize {
    match layout {
        Layout::Scalar(_) => 0,
        Layout::Vector(_, n) => *n,
        Layout::Matrix(_, n) => *n,
        Layout::Quaternion(_) => 4,
        Layout::Complex(_) => 2,
        Layout::Struct { fields, .. } => fields.len(),
    }
}

fn intrinsic_arity(intr: Intrinsic) -> usize {
    match intr {
        // arity 1: zero extra args beyond self, or single-arg constructors
        Intrinsic::Abs
        | Intrinsic::Sign
        | Intrinsic::IsNegative
        | Intrinsic::CountOnes
        | Intrinsic::LeadingZeros
        | Intrinsic::TrailingZeros
        | Intrinsic::ReverseBits
        | Intrinsic::SwapBytes
        | Intrinsic::Ilog2
        | Intrinsic::Isqrt
        | Intrinsic::IsNan
        | Intrinsic::IsInfinite
        | Intrinsic::IsFinite
        | Intrinsic::ToBits
        | Intrinsic::FromBits
        | Intrinsic::Floor
        | Intrinsic::Ceil
        | Intrinsic::Round
        | Intrinsic::RoundEven
        | Intrinsic::Trunc
        | Intrinsic::Fract
        | Intrinsic::FractGl
        | Intrinsic::Sqrt
        | Intrinsic::InverseSqrt
        | Intrinsic::Cbrt
        | Intrinsic::Recip
        | Intrinsic::Exp
        | Intrinsic::Exp2
        | Intrinsic::ExpM1
        | Intrinsic::Ln
        | Intrinsic::Log2
        | Intrinsic::Log10
        | Intrinsic::Ln1p
        | Intrinsic::Sin
        | Intrinsic::Cos
        | Intrinsic::Tan
        | Intrinsic::Asin
        | Intrinsic::Acos
        | Intrinsic::Atan
        | Intrinsic::SinCos
        | Intrinsic::Sinh
        | Intrinsic::Cosh
        | Intrinsic::Tanh
        | Intrinsic::Asinh
        | Intrinsic::Acosh
        | Intrinsic::Atanh
        | Intrinsic::ToRadians
        | Intrinsic::ToDegrees
        | Intrinsic::Saturate
        | Intrinsic::Splat
        | Intrinsic::LengthSquared
        | Intrinsic::MinElement
        | Intrinsic::MaxElement
        | Intrinsic::ElementSum
        | Intrinsic::ElementProduct
        | Intrinsic::Length
        | Intrinsic::Normalize
        | Intrinsic::TryNormalize
        | Intrinsic::Truncate
        | Intrinsic::Transpose
        | Intrinsic::Determinant
        | Intrinsic::Diagonal
        | Intrinsic::Trace
        | Intrinsic::FromDiagonal
        | Intrinsic::FromAngle
        | Intrinsic::ToMat2x2
        | Intrinsic::FromMat2x2
        | Intrinsic::ToMat3x3
        | Intrinsic::FromMat3x3
        | Intrinsic::FromTranslation
        | Intrinsic::FromScale
        | Intrinsic::FromRotationX
        | Intrinsic::FromRotationY
        | Intrinsic::FromRotationZ
        | Intrinsic::FromQuat
        | Intrinsic::ToQuat
        | Intrinsic::ToAxisAngle
        | Intrinsic::ToMat4x4
        | Intrinsic::FromVec4
        | Intrinsic::ToVec4
        | Intrinsic::Conj
        | Intrinsic::Inverse
        | Intrinsic::ToPolar
        | Intrinsic::AbsSquared
        | Intrinsic::Arg => 1,

        // arity 2: self + one arg, or two-arg constructors
        Intrinsic::Copysign
        | Intrinsic::RotateLeft
        | Intrinsic::RotateRight
        | Intrinsic::CheckedAdd
        | Intrinsic::CheckedSub
        | Intrinsic::CheckedMul
        | Intrinsic::CheckedDiv
        | Intrinsic::CheckedRem
        | Intrinsic::WrappingAdd
        | Intrinsic::WrappingSub
        | Intrinsic::WrappingMul
        | Intrinsic::SaturatingAdd
        | Intrinsic::SaturatingSub
        | Intrinsic::SaturatingMul
        | Intrinsic::OverflowingAdd
        | Intrinsic::OverflowingSub
        | Intrinsic::OverflowingMul
        | Intrinsic::Pow
        | Intrinsic::DivEuclid
        | Intrinsic::RemEuclid
        | Intrinsic::Min
        | Intrinsic::Max
        | Intrinsic::Modulo
        | Intrinsic::Powi
        | Intrinsic::Powf
        | Intrinsic::Atan2
        | Intrinsic::Hypot
        | Intrinsic::Step
        | Intrinsic::Dot
        | Intrinsic::DistanceSquared
        | Intrinsic::EqMask
        | Intrinsic::NeMask
        | Intrinsic::LtMask
        | Intrinsic::LeMask
        | Intrinsic::GtMask
        | Intrinsic::GeMask
        | Intrinsic::Distance
        | Intrinsic::Reflect
        | Intrinsic::ProjectOnto
        | Intrinsic::RejectFrom
        | Intrinsic::AngleBetween
        | Intrinsic::Extend
        | Intrinsic::Cross
        | Intrinsic::MulElements
        | Intrinsic::Outer
        | Intrinsic::FromAxisAngle
        | Intrinsic::Row
        | Intrinsic::FromPolar => 2,

        // arity 3
        Intrinsic::ClampGl
        | Intrinsic::Clamp
        | Intrinsic::ExtractBits
        | Intrinsic::MulAdd
        | Intrinsic::Mix
        | Intrinsic::Smoothstep
        | Intrinsic::Select
        | Intrinsic::Refract
        | Intrinsic::FaceForward
        | Intrinsic::LookAt
        | Intrinsic::Lerp
        | Intrinsic::Slerp => 3,

        // arity 4
        Intrinsic::InsertBits | Intrinsic::Perspective => 4,

        // arity 6
        Intrinsic::Orthographic => 6,
    }
}

// ─── Builder ─────────────────────────────────────────────────────────────────

pub struct Builder {
    recorder: RefCell<Recorder>,
}

impl Builder {
    pub fn new() -> Self {
        Builder {
            recorder: RefCell::new(Recorder::new()),
        }
    }

    pub fn param<T: Element>(&self) -> Sym<'_, T> {
        let place = self.recorder.borrow_mut().param(Type::Element(T::LAYOUT));
        Sym {
            builder: self,
            place,
            marker: PhantomData,
        }
    }

    pub fn literal<T: ScalarElement>(&self, value: T) -> Sym<'_, T> {
        let lit = scalar_to_literal(value);
        let place = self.recorder.borrow_mut().step(
            Op::Literal(lit),
            &[],
            vec![Type::Element(T::LAYOUT)],
            vec![],
        )[0];
        Sym {
            builder: self,
            place,
            marker: PhantomData,
        }
    }

    pub fn constant<T: Element>(&self, value: T) -> Sym<'_, T> {
        let mut bytes = vec![0u8; T::LAYOUT.size()];
        value.write(&mut bytes);
        let place = self.build_constant(&T::LAYOUT, &bytes);
        Sym {
            builder: self,
            place,
            marker: PhantomData,
        }
    }

    fn build_constant(&self, layout: &Layout, bytes: &[u8]) -> Place {
        match layout {
            Layout::Scalar(kind) => {
                let lit = literal_from_bytes(*kind, bytes);
                self.recorder.borrow_mut().step(
                    Op::Literal(lit),
                    &[],
                    vec![Type::Element(Layout::Scalar(*kind))],
                    vec![],
                )[0]
            }
            Layout::Vector(kind, n) => {
                let cs = kind.size();
                let comp: Vec<Place> = (0..*n)
                    .map(|i| {
                        self.build_constant(&Layout::Scalar(*kind), &bytes[i * cs..(i + 1) * cs])
                    })
                    .collect();
                self.recorder.borrow_mut().step(
                    Op::Construct,
                    &comp,
                    vec![Type::Element(Layout::Vector(*kind, *n))],
                    vec![],
                )[0]
            }
            Layout::Matrix(kind, n) => {
                let col = kind.size() * n;
                let col_layout = Layout::Vector(*kind, *n);
                let cols: Vec<Place> = (0..*n)
                    .map(|i| self.build_constant(&col_layout, &bytes[i * col..(i + 1) * col]))
                    .collect();
                self.recorder.borrow_mut().step(
                    Op::Construct,
                    &cols,
                    vec![Type::Element(Layout::Matrix(*kind, *n))],
                    vec![],
                )[0]
            }
            Layout::Quaternion(kind) => {
                let cs = kind.size();
                let comp: Vec<Place> = (0..4)
                    .map(|i| {
                        self.build_constant(&Layout::Scalar(*kind), &bytes[i * cs..(i + 1) * cs])
                    })
                    .collect();
                self.recorder.borrow_mut().step(
                    Op::Construct,
                    &comp,
                    vec![Type::Element(Layout::Quaternion(*kind))],
                    vec![],
                )[0]
            }
            Layout::Complex(kind) => {
                let cs = kind.size();
                let comp: Vec<Place> = (0..2)
                    .map(|i| {
                        self.build_constant(&Layout::Scalar(*kind), &bytes[i * cs..(i + 1) * cs])
                    })
                    .collect();
                self.recorder.borrow_mut().step(
                    Op::Construct,
                    &comp,
                    vec![Type::Element(Layout::Complex(*kind))],
                    vec![],
                )[0]
            }
            Layout::Struct { fields, .. } => {
                let field_places: Vec<Place> = fields
                    .iter()
                    .map(|f| {
                        self.build_constant(f.layout, &bytes[f.offset..f.offset + f.layout.size()])
                    })
                    .collect();
                self.recorder.borrow_mut().step(
                    Op::Construct,
                    &field_places,
                    vec![Type::Element(*layout)],
                    vec![],
                )[0]
            }
        }
    }

    pub fn construct<T: Element>(&self, fields: &[ValueId]) -> Sym<'_, T> {
        let expected = component_count(&T::LAYOUT);
        assert_eq!(
            fields.len(),
            expected,
            "wrong number of fields for construct"
        );
        let places: Vec<Place> = {
            let rec = self.recorder.borrow();
            fields.iter().map(|&v| rec.current_place(v)).collect()
        };
        let place = self.recorder.borrow_mut().step(
            Op::Construct,
            &places,
            vec![Type::Element(T::LAYOUT)],
            vec![],
        )[0];
        Sym {
            builder: self,
            place,
            marker: PhantomData,
        }
    }

    pub fn intrinsic<T: Element>(&self, intrinsic: Intrinsic, inputs: &[ValueId]) -> Sym<'_, T> {
        let expected = intrinsic_arity(intrinsic);
        assert_eq!(
            inputs.len(),
            expected,
            "wrong number of inputs for intrinsic"
        );
        let places: Vec<Place> = {
            let rec = self.recorder.borrow();
            inputs.iter().map(|&v| rec.current_place(v)).collect()
        };
        let place = self.recorder.borrow_mut().step(
            Op::Intrinsic(intrinsic),
            &places,
            vec![Type::Element(T::LAYOUT)],
            vec![],
        )[0];
        Sym {
            builder: self,
            place,
            marker: PhantomData,
        }
    }

    pub fn intrinsic_pair<A: Element, B: Element>(
        &self,
        intrinsic: Intrinsic,
        inputs: &[ValueId],
    ) -> (Sym<'_, A>, Sym<'_, B>) {
        let expected = intrinsic_arity(intrinsic);
        assert_eq!(
            inputs.len(),
            expected,
            "wrong number of inputs for intrinsic_pair"
        );
        let places: Vec<Place> = {
            let rec = self.recorder.borrow();
            inputs.iter().map(|&v| rec.current_place(v)).collect()
        };
        let outputs = self.recorder.borrow_mut().step(
            Op::Intrinsic(intrinsic),
            &places,
            vec![Type::Element(A::LAYOUT), Type::Element(B::LAYOUT)],
            vec![],
        );
        (
            Sym {
                builder: self,
                place: outputs[0],
                marker: PhantomData,
            },
            Sym {
                builder: self,
                place: outputs[1],
                marker: PhantomData,
            },
        )
    }

    pub fn select<'k, T: Element>(
        &'k self,
        condition: Sym<'k, bool>,
        then: Sym<'k, T>,
        otherwise: Sym<'k, T>,
    ) -> Sym<'k, T> {
        assert!(
            std::ptr::eq(condition.builder as *const _, self as *const _),
            "Sym.1: condition belongs to a different builder"
        );
        assert!(
            std::ptr::eq(then.builder as *const _, self as *const _),
            "Sym.1: then belongs to a different builder"
        );
        assert!(
            std::ptr::eq(otherwise.builder as *const _, self as *const _),
            "Sym.1: otherwise belongs to a different builder"
        );
        let place = self.recorder.borrow_mut().step(
            Op::Select,
            &[condition.place, then.place, otherwise.place],
            vec![Type::Element(T::LAYOUT)],
            vec![],
        )[0];
        Sym {
            builder: self,
            place,
            marker: PhantomData,
        }
    }

    pub fn branch<'k, T: Element>(
        &'k self,
        condition: Sym<'k, bool>,
        then: impl FnOnce() -> Sym<'k, T>,
        otherwise: impl FnOnce() -> Sym<'k, T>,
    ) -> Sym<'k, T> {
        // Record the `then` function
        self.recorder.borrow_mut().open();
        let then_result = then();
        let (mut then_func, then_outer_places) =
            self.recorder.borrow_mut().close("", &[then_result.place]);

        // Record the `otherwise` function; pre-seed with then's captures so
        // both functions share the same capture ordering at the front.
        self.recorder.borrow_mut().open();
        for &outer_place in &then_outer_places {
            self.recorder.borrow_mut().resolve(outer_place);
        }
        let otherwise_result = otherwise();
        let (otherwise_func, otherwise_outer_places) = self
            .recorder
            .borrow_mut()
            .close("", &[otherwise_result.place]);

        // Append extra params to then_func for captures that only otherwise uses.
        for outer_place in otherwise_outer_places.iter().skip(then_outer_places.len()) {
            let ty = self.recorder.borrow().value_type(*outer_place);
            then_func.params.push(ty);
        }

        let union_places = otherwise_outer_places;
        let mut input_places = vec![condition.place];
        input_places.extend_from_slice(&union_places);

        let result_places = self.recorder.borrow_mut().step(
            Op::If,
            &input_places,
            vec![Type::Element(T::LAYOUT)],
            vec![then_func, otherwise_func],
        );
        Sym {
            builder: self,
            place: result_places[0],
            marker: PhantomData,
        }
    }

    pub fn repeat<'k, T: Element>(
        &'k self,
        count: Sym<'k, u32>,
        initial: Sym<'k, T>,
        body: impl FnOnce(Sym<'k, u32>, Sym<'k, T>) -> Sym<'k, T>,
    ) -> Sym<'k, T> {
        self.recorder.borrow_mut().open();
        let iter_place = self.recorder.borrow_mut().param(Type::Element(u32::LAYOUT));
        let carried_place = self.recorder.borrow_mut().param(Type::Element(T::LAYOUT));

        let iter_sym: Sym<'k, u32> = Sym {
            builder: self,
            place: iter_place,
            marker: PhantomData,
        };
        let carried_sym: Sym<'k, T> = Sym {
            builder: self,
            place: carried_place,
            marker: PhantomData,
        };

        let body_result = body(iter_sym, carried_sym);
        // The loop function must return [bool, T]; the bool is always true.
        let true_sym: Sym<'k, bool> = self.literal(true);

        let (loop_func, loop_outer_places) = self
            .recorder
            .borrow_mut()
            .close("", &[true_sym.place, body_result.place]);

        let mut input_places = vec![count.place, initial.place];
        input_places.extend_from_slice(&loop_outer_places);

        let result_places = self.recorder.borrow_mut().step(
            Op::Loop,
            &input_places,
            vec![Type::Element(T::LAYOUT)],
            vec![loop_func],
        );
        Sym {
            builder: self,
            place: result_places[0],
            marker: PhantomData,
        }
    }

    pub fn finish<T: Element>(&self, name: &str, result: Sym<'_, T>) -> Function {
        self.recorder.borrow().finish(name, &[result.place])
    }

    pub(crate) fn step<T: Element>(&self, op: Op, inputs: &[Place]) -> Sym<'_, T> {
        let place =
            self.recorder
                .borrow_mut()
                .step(op, inputs, vec![Type::Element(T::LAYOUT)], vec![])[0];
        Sym {
            builder: self,
            place,
            marker: PhantomData,
        }
    }

    pub(crate) fn step_pair<A: Element, B: Element>(
        &self,
        op: Op,
        inputs: &[Place],
    ) -> (Sym<'_, A>, Sym<'_, B>) {
        let outputs = self.recorder.borrow_mut().step(
            op,
            inputs,
            vec![Type::Element(A::LAYOUT), Type::Element(B::LAYOUT)],
            vec![],
        );
        (
            Sym {
                builder: self,
                place: outputs[0],
                marker: PhantomData,
            },
            Sym {
                builder: self,
                place: outputs[1],
                marker: PhantomData,
            },
        )
    }
}

impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Sym ─────────────────────────────────────────────────────────────────────

pub struct Sym<'k, T> {
    builder: &'k Builder,
    place: Place,
    marker: PhantomData<T>,
}

impl<T> Clone for Sym<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Sym<'_, T> {}

impl<'k, T: Element> Sym<'k, T> {
    pub fn value(self) -> ValueId {
        self.place.value
    }

    pub fn builder(self) -> &'k Builder {
        self.builder
    }

    pub(crate) fn place(self) -> Place {
        self.place
    }

    pub fn field<U: Element>(self, index: usize) -> Sym<'k, U> {
        let count = component_count(&T::LAYOUT);
        assert!(count > 0, "type has no fields (scalar)");
        assert!(index < count, "field index out of bounds");
        let place = self.builder.recorder.borrow_mut().step(
            Op::Field(index),
            &[self.place],
            vec![Type::Element(U::LAYOUT)],
            vec![],
        )[0];
        Sym {
            builder: self.builder,
            place,
            marker: PhantomData,
        }
    }
}

// ─── SymOption ───────────────────────────────────────────────────────────────

pub struct SymOption<'k, T> {
    some: Sym<'k, bool>,
    value: Sym<'k, T>,
}

impl<T> Clone for SymOption<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for SymOption<'_, T> {}

impl<'k, T: Element> SymOption<'k, T> {
    pub fn new(some: Sym<'k, bool>, value: Sym<'k, T>) -> Self {
        SymOption { some, value }
    }

    pub fn is_some(self) -> Sym<'k, bool> {
        self.some
    }

    pub fn is_none(self) -> Sym<'k, bool> {
        let place = self.some.builder.recorder.borrow_mut().step(
            Op::Unary(UnaryOp::Not),
            &[self.some.place],
            vec![Type::Element(bool::LAYOUT)],
            vec![],
        )[0];
        Sym {
            builder: self.some.builder,
            place,
            marker: PhantomData,
        }
    }

    pub fn unwrap_or(self, fallback: impl Operand<'k, T>) -> Sym<'k, T> {
        let fallback_sym = fallback.sym(self.some.builder);
        self.some
            .builder
            .select(self.some, self.value, fallback_sym)
    }

    pub fn unchecked(self) -> Sym<'k, T> {
        self.value
    }
}

// ─── Operand ─────────────────────────────────────────────────────────────────

pub trait Operand<'k, T: Element> {
    fn sym(self, builder: &'k Builder) -> Sym<'k, T>;
}

impl<'k, T: Element> Operand<'k, T> for T {
    fn sym(self, builder: &'k Builder) -> Sym<'k, T> {
        builder.constant(self)
    }
}

impl<'k, T: Element> Operand<'k, T> for Sym<'k, T> {
    fn sym(self, builder: &'k Builder) -> Sym<'k, T> {
        assert!(
            std::ptr::eq(self.builder as *const _, builder as *const _),
            "Sym.1: sym belongs to a different builder"
        );
        self
    }
}

// ─── Kernel ──────────────────────────────────────────────────────────────────

pub trait Kernel {
    type In: Element;
    type Out: Element;

    const NAME: &'static str;

    fn call(&self, input: Self::In) -> Self::Out;

    fn build<'k>(&self, builder: &'k Builder, input: Sym<'k, Self::In>) -> Sym<'k, Self::Out>;
}
