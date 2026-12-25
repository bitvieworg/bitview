#![doc = include_str!("../README.md")]

mod cluster;
mod linearize;
mod role;
#[cfg(test)]
mod tests;

pub use cluster::{Cluster, served_rate};

pub use linearize::{ANCESTOR_MAX, compare_feerates};
pub use role::{Role, role};
