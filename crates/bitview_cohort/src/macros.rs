/// A cohort family as one table, a row per member: its doc, id variant, field, short and long names, lead and, on
/// every row but the last, `..edge`, its edge to the next member in the family's own unit. The row is the one place the
/// member is written. Emits the collection (each row's doc and lead on its field), the id enum (`define_cohort_id!`),
/// the names (ids are the field names as the series tree keys them) and the edges, one fewer than the members.
macro_rules! cohort_table {
    (
        $(#[$meta:meta])*
        $svis:vis struct $collection:ident<T> as $id:ident;
        names $names:ident;
        $(#[$edges_meta:meta])*
        edges $edges:ident: $edge:ty;
        $(
            $(#[doc = $doc:literal])*
            $variant:ident => $vis:vis $field:ident($short:literal, $long:literal, $lead:literal) $(..$bound:expr)?
        ),+ $(,)?
    ) => {
        $(#[$meta])*
        $svis struct $collection<T> {
            $(
                $(#[doc = $doc])*
                #[cfg_attr(feature = "storage", traversable(lead = $lead))]
                $vis $field: T,
            )+
        }

        define_cohort_id!($id for $collection { $($variant => $field),+ });

        pub const $names: $collection<$crate::CohortName> = $collection {
            $($field: $crate::CohortName::from_field(stringify!($field), $short, $long)),+
        };

        $(#[$edges_meta])*
        pub const $edges: [$edge; $id::ALL.len() - 1] = [$($($bound,)?)+];
    };
}

macro_rules! define_cohort_id {
    (
        $id:ident for $collection:ident {
            $($variant:ident => $field:ident),+ $(,)?
        }
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(u8)]
        pub enum $id {
            $($variant),+
        }

        impl $id {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            #[inline]
            pub const fn index(self) -> usize {
                self as usize
            }

            #[inline]
            pub fn select<T>(self, values: &$collection<T>) -> &T {
                match self {
                    $(Self::$variant => &values.$field),+
                }
            }

            #[inline]
            pub fn select_mut<T>(self, values: &mut $collection<T>) -> &mut T {
                match self {
                    $(Self::$variant => &mut values.$field),+
                }
            }
        }

        impl_cohort_collection!($id for $collection { $($variant => $field),+ });
    };
}

macro_rules! impl_cohort_collection {
    ($id:ident for $collection:ident { $($variant:ident => $field:ident),+ $(,)? }) => {
        impl<T> $collection<T> {
            pub fn as_array(&self) -> [&T; [$($id::$variant),+].len()] {
                [$(&self.$field),+]
            }

            pub fn as_array_mut(&mut self) -> [&mut T; [$($id::$variant),+].len()] {
                [$(&mut self.$field),+]
            }

            pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator {
                self.as_array().into_iter()
            }

            pub fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut T> + ExactSizeIterator {
                self.as_array_mut().into_iter()
            }

            #[cfg(feature = "storage")]
            pub fn par_iter_mut(&mut self) -> impl rayon::iter::ParallelIterator<Item = &mut T>
            where
                T: Send,
            {
                rayon::iter::IntoParallelIterator::into_par_iter(self.as_array_mut())
            }

            pub fn from_fn(mut f: impl FnMut($id) -> T) -> Self {
                Self {
                    $($field: f($id::$variant)),+
                }
            }

            pub fn try_from_fn<E>(mut f: impl FnMut($id) -> Result<T, E>) -> Result<Self, E> {
                Ok(Self {
                    $($field: f($id::$variant)?),+
                })
            }
        }
    };
}
