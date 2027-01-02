use {
    crate::{
        Dim, Element, Error, Graph, Handle, Shape,
        ir::{Conv, Op, Type, ValueId},
        kernel::{Builder, Kernel},
        record::Place,
    },
    num::Scalar,
    std::marker::PhantomData,
};

pub struct Buffer<T> {
    pub(crate) graph: Graph,
    pub(crate) place: Place,
    pub(crate) marker: PhantomData<T>,
}

impl<T> Clone for Buffer<T> {
    fn clone(&self) -> Self {
        Buffer {
            graph: self.graph.clone(),
            place: self.place,
            marker: PhantomData,
        }
    }
}

impl<T> Handle for Buffer<T> {
    fn graph(&self) -> &Graph {
        &self.graph
    }
}

impl<T> Buffer<T> {
    pub(crate) fn new(graph: Graph, place: Place) -> Self {
        Buffer {
            graph,
            place,
            marker: PhantomData,
        }
    }

    pub(crate) fn place(&self) -> Place {
        self.place
    }
}

impl<T: Element> Buffer<T> {
    pub fn value(&self) -> ValueId {
        self.graph.resolve_place(self.place)
    }

    pub fn shape(&self) -> Shape {
        match self.graph.value_type_of(self.place) {
            Type::Tensor(_, s) => s,
            _ => panic!("buffer does not hold a tensor type"),
        }
    }

    pub fn map<K: Kernel<In = T>>(&self, kernel: &K) -> Buffer<K::Out> {
        let builder = Builder::new();
        let input_sym = builder.param::<T>();
        let output_sym = kernel.build(&builder, input_sym);
        let mut func = builder.finish(K::NAME, output_sym);
        // Owned functions must have no regions or sizes of their own.
        func.regions.clear();
        func.sizes.clear();

        let output_shape = self.shape();
        let output_type = Type::Tensor(K::Out::LAYOUT, output_shape);

        let output_places =
            self.graph
                .add_step(Op::Map, &[self.place], vec![output_type], vec![func]);

        Buffer {
            graph: self.graph.clone(),
            place: output_places[0],
            marker: PhantomData,
        }
    }
}

impl<T: Element + Scalar> Buffer<T> {
    pub fn conv(&self, weights: &Buffer<T>, conv: Conv) -> Result<Buffer<T>, Error> {
        if !self.graph.same(weights.graph()) {
            return Err(Error::ForeignBuffer);
        }

        let self_shape = self.shape();
        let weights_shape = weights.shape();
        let rank = self_shape.rank();

        if weights_shape.rank() != rank || conv.stride.len() != rank || conv.padding.len() != rank {
            return Err(Error::ShapeMismatch {
                expected: self_shape.clone(),
                found: weights_shape.clone(),
            });
        }

        let mut out_dims = Vec::with_capacity(rank);
        for i in 0..rank {
            let n = self_shape.0[i].clone();
            let k = weights_shape.0[i].clone();
            let two_p = Dim::Fixed(2 * conv.padding[i]);
            let s = Dim::Fixed(conv.stride[i]);
            let out_dim = (n + two_p - k) / s + Dim::Fixed(1);
            match self.graph.dim_bounds(&out_dim) {
                None | Some((0, _)) => {
                    return Err(Error::ShapeMismatch {
                        expected: self_shape.clone(),
                        found: weights_shape.clone(),
                    });
                }
                Some(_) => {}
            }
            out_dims.push(out_dim);
        }

        let out_shape = Shape(out_dims);
        let output_type = Type::Tensor(T::LAYOUT, out_shape);

        let output_places = self.graph.add_step(
            Op::Conv(conv),
            &[self.place, weights.place],
            vec![output_type],
            vec![],
        );

        Ok(Buffer {
            graph: self.graph.clone(),
            place: output_places[0],
            marker: PhantomData,
        })
    }
}
