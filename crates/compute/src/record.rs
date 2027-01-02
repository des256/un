//! Recording of steps, shared by `kernel::Builder` and `Graph`.

use crate::{
    Size,
    ir::{Function, Licence, Op, Region, RegionId, Step, Type, ValueId},
};

// Capture params are stored with a high bit set to avoid collisions with
// explicit-param and step-output value ids during recording. At close() time
// all ids are remapped to the final flat layout.
const CAPTURE_OFFSET: u32 = 1 << 28;

fn remap_vid(vid: u32, n_explicit: u32, n_captures: u32) -> u32 {
    if vid >= CAPTURE_OFFSET {
        n_explicit + (vid - CAPTURE_OFFSET)
    } else if vid < n_explicit {
        vid
    } else {
        vid + n_captures
    }
}

/// A value together with the scope it was recorded in.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) struct Place {
    pub(crate) scope: u32,
    pub(crate) value: ValueId,
}

/// One function that is being recorded.
pub(crate) struct Scope {
    pub(crate) serial: u32,
    pub(crate) params: Vec<Type>,
    pub(crate) steps: Vec<Step>,
    pub(crate) captures: Vec<(Place, ValueId)>,
    capture_types: Vec<Type>,
}

pub(crate) struct Recorder {
    stack: Vec<Scope>,
    opened: u32,
    regions: Vec<Region>,
    sizes: Vec<Size>,
    current: RegionId,
}

impl Recorder {
    pub(crate) fn new() -> Self {
        Recorder {
            stack: vec![Scope {
                serial: 0,
                params: Vec::new(),
                steps: Vec::new(),
                captures: Vec::new(),
                capture_types: Vec::new(),
            }],
            opened: 1,
            regions: vec![Region {
                name: "root".to_string(),
                licence: Licence::Exact,
                parent: None,
            }],
            sizes: Vec::new(),
            current: Function::ROOT,
        }
    }

    pub(crate) fn param(&mut self, ty: Type) -> Place {
        let scope = self.stack.last_mut().unwrap();
        let vid = ValueId(scope.params.len() as u32);
        scope.params.push(ty);
        Place {
            scope: scope.serial,
            value: vid,
        }
    }

    pub(crate) fn step(
        &mut self,
        op: Op,
        inputs: &[Place],
        outputs: Vec<Type>,
        functions: Vec<Function>,
    ) -> Vec<Place> {
        let resolved: Vec<ValueId> = inputs.iter().map(|&p| self.resolve(p)).collect();
        let scope = self.stack.last_mut().unwrap();
        let base = (scope.params.len() + scope.steps.iter().map(|s| s.outputs.len()).sum::<usize>())
            as u32;
        let serial = scope.serial;
        let n = outputs.len();
        scope.steps.push(Step {
            op,
            inputs: resolved,
            outputs,
            functions,
            region: self.current,
        });
        (0..n as u32)
            .map(|i| Place {
                scope: serial,
                value: ValueId(base + i),
            })
            .collect()
    }

    pub(crate) fn resolve(&mut self, place: Place) -> ValueId {
        let innermost_idx = self.stack.len() - 1;
        let scope_idx = self
            .stack
            .iter()
            .position(|s| s.serial == place.scope)
            .expect("place scope not on stack");
        if scope_idx == innermost_idx {
            return place.value;
        }
        let mut current = place;
        for i in (scope_idx + 1)..=innermost_idx {
            let existing = self.stack[i]
                .captures
                .iter()
                .find(|(p, _)| *p == current)
                .map(|(_, v)| *v);
            if let Some(vid) = existing {
                let serial = self.stack[i].serial;
                current = Place {
                    scope: serial,
                    value: vid,
                };
            } else {
                let ty = self.value_type(current);
                let scope = &mut self.stack[i];
                let capture_idx = scope.captures.len() as u32;
                let vid = ValueId(CAPTURE_OFFSET + capture_idx);
                let serial = scope.serial;
                scope.captures.push((current, vid));
                scope.capture_types.push(ty);
                current = Place {
                    scope: serial,
                    value: vid,
                };
            }
        }
        current.value
    }

    pub(crate) fn value_type(&self, place: Place) -> Type {
        let scope = self
            .stack
            .iter()
            .find(|s| s.serial == place.scope)
            .expect("place scope not on stack");
        let vid = place.value.0;
        if vid >= CAPTURE_OFFSET {
            return scope.capture_types[(vid - CAPTURE_OFFSET) as usize].clone();
        }
        let n_explicit = scope.params.len();
        if (vid as usize) < n_explicit {
            return scope.params[vid as usize].clone();
        }
        let mut base = n_explicit;
        for step in &scope.steps {
            let end = base + step.outputs.len();
            if (vid as usize) < end {
                return step.outputs[(vid as usize) - base].clone();
            }
            base = end;
        }
        panic!("value id not found in scope");
    }

    pub(crate) fn open(&mut self) {
        let serial = self.opened;
        self.opened += 1;
        self.stack.push(Scope {
            serial,
            params: Vec::new(),
            steps: Vec::new(),
            captures: Vec::new(),
            capture_types: Vec::new(),
        });
    }

    pub(crate) fn close(&mut self, name: &str, results: &[Place]) -> (Function, Vec<Place>) {
        let resolved: Vec<ValueId> = results.iter().map(|&p| self.resolve(p)).collect();
        let scope = self.stack.pop().unwrap();
        let n_explicit = scope.params.len() as u32;
        let n_captures = scope.captures.len() as u32;

        let mut final_params = scope.params;
        for ty in scope.capture_types {
            final_params.push(ty);
        }

        let mut final_steps = scope.steps;
        for step in &mut final_steps {
            for input in &mut step.inputs {
                input.0 = remap_vid(input.0, n_explicit, n_captures);
            }
        }

        let final_results: Vec<ValueId> = resolved
            .iter()
            .map(|r| ValueId(remap_vid(r.0, n_explicit, n_captures)))
            .collect();

        let outer_places: Vec<Place> = scope.captures.iter().map(|(p, _)| *p).collect();

        let func = Function {
            name: name.to_string(),
            params: final_params,
            steps: final_steps,
            results: final_results,
            regions: Vec::new(),
            sizes: Vec::new(),
        };
        (func, outer_places)
    }

    pub(crate) fn finish(&self, name: &str, results: &[Place]) -> Function {
        assert_eq!(self.stack.len(), 1, "another scope is open");
        let scope = &self.stack[0];
        for result in results {
            assert_eq!(
                result.scope, scope.serial,
                "result place not in outermost scope"
            );
        }
        Function {
            name: name.to_string(),
            params: scope.params.clone(),
            steps: scope.steps.clone(),
            results: results.iter().map(|p| p.value).collect(),
            regions: self.regions.clone(),
            sizes: self.sizes.clone(),
        }
    }

    pub(crate) fn add_region(&mut self, region: Region) -> RegionId {
        let id = RegionId(self.regions.len() as u32);
        self.regions.push(region);
        id
    }

    pub(crate) fn set_region(&mut self, region: RegionId) -> RegionId {
        let prev = self.current;
        self.current = region;
        prev
    }

    pub(crate) fn add_size(&mut self, size: Size) -> crate::SizeId {
        let id = crate::SizeId(self.sizes.len() as u32);
        self.sizes.push(size);
        id
    }

    pub(crate) fn regions(&self) -> &[Region] {
        &self.regions
    }

    pub(crate) fn sizes(&self) -> &[Size] {
        &self.sizes
    }

    /// Returns a Place for the given ValueId in the current innermost scope.
    pub(crate) fn current_place(&self, value: ValueId) -> Place {
        Place {
            scope: self.stack.last().unwrap().serial,
            value,
        }
    }
}
