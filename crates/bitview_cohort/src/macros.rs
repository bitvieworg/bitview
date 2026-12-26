/// A cohort family as one table, a row per member: its doc, id variant, field, short and long names and lead. The row is
/// the one place the member is written. Emits the collection (each row's doc and lead on its field), the id enum
/// (`define_cohort_id!`) and the names: an id is the field's name as the series tree keys it, or `= ".."` says it. A family
/// with `edges` has on every row but the last `..edge`, its edge to the next member in the family's own unit.
macro_rules! cohort_table {
    (
        $(#[$meta:meta])*
        $svis:vis struct $collection:ident<T> as $id:ident;
        choice $family:expr $(, opens $opens:ident)?;
        $(
            $(#[$edges_meta:meta])*
            edges $edges:ident: $edge:ty;
        )?
        names $names:ident;
        $(
            $(#[doc = $doc:literal])*
            $variant:ident => $vis:vis $field:ident $(= $named:literal)? ($short:literal, $long:literal, $lead:expr) $(..$bound:expr)?
        ),+ $(,)?
    ) => {
        $(#[$meta])*
        #[cfg_attr(feature = "storage", traversable(choice = $family $(, opens = $opens)?))]
        $svis struct $collection<T> {
            $(
                $(#[doc = $doc])*
                #[cfg_attr(feature = "storage", traversable(lead = $lead, choice = $short))]
                $vis $field: T,
            )+
        }

        define_cohort_id!($id for $collection { $($variant => $field),+ });

        pub const $names: $collection<$crate::CohortName> = $collection {
            $($field: $crate::CohortName::from_field(stringify!($field), $short, $long)$(.with_id($named))?),+
        };

        cohort_edges!([$($($bound,)?)+] $($(#[$edges_meta])* $edges: [$edge; $id::ALL.len() - 1])?);
    };
}

/// The edges of a `cohort_table!`, one fewer than the members; a family that names none has none.
macro_rules! cohort_edges {
    ([]) => {};
    ([$($bound:expr,)+] $(#[$meta:meta])* $edges:ident: $array:ty) => {
        $(#[$meta])*
        pub const $edges: $array = [$($bound),+];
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
            pub const fn select<T>(self, values: &$collection<T>) -> &T {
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
