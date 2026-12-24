use bitview_primitives::{
    PercentileId, RarityPercentileId, percentile_table, rarity_percentile_table,
};
use bitview_traversable::Traversable;

macro_rules! percentile_collection {
    (
        [$name:ident $of:literal $opens:ident] $id:ident, $values:ident: [$ty:ty; $len:ident];
        $($variant:ident => $field:ident, $value:expr, $doc:literal, $word:literal, $lead:literal;)*
    ) => {
        #[derive(Clone, Traversable)]
        #[traversable(choice = $of, opens = $opens)]
        pub struct $name<T> {
            $(#[doc = $doc] #[traversable(lead = $lead, choice = $word)] pub $field: T,)*
        }

        impl<T> $name<T> {
            pub fn try_from_fn<E>(mut f: impl FnMut($id) -> Result<T, E>) -> Result<Self, E> {
                Ok(Self {
                    $($field: f($id::$variant)?,)*
                })
            }

            pub fn from_fn(mut f: impl FnMut($id) -> T) -> Self {
                let Ok(this) = Self::try_from_fn(|id| Ok::<_, !>(f(id)));
                this
            }

            pub fn get(&self, id: $id) -> &T {
                match id {
                    $($id::$variant => &self.$field,)*
                }
            }

            pub fn iter(&self) -> impl Iterator<Item = &T> {
                [$(&self.$field),*].into_iter()
            }

            pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
                [$(&mut self.$field),*].into_iter()
            }
        }
    };
}

percentile_table!(percentile_collection, ByPercentile, "Share of what they hold", median);
rarity_percentile_table!(percentile_collection, RarityPercentiles, "Rarity band", p5);

impl<T> RarityPercentiles<T> {
    pub fn boundary_refs(&self) -> [&T; 10] {
        RarityPercentileId::BOUNDARIES.map(|id| self.get(id))
    }
}
