use {
    crate::{Shape, SizeId, ir::ValueId, store::Digest},
    std::fmt::{Display, Formatter},
};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Error {
    ShapeMismatch { expected: Shape, found: Shape },
    DataLength { expected: usize, found: usize },
    ForeignBuffer,
    NotInput(ValueId),
    MissingFeed(ValueId),
    MissingConstant(Digest),
    MissingSize(SizeId),
    SizeOutOfRange { size: SizeId, value: usize },
    Malformed { step: usize },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::ShapeMismatch { .. } => write!(f, "shape mismatch"),
            Error::DataLength { expected, found } => {
                write!(f, "expected {expected} elements, found {found}")
            }
            Error::ForeignBuffer => write!(f, "buffer belongs to another graph"),
            Error::NotInput(ValueId(n)) => write!(f, "value {n} is not an input"),
            Error::MissingFeed(ValueId(n)) => write!(f, "input {n} was not fed"),
            Error::MissingSize(SizeId(n)) => write!(f, "size {n} is missing"),
            Error::SizeOutOfRange {
                size: SizeId(n),
                value,
            } => {
                write!(f, "size {n} cannot be {value}")
            }
            Error::MissingConstant(Digest(bytes)) => {
                write!(f, "constant ")?;
                for byte in bytes {
                    write!(f, "{byte:02x}")?;
                }
                write!(f, " is not in the store")
            }
            Error::Malformed { step } => write!(f, "step {step} is malformed"),
        }
    }
}

impl std::error::Error for Error {}
