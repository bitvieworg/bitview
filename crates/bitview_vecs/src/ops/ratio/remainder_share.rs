use std::{marker::PhantomData, ops::Sub};

use vecdb::BinaryTransform;

use super::Quotient;

/// What `part` leaves of `whole`, as a share of `whole`: `(whole - part) / whole`. One view over
/// both sources, so a read decodes `whole` once.
pub struct RemainderShare<P>(PhantomData<P>);

impl<T, P> BinaryTransform<T, T, P> for RemainderShare<P>
where
    T: Sub<Output = T> + Copy,
    Quotient<P>: BinaryTransform<T, T, P>,
{
    #[inline(always)]
    fn apply(whole: T, part: T) -> P {
        Quotient::apply(whole - part, whole)
    }
}
