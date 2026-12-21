use std::sync::Arc;

use axum::body::Bytes;
use bitview_query::{Error, Result};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// One admitted response, from allocation until its body is sent.
pub struct RawBodyPermit {
    _permit: OwnedSemaphorePermit,
}

impl RawBodyPermit {
    /// Eight concurrent responses for dedicated fixed-slot budgets (e.g. raw blocks at up to
    /// 4 MB each, 32 MB in all).
    #[cfg(feature = "full-api")]
    pub const CAPACITY: usize = 8;

    /// Bodies at least this large keep their permit until sent; smaller ones release it once
    /// built, so slow clients of small responses can't hold every permit. Build concurrency
    /// stays bounded either way.
    const RETAINED_FROM: usize = 256 * 1024;

    /// Byte budget for `chain_bodies` in `RETAINED_FROM` (256 KiB) units: 64 MiB of bodies up
    /// to 8 MiB each in flight under slow readers, while concurrent ~1 MiB responses saturate
    /// all query workers without waiting. A larger body is charged 8 MiB (see [`Self::units`]),
    /// so the bytes held can pass 64 MiB by what those bodies hold past 8 MiB each.
    pub const CHAIN_BODY_UNITS: usize = 64 * 1024 * 1024 / Self::RETAINED_FROM;

    pub fn retains(len: usize) -> bool {
        len >= Self::RETAINED_FROM
    }

    /// Units charged against `chain_bodies` for a body of `len` bytes, clamped to
    /// `CHAIN_BODY_UNITS / 8` (8 MiB = 32 units) so an oversized body never deadlocks and at
    /// least 8 concurrent large bodies fit in `chain_bodies` (keeping 2–3 slow readers on 72 MB
    /// pages from exhausting the budget and 504ing block txid lists or other large pages).
    pub fn units(len: usize) -> u32 {
        len.div_ceil(Self::RETAINED_FROM)
            .clamp(1, Self::CHAIN_BODY_UNITS / 8) as u32
    }

    pub fn try_acquire(budget: &Arc<Semaphore>, units: u32) -> Option<Self> {
        let _permit = budget.clone().try_acquire_many_owned(units).ok()?;
        Some(Self { _permit })
    }

    pub async fn acquire(budget: &Arc<Semaphore>, units: u32) -> Result<Self> {
        let _permit = budget
            .clone()
            .acquire_many_owned(units)
            .await
            .map_err(|_| Error::Internal("response admission closed"))?;
        Ok(Self { _permit })
    }

    /// `bytes`, holding this permit until they are sent.
    pub fn bytes(self, bytes: Bytes) -> Bytes {
        Bytes::from_owner(Retained {
            bytes,
            _permit: self,
        })
    }
}

/// A body and the permit dropped with it.
struct Retained {
    bytes: Bytes,
    _permit: RawBodyPermit,
}

impl AsRef<[u8]> for Retained {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}
