//! Website router for Bitview: the site embedded in the build, minified at startup.
//!
//! This crate provides website serving without any Bitview data layer dependencies.
//!
//! See the `website` example for how to run a standalone server.

mod cards;
mod error;
mod handlers;
mod minify;
mod page_info;
mod router;
mod said;
mod website;

pub(crate) use error::Error;
pub use cards::{Card, ROUTE as CARD_ROUTE, Recipe as CardRecipe, card, recipe as card_recipe};
pub use handlers::moved;
pub use router::router;
pub use said::Said;
pub use website::{content_type, former_names};

/// Our logo, for a page shown before the site is there to serve it.
pub const LOGO: &str = include_str!("../website/assets/logo/logo.svg");
