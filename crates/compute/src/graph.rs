use {
    crate::{
        Buffer, Dim, Element, Error, Shape, Size, SizeId,
        ir::{Function, Licence, Literal, Op, Region, RegionId, Type, ValueId},
        record::{Place, Recorder},
        store::{Digest, Store},
    },
    std::{cell::RefCell, collections::HashSet, marker::PhantomData, rc::Rc},
};

struct Inner {
    recorder: Recorder,
    store: Store,
}

#[derive(Clone)]
pub struct Graph {
    inner: Rc<RefCell<Inner>>,
}

impl Graph {
    pub fn new() -> Self {
        Graph {
            inner: Rc::new(RefCell::new(Inner {
                recorder: Recorder::new(),
                store: Store::new(),
            })),
        }
    }

    pub fn with_store(store: Store) -> Self {
        Graph {
            inner: Rc::new(RefCell::new(Inner {
                recorder: Recorder::new(),
                store,
            })),
        }
    }

    pub fn store(&self) -> Store {
        self.inner.borrow().store.clone()
    }

    pub fn same(&self, other: &Graph) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner)
    }

    pub fn size(&self, name: &str, min: usize, max: usize) -> Dim {
        assert!(min <= max, "Graph::size: min must not be greater than max");
        let id = self.inner.borrow_mut().recorder.add_size(Size {
            name: name.to_string(),
            min,
            max,
        });
        Dim::Size(id)
    }

    pub fn size_info(&self, id: SizeId) -> Option<Size> {
        self.inner
            .borrow()
            .recorder
            .sizes()
            .get(id.0 as usize)
            .cloned()
    }

    pub fn input<T: Element>(&self, shape: Shape) -> Buffer<T> {
        let place = self
            .inner
            .borrow_mut()
            .recorder
            .param(Type::Tensor(T::LAYOUT, shape));
        Buffer {
            graph: self.clone(),
            place,
            marker: PhantomData,
        }
    }

    pub fn constant<T: Element>(&self, shape: &[usize], data: &[T]) -> Result<Buffer<T>, Error> {
        let count: usize = shape.iter().product();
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
        let digest = self.inner.borrow().store.put(&bytes);
        let fixed_shape = Shape::fixed(shape);
        let place = self.inner.borrow_mut().recorder.step(
            Op::Constant(digest),
            &[],
            vec![Type::Tensor(T::LAYOUT, fixed_shape)],
            vec![],
        )[0];
        Ok(Buffer {
            graph: self.clone(),
            place,
            marker: PhantomData,
        })
    }

    pub fn region<R>(&self, name: &str, licence: Licence, build: impl FnOnce() -> R) -> R {
        let old_current = {
            let mut inner = self.inner.borrow_mut();
            // Swap trick: set to ROOT to get the actual current, then restore it.
            let saved = inner.recorder.set_region(Function::ROOT);
            inner.recorder.set_region(saved);
            let region = Region {
                name: name.to_string(),
                licence,
                parent: Some(saved),
            };
            let new_id = inner.recorder.add_region(region);
            inner.recorder.set_region(new_id);
            saved
        };
        let result = build();
        self.inner.borrow_mut().recorder.set_region(old_current);
        result
    }

    pub fn region_info(&self, id: RegionId) -> Option<Region> {
        self.inner
            .borrow()
            .recorder
            .regions()
            .get(id.0 as usize)
            .cloned()
    }

    pub fn branch<T: Element>(
        &self,
        condition: &Buffer<bool>,
        then: impl FnOnce() -> Buffer<T>,
        otherwise: impl FnOnce() -> Buffer<T>,
    ) -> Result<Buffer<T>, Error> {
        if !self.same(condition.graph()) {
            return Err(Error::ForeignBuffer);
        }
        let cond_shape = condition.shape();
        if cond_shape.rank() != 0 {
            return Err(Error::ShapeMismatch {
                expected: Shape::fixed(&[]),
                found: cond_shape,
            });
        }
        let cond_place = condition.place;

        // Set region to ROOT so steps added in inner scopes get ROOT.
        let outer_region = self.inner.borrow_mut().recorder.set_region(Function::ROOT);

        // --- Record then-function ---
        self.inner.borrow_mut().recorder.open();
        let then_result = then();
        let then_is_foreign = !self.same(then_result.graph());
        let then_place = then_result.place;
        let then_shape = if then_is_foreign {
            Shape::fixed(&[])
        } else {
            self.shape_of(then_place)
        };
        let then_close_place = if then_is_foreign {
            self.dummy_false_place()
        } else {
            then_place
        };
        let (mut then_func, then_outer_places) = self
            .inner
            .borrow_mut()
            .recorder
            .close("", &[then_close_place]);

        // --- Record otherwise-function; pre-seed with then's captures ---
        self.inner.borrow_mut().recorder.open();
        for &p in &then_outer_places {
            self.inner.borrow_mut().recorder.resolve(p);
        }
        let otherwise_result = otherwise();
        let otherwise_is_foreign = !self.same(otherwise_result.graph());
        let otherwise_place = otherwise_result.place;
        let otherwise_shape = if otherwise_is_foreign {
            Shape::fixed(&[])
        } else {
            self.shape_of(otherwise_place)
        };
        let otherwise_close_place = if otherwise_is_foreign {
            self.dummy_false_place()
        } else {
            otherwise_place
        };
        let (otherwise_func, otherwise_outer_places) = self
            .inner
            .borrow_mut()
            .recorder
            .close("", &[otherwise_close_place]);

        // Restore outer region (always, even on error).
        self.inner.borrow_mut().recorder.set_region(outer_region);

        if then_is_foreign || otherwise_is_foreign {
            return Err(Error::ForeignBuffer);
        }
        if !then_shape.same(&otherwise_shape) {
            return Err(Error::ShapeMismatch {
                expected: then_shape,
                found: otherwise_shape,
            });
        }

        // Extend then_func params to cover extra captures that only otherwise has.
        for outer_place in otherwise_outer_places.iter().skip(then_outer_places.len()) {
            let ty = self.inner.borrow().recorder.value_type(*outer_place);
            then_func.params.push(ty);
        }

        let union_places = otherwise_outer_places;
        let mut input_places = vec![cond_place];
        input_places.extend_from_slice(&union_places);

        let output_type = Type::Tensor(T::LAYOUT, then_shape);
        let output_places = self.inner.borrow_mut().recorder.step(
            Op::If,
            &input_places,
            vec![output_type],
            vec![then_func, otherwise_func],
        );

        Ok(Buffer {
            graph: self.clone(),
            place: output_places[0],
            marker: PhantomData,
        })
    }

    pub fn repeat<T: Element>(
        &self,
        count: &Buffer<u32>,
        initial: &Buffer<T>,
        body: impl FnOnce(&Buffer<u32>, &Buffer<T>) -> Buffer<T>,
    ) -> Result<Buffer<T>, Error> {
        if !self.same(count.graph()) {
            return Err(Error::ForeignBuffer);
        }
        if !self.same(initial.graph()) {
            return Err(Error::ForeignBuffer);
        }
        let count_shape = count.shape();
        if count_shape.rank() != 0 {
            return Err(Error::ShapeMismatch {
                expected: Shape::fixed(&[]),
                found: count_shape,
            });
        }
        let initial_shape = initial.shape();

        // Set region to ROOT so steps added in inner scope get ROOT.
        let outer_region = self.inner.borrow_mut().recorder.set_region(Function::ROOT);

        // Open inner scope for loop body.
        self.inner.borrow_mut().recorder.open();

        let iter_place = self
            .inner
            .borrow_mut()
            .recorder
            .param(Type::Tensor(u32::LAYOUT, Shape::fixed(&[])));
        let carried_place = self
            .inner
            .borrow_mut()
            .recorder
            .param(Type::Tensor(T::LAYOUT, initial_shape.clone()));

        let iter_buf = Buffer::<u32> {
            graph: self.clone(),
            place: iter_place,
            marker: PhantomData,
        };
        let carried_buf = Buffer::<T> {
            graph: self.clone(),
            place: carried_place,
            marker: PhantomData,
        };

        let body_result = body(&iter_buf, &carried_buf);
        let body_is_foreign = !self.same(body_result.graph());
        let body_place = body_result.place;

        let result_shape = if body_is_foreign {
            initial_shape.clone()
        } else {
            self.shape_of(body_place)
        };

        // Add literal true for the loop continuation flag.
        let true_place = self.inner.borrow_mut().recorder.step(
            Op::Literal(Literal::Bool(true)),
            &[],
            vec![Type::Element(bool::LAYOUT)],
            vec![],
        )[0];

        let body_close_place = if body_is_foreign {
            self.dummy_false_place()
        } else {
            body_place
        };

        let (loop_func, loop_outer_places) = self
            .inner
            .borrow_mut()
            .recorder
            .close("", &[true_place, body_close_place]);

        // Restore outer region (always, even on error).
        self.inner.borrow_mut().recorder.set_region(outer_region);

        if body_is_foreign {
            return Err(Error::ForeignBuffer);
        }
        if !initial_shape.same(&result_shape) {
            return Err(Error::ShapeMismatch {
                expected: initial_shape,
                found: result_shape,
            });
        }

        let mut input_places = vec![count.place, initial.place];
        input_places.extend_from_slice(&loop_outer_places);

        let output_type = Type::Tensor(T::LAYOUT, initial_shape);
        let output_places = self.inner.borrow_mut().recorder.step(
            Op::Loop,
            &input_places,
            vec![output_type],
            vec![loop_func],
        );

        Ok(Buffer {
            graph: self.clone(),
            place: output_places[0],
            marker: PhantomData,
        })
    }

    pub fn finish(&self, name: &str, results: &[ValueId]) -> Function {
        let inner = self.inner.borrow();
        let result_places: Vec<Place> = results
            .iter()
            .map(|&vid| Place {
                scope: 0,
                value: vid,
            })
            .collect();
        inner.recorder.finish(name, &result_places)
    }

    pub fn digest(&self) -> Digest {
        let inner = self.inner.borrow();
        let func_snapshot = inner.recorder.finish("", &[]);
        let mut used: HashSet<u32> = HashSet::new();
        for step in &func_snapshot.steps {
            for &ValueId(vid) in &step.inputs {
                used.insert(vid);
            }
        }
        let n = func_snapshot.value_count();
        let result_places: Vec<Place> = (0..n as u32)
            .filter(|&vid| !used.contains(&vid))
            .map(|vid| Place {
                scope: 0,
                value: ValueId(vid),
            })
            .collect();
        inner.recorder.finish("", &result_places).digest()
    }

    // --- pub(crate) helpers used by buffer.rs ---

    pub(crate) fn resolve_place(&self, place: Place) -> ValueId {
        self.inner.borrow_mut().recorder.resolve(place)
    }

    pub(crate) fn value_type_of(&self, place: Place) -> Type {
        self.inner.borrow().recorder.value_type(place)
    }

    pub(crate) fn dim_bounds(&self, dim: &Dim) -> Option<(usize, usize)> {
        dim.bounds(self.inner.borrow().recorder.sizes())
    }

    pub(crate) fn add_step(
        &self,
        op: Op,
        inputs: &[Place],
        outputs: Vec<Type>,
        functions: Vec<Function>,
    ) -> Vec<Place> {
        self.inner
            .borrow_mut()
            .recorder
            .step(op, inputs, outputs, functions)
    }

    // --- private helpers ---

    fn shape_of(&self, place: Place) -> Shape {
        match self.inner.borrow().recorder.value_type(place) {
            Type::Tensor(_, s) => s,
            _ => panic!("expected tensor type"),
        }
    }

    fn dummy_false_place(&self) -> Place {
        self.inner.borrow_mut().recorder.step(
            Op::Literal(Literal::Bool(false)),
            &[],
            vec![Type::Element(bool::LAYOUT)],
            vec![],
        )[0]
    }
}

impl Default for Graph {
    fn default() -> Self {
        Self::new()
    }
}

pub trait Handle {
    fn graph(&self) -> &Graph;
}

impl<H: Handle + ?Sized> Handle for &H {
    fn graph(&self) -> &Graph {
        (*self).graph()
    }
}
