mod error;
pub use error::*;

mod element;
pub use element::*;

mod shape;
pub use shape::*;

pub mod store;

pub mod ir;

mod record;

pub mod kernel;

mod mirror;
pub use mirror::Bits;

mod graph;
pub use graph::*;

mod buffer;
pub use buffer::*;

mod eval;
mod eval_complex;
mod eval_matrix;
mod eval_quat;
mod eval_scalar;
mod eval_vector;

pub mod cpu;

pub use compute_macros::{Element, region};
