use {
    crate::{
        Buffer, Dim, Element, Error, Graph, Handle, Shape, SizeId,
        eval::{Context, Value, eval},
        ir::ValueId,
    },
    std::collections::HashMap,
};

pub struct Reference {
    graph: Graph,
    sizes: HashMap<SizeId, usize>,
    feeds: HashMap<ValueId, Value>,
}

impl Reference {
    pub fn new(graph: &Graph) -> Self {
        Reference {
            graph: graph.clone(),
            sizes: HashMap::new(),
            feeds: HashMap::new(),
        }
    }

    pub fn size(&mut self, size: SizeId, value: usize) -> Result<(), Error> {
        match self.graph.size_info(size) {
            None => Err(Error::MissingSize(size)),
            Some(info) => {
                if value < info.min || value > info.max {
                    Err(Error::SizeOutOfRange { size, value })
                } else {
                    self.sizes.insert(size, value);
                    Ok(())
                }
            }
        }
    }

    pub fn feed<T: Element>(&mut self, input: &Buffer<T>, data: &[T]) -> Result<(), Error> {
        if !self.graph.same(input.graph()) {
            return Err(Error::ForeignBuffer);
        }

        let value_id = input.value();

        // Check that this buffer is a parameter of the graph function.
        let function = self.graph.finish("", &[]);
        if (value_id.0 as usize) >= function.params.len() {
            return Err(Error::NotInput(value_id));
        }

        let buf_shape = input.shape();
        let shape_values = evaluate_shape(&buf_shape, &self.sizes)?;

        let count: usize = shape_values.iter().product();
        if data.len() != count {
            return Err(Error::DataLength {
                expected: count,
                found: data.len(),
            });
        }

        let elem_size = T::LAYOUT.size();
        let mut bytes = vec![0u8; data.len() * elem_size];
        for (i, elem) in data.iter().enumerate() {
            elem.write(&mut bytes[i * elem_size..(i + 1) * elem_size]);
        }

        self.feeds.insert(
            value_id,
            Value::Tensor {
                data: bytes,
                shape: shape_values,
            },
        );

        Ok(())
    }

    pub fn shape<T: Element>(&self, buffer: &Buffer<T>) -> Result<Vec<usize>, Error> {
        if !self.graph.same(buffer.graph()) {
            return Err(Error::ForeignBuffer);
        }
        evaluate_shape(&buffer.shape(), &self.sizes)
    }

    pub fn read<T: Element>(&self, buffer: &Buffer<T>) -> Result<Vec<T>, Error> {
        if !self.graph.same(buffer.graph()) {
            return Err(Error::ForeignBuffer);
        }

        // Check for missing sizes in the buffer's own shape before evaluating.
        evaluate_shape(&buffer.shape(), &self.sizes)?;

        let value_id = buffer.value();
        let function = self.graph.finish("", &[value_id]);

        let n_sizes = function.sizes.len();
        let mut sizes_opt: Vec<Option<usize>> = vec![None; n_sizes];
        for (&sid, &val) in &self.sizes {
            let idx = sid.0 as usize;
            if idx < n_sizes {
                sizes_opt[idx] = Some(val);
            }
        }

        let n_params = function.params.len();
        let mut arguments: Vec<Option<Value>> = vec![None; n_params];
        for (&vid, val) in &self.feeds {
            let idx = vid.0 as usize;
            if idx < n_params {
                arguments[idx] = Some(val.clone());
            }
        }

        let store = self.graph.store();
        let context = Context {
            sizes: &sizes_opt,
            store: &store,
        };

        let wanted = function.results.clone();
        let results = eval(&function, &arguments, &wanted, &context)?;

        if results.is_empty() {
            return Ok(vec![]);
        }

        match &results[0] {
            Value::Tensor { data, shape } => {
                let elem_size = T::LAYOUT.size();
                let n: usize = shape.iter().product();
                let mut output = Vec::with_capacity(n);
                for i in 0..n {
                    output.push(T::read(&data[i * elem_size..(i + 1) * elem_size]));
                }
                Ok(output)
            }
            Value::Element(data) => Ok(vec![T::read(data)]),
        }
    }
}

fn evaluate_shape(shape: &Shape, sizes: &HashMap<SizeId, usize>) -> Result<Vec<usize>, Error> {
    let mut result = Vec::with_capacity(shape.0.len());
    for dim in &shape.0 {
        match dim.value(|sid| sizes.get(&sid).copied()) {
            Some(v) => result.push(v),
            None => {
                return Err(first_missing_size_in_dim(dim, sizes));
            }
        }
    }
    Ok(result)
}

fn first_missing_size_in_dim(dim: &Dim, sizes: &HashMap<SizeId, usize>) -> Error {
    match dim {
        Dim::Fixed(_) => unreachable!("fixed dim cannot be missing"),
        Dim::Size(sid) => Error::MissingSize(*sid),
        Dim::Add(a, b) | Dim::Sub(a, b) | Dim::Mul(a, b) | Dim::Div(a, b) => {
            if a.value(|sid| sizes.get(&sid).copied()).is_none() {
                first_missing_size_in_dim(a, sizes)
            } else {
                first_missing_size_in_dim(b, sizes)
            }
        }
    }
}
