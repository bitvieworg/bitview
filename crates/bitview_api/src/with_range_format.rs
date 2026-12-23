/// The forms a range bound is written in: the one text its schema, its docs and every refusal to
/// parse one name.
macro_rules! bound_forms {
    () => {
        "a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC \
         timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no \
         UTC offset)"
    };
}

/// Expands a struct definition by appending the shared range fields (`start`, `end`, `limit`),
/// then the fields of an optional trailing block. Used to keep `DataRangeFormat`,
/// `SeriesSelection` and `ComputeSelection` in sync without `#[serde(flatten)]`, since
/// `deny_unknown_fields` is silently inert through any flatten chain. A renamed field's former
/// name goes in the server's `FORMER_PARAMS` (`json_error.rs`), so its 400 names the fix.
macro_rules! with_range {
    (
        $(#[$attr:meta])*
        pub struct $name:ident {
            $($body:tt)*
        }
        $({ $($tail:tt)* })?
    ) => {
        $(#[$attr])*
        pub struct $name {
            $($body)*
            #[doc = concat!("Inclusive start: ", bound_forms!(), ". On a date index, a year written as a position past the rows (`2024` on `year1`) is refused: write `2024-01-01`. A date or timestamp selects the time bucket that holds it; on `height`, the first block at or after it (a date is midnight UTC) by the running maximum of block times, so a block in range can be stamped a little before it; on `difficulty_epoch` and `halving_epoch`, the epoch holding that block.")]
            #[serde(default)]
            pub start: Option<$crate::RangeIndex>,

            #[doc = concat!("Exclusive end: ", bound_forms!(), ". A date or timestamp selects a row as `start` does, and that row is left out: on `month1`, `end=2025-02-28` still falls in February, so with `start=2025-02-01` nothing returns; `end=2025-03-01` includes February.")]
            #[serde(default)]
            pub end: Option<$crate::RangeIndex>,

            /// Maximum number of values to return; with `end` too, the tighter of the two applies. Omitted, the rest of the range.
            #[serde(default, deserialize_with = "crate::de_plain")]
            pub limit: Option<$crate::Limit>,
            $($($tail)*)?
        }
    };
}

/// [`with_range`] plus `format`.
macro_rules! with_range_format {
    (
        $(#[$attr:meta])*
        pub struct $name:ident {
            $($body:tt)*
        }
    ) => {
        with_range! {
            $(#[$attr])*
            pub struct $name {
                $($body)*
            }
            {
                #[serde(default)]
                pub format: $crate::Format,
            }
        }
    };
}
