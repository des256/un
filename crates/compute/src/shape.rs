use std::ops::{Add, Div, Mul, Sub};

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct SizeId(pub u32);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Size {
    pub name: String,
    pub min: usize,
    pub max: usize,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Dim {
    Fixed(usize),
    Size(SizeId),
    Add(Box<Dim>, Box<Dim>),
    Sub(Box<Dim>, Box<Dim>),
    Mul(Box<Dim>, Box<Dim>),
    Div(Box<Dim>, Box<Dim>),
}

fn dim_disc(d: &Dim) -> u8 {
    match d {
        Dim::Fixed(_) => 0,
        Dim::Size(_) => 1,
        Dim::Add(_, _) => 2,
        Dim::Sub(_, _) => 3,
        Dim::Mul(_, _) => 4,
        Dim::Div(_, _) => 5,
    }
}

fn dim_cmp(a: &Dim, b: &Dim) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match dim_disc(a).cmp(&dim_disc(b)) {
        Ordering::Equal => {}
        ord => return ord,
    }
    match (a, b) {
        (Dim::Fixed(x), Dim::Fixed(y)) => x.cmp(y),
        (Dim::Size(x), Dim::Size(y)) => x.0.cmp(&y.0),
        (Dim::Add(a1, b1), Dim::Add(a2, b2))
        | (Dim::Sub(a1, b1), Dim::Sub(a2, b2))
        | (Dim::Mul(a1, b1), Dim::Mul(a2, b2))
        | (Dim::Div(a1, b1), Dim::Div(a2, b2)) => dim_cmp(a1, a2).then_with(|| dim_cmp(b1, b2)),
        _ => unreachable!(),
    }
}

fn collect_add_terms(dim: &Dim, out: &mut Vec<Dim>) {
    match dim {
        Dim::Add(a, b) => {
            collect_add_terms(a, out);
            collect_add_terms(b, out);
        }
        _ => out.push(dim.clone()),
    }
}

fn collect_mul_factors(dim: &Dim, out: &mut Vec<Dim>) {
    match dim {
        Dim::Mul(a, b) => {
            collect_mul_factors(a, out);
            collect_mul_factors(b, out);
        }
        _ => out.push(dim.clone()),
    }
}

fn build_left(terms: Vec<Dim>, combine: impl Fn(Dim, Dim) -> Dim) -> Dim {
    terms.into_iter().reduce(|a, b| combine(a, b)).unwrap()
}

fn normalize(dim: &Dim) -> Dim {
    match dim {
        Dim::Fixed(_) | Dim::Size(_) => dim.clone(),
        Dim::Add(a, b) => {
            let na = normalize(a);
            let nb = normalize(b);
            let mut terms = Vec::new();
            collect_add_terms(&na, &mut terms);
            collect_add_terms(&nb, &mut terms);
            let fixed: usize = terms
                .iter()
                .filter_map(|t| {
                    if let Dim::Fixed(n) = t {
                        Some(*n)
                    } else {
                        None
                    }
                })
                .sum();
            let mut var_terms: Vec<Dim> = terms
                .into_iter()
                .filter(|t| !matches!(t, Dim::Fixed(_)))
                .collect();
            var_terms.sort_by(dim_cmp);
            if var_terms.is_empty() {
                return Dim::Fixed(fixed);
            }
            if fixed != 0 {
                var_terms.push(Dim::Fixed(fixed));
            }
            build_left(var_terms, |a, b| Dim::Add(Box::new(a), Box::new(b)))
        }
        Dim::Mul(a, b) => {
            let na = normalize(a);
            let nb = normalize(b);
            let mut factors = Vec::new();
            collect_mul_factors(&na, &mut factors);
            collect_mul_factors(&nb, &mut factors);
            let fixed: usize = factors
                .iter()
                .filter_map(|t| {
                    if let Dim::Fixed(n) = t {
                        Some(*n)
                    } else {
                        None
                    }
                })
                .product();
            if fixed == 0 {
                return Dim::Fixed(0);
            }
            let mut var_factors: Vec<Dim> = factors
                .into_iter()
                .filter(|t| !matches!(t, Dim::Fixed(_)))
                .collect();
            var_factors.sort_by(dim_cmp);
            if var_factors.is_empty() {
                return Dim::Fixed(fixed);
            }
            if fixed != 1 {
                var_factors.push(Dim::Fixed(fixed));
            }
            build_left(var_factors, |a, b| Dim::Mul(Box::new(a), Box::new(b)))
        }
        Dim::Sub(a, b) => Dim::Sub(Box::new(normalize(a)), Box::new(normalize(b))),
        Dim::Div(a, b) => Dim::Div(Box::new(normalize(a)), Box::new(normalize(b))),
    }
}

impl Dim {
    pub fn same(&self, other: &Dim) -> bool {
        normalize(self) == normalize(other)
    }

    pub fn value(&self, sizes: impl Fn(SizeId) -> Option<usize>) -> Option<usize> {
        self.value_dyn(&sizes)
    }

    fn value_dyn(&self, sizes: &dyn Fn(SizeId) -> Option<usize>) -> Option<usize> {
        match self {
            Dim::Fixed(n) => Some(*n),
            Dim::Size(id) => sizes(*id),
            Dim::Add(a, b) => Some(a.value_dyn(sizes)? + b.value_dyn(sizes)?),
            Dim::Sub(a, b) => {
                let av = a.value_dyn(sizes)?;
                let bv = b.value_dyn(sizes)?;
                av.checked_sub(bv)
            }
            Dim::Mul(a, b) => Some(a.value_dyn(sizes)? * b.value_dyn(sizes)?),
            Dim::Div(a, b) => {
                let denom = b.value_dyn(sizes)?;
                if denom == 0 {
                    return None;
                }
                Some(a.value_dyn(sizes)? / denom)
            }
        }
    }

    pub fn bounds(&self, sizes: &[Size]) -> Option<(usize, usize)> {
        match self {
            Dim::Fixed(n) => Some((*n, *n)),
            Dim::Size(SizeId(i)) => {
                let s = sizes.get(*i as usize)?;
                Some((s.min, s.max))
            }
            Dim::Add(a, b) => {
                let (a_min, a_max) = a.bounds(sizes)?;
                let (b_min, b_max) = b.bounds(sizes)?;
                Some((a_min + b_min, a_max + b_max))
            }
            Dim::Sub(a, b) => {
                let (a_min, a_max) = a.bounds(sizes)?;
                let (b_min, b_max) = b.bounds(sizes)?;
                let lo = a_min.checked_sub(b_max)?;
                let hi = a_max.checked_sub(b_min)?;
                Some((lo, hi))
            }
            Dim::Mul(a, b) => {
                let (a_min, a_max) = a.bounds(sizes)?;
                let (b_min, b_max) = b.bounds(sizes)?;
                Some((a_min * b_min, a_max * b_max))
            }
            Dim::Div(a, b) => {
                let (a_min, a_max) = a.bounds(sizes)?;
                let (b_min, b_max) = b.bounds(sizes)?;
                if b_min == 0 {
                    return None;
                }
                Some((a_min / b_max, a_max / b_min))
            }
        }
    }
}

impl From<usize> for Dim {
    fn from(value: usize) -> Self {
        Dim::Fixed(value)
    }
}

macro_rules! dim_operator {
    ($($op:ident $f:ident)*) => {$(
        impl $op for Dim {
            type Output = Dim;

            fn $f(self, other: Dim) -> Dim {
                Dim::$op(Box::new(self), Box::new(other))
            }
        }
    )*};
}

dim_operator!(Add add Sub sub Mul mul Div div);

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Shape(pub Vec<Dim>);

impl Shape {
    pub fn fixed(sizes: &[usize]) -> Self {
        Shape(sizes.iter().map(|&n| Dim::Fixed(n)).collect())
    }

    pub fn rank(&self) -> usize {
        self.0.len()
    }

    pub fn count(&self) -> Dim {
        self.0.iter().cloned().fold(Dim::Fixed(1), |acc, d| acc * d)
    }

    pub fn same(&self, other: &Shape) -> bool {
        self.0.len() == other.0.len() && self.0.iter().zip(other.0.iter()).all(|(a, b)| a.same(b))
    }

    pub fn value(&self, sizes: impl Fn(SizeId) -> Option<usize>) -> Option<Vec<usize>> {
        self.0.iter().map(|d| d.value(&sizes)).collect()
    }
}
