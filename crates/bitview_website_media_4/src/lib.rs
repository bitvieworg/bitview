//! The pictures and films of Bitview's website whose file names start with any other character, for `bitview_website`'s build to
//! embed: crates.io takes no crate over 10 MB.

/// The folder they are in, each at its path in the site.
pub const WEBSITE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/website");
