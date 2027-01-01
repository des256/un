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
        todo!()
    }
}

impl std::error::Error for Error {}
