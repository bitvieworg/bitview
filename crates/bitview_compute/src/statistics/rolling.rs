use bitview_exit::Exit;
use vecdb::{ComputeVec, Formattable, ReadableVec, Result, StoredVec, VecIndex, VecValue};

/// All-time statistics computed into a stored vec.
pub trait ComputeRollingStats {
    type I: VecIndex;
    type T: VecValue;

    /// Computes the all time high of a source's values: undefined values are skipped, and the
    /// high stays at the first value until a defined one arrives.
    fn compute_all_time_high<A>(
        &mut self,
        max_from: Self::I,
        source: &impl ReadableVec<Self::I, A>,
        exit: &Exit,
    ) -> Result<()>
    where
        Self::T: From<A> + Ord + Formattable,
        A: VecValue;

    /// Computes the all time low of a source's values above the default: zero and undefined
    /// values are skipped, and the low stays at the first value until one above the default
    /// arrives.
    fn compute_all_time_low<A>(
        &mut self,
        max_from: Self::I,
        source: &impl ReadableVec<Self::I, A>,
        exit: &Exit,
    ) -> Result<()>
    where
        Self::T: From<A> + Ord + Default + Formattable,
        A: VecValue;
}

impl<V> ComputeRollingStats for V
where
    V: StoredVec,
{
    type I = V::I;
    type T = V::T;

    fn compute_all_time_high<A>(
        &mut self,
        max_from: V::I,
        source: &impl ReadableVec<V::I, A>,
        exit: &Exit,
    ) -> Result<()>
    where
        V::T: From<A> + Ord + Formattable,
        A: VecValue,
    {
        compute_all_time_extreme(self, max_from, source, exit, |prev, v| {
            if v.is_undefined() {
                prev
            } else if prev.is_undefined() {
                v
            } else {
                prev.max(v)
            }
        })
    }

    fn compute_all_time_low<A>(
        &mut self,
        max_from: V::I,
        source: &impl ReadableVec<V::I, A>,
        exit: &Exit,
    ) -> Result<()>
    where
        V::T: From<A> + Ord + Default + Formattable,
        A: VecValue,
    {
        let skipped = |value: &V::T| value.is_undefined() || *value <= V::T::default();
        compute_all_time_extreme(self, max_from, source, exit, |prev, v| {
            if skipped(&v) {
                prev
            } else if skipped(&prev) {
                v
            } else {
                prev.min(v)
            }
        })
    }
}

fn compute_all_time_extreme<V: StoredVec, A, F>(
    vec: &mut V,
    max_from: V::I,
    source: &impl ReadableVec<V::I, A>,
    exit: &Exit,
    compare: F,
) -> Result<()>
where
    V::T: From<A>,
    A: VecValue,
    F: Fn(V::T, V::T) -> V::T,
{
    let mut prev = None;
    vec.compute_transform(
        max_from,
        source,
        |(i, v, this)| {
            let v = V::T::from(v);
            if prev.is_none() {
                let idx = i.to_usize();
                prev = Some(if idx > 0 {
                    this.collect_one_at(idx - 1).unwrap()
                } else {
                    v.clone()
                });
            }
            let next = compare(prev.take().unwrap(), v);
            prev = Some(next.clone());
            next
        },
        exit,
    )
}
