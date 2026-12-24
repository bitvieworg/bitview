//! Limits that whoever holds a part of can tell is waited for: a wait alone holds its semaphore
//! weakly, so the weak count says whether there is one.

use std::sync::Arc;

use tokio::sync::{AcquireError, OwnedSemaphorePermit, Semaphore};

/// `units` of `budget`, [`wanted`] while they aren't free and this waits.
pub async fn acquire(
    budget: &Arc<Semaphore>,
    units: u32,
) -> Result<OwnedSemaphorePermit, AcquireError> {
    if let Ok(permit) = Arc::clone(budget).try_acquire_many_owned(units) {
        return Ok(permit);
    }
    let _waiting = Arc::downgrade(budget);
    Arc::clone(budget).acquire_many_owned(units).await
}

pub fn wanted(budget: &Arc<Semaphore>) -> bool {
    Arc::weak_count(budget) > 0
}
