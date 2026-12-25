#![doc = include_str!("../README.md")]
#![warn(unreachable_pub)]

mod database;
mod error;
mod region;

pub use database::Database;
#[cfg(unix)]
pub use database::data_file::{advise_read, free_space};
pub use database::data_file::set_page_cache;
pub use database::tails::TAIL_BYTES;
pub use error::{Error, Result};
pub use region::residency::{is_mapped_range_resident, should_advise_range};
pub use region::{Reader, Region, RegionMetadata};

pub const PAGE_SIZE: usize = 4096;
