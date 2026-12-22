use std::{
    cell::RefCell,
    pin::Pin,
    sync::{Arc, Weak},
    task::{Context, Poll, ready},
};

use axum::body::{Body, Bytes};
use bitview_query::{Error, Result};
use http_body::{Frame, SizeHint};
use tokio::{
    sync::{OwnedSemaphorePermit, Semaphore},
    task::futures::TaskLocalFuture,
    task_local,
};

task_local! {
    /// The permit of the last body this connection sent bytes of: hyper polls a connection's bodies
    /// and writes its socket in one task.
    static SENDING: RefCell<Weak<RawBodyPermit>>;
}

/// One admitted response, from allocation until its body is sent.
pub struct RawBodyPermit {
    permit: OwnedSemaphorePermit,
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
        let permit = budget.clone().try_acquire_many_owned(units).ok()?;
        Some(Self { permit })
    }

    pub async fn acquire(budget: &Arc<Semaphore>, units: u32) -> Result<Self> {
        // Counted by `wanted` for as long as this waits, given up included.
        let _waiting = Arc::downgrade(budget);
        let permit = budget
            .clone()
            .acquire_many_owned(units)
            .await
            .map_err(|_| Error::Internal("response admission closed"))?;
        Ok(Self { permit })
    }

    /// `connection`, able to ask [`Self::wanted`].
    pub fn track<F: Future>(connection: F) -> TaskLocalFuture<RefCell<Weak<Self>>, F> {
        SENDING.scope(RefCell::default(), connection)
    }

    /// Whether a request waits for the budget this connection's unsent answer holds a permit of.
    /// Only waiting requests hold a budget weakly.
    pub fn wanted() -> bool {
        SENDING.with(|sending| {
            let held = sending.borrow().upgrade();
            held.is_some_and(|held| Arc::weak_count(held.permit.semaphore()) > 0)
        })
    }

    /// `body`, holding this permit until its last byte is sent: hyper drops a body once it takes
    /// its last frame, but the frame's bytes only once written, so every frame holds it.
    pub fn hold(self, body: Body) -> Body {
        Body::new(Held {
            body,
            permit: Arc::new(self),
        })
    }
}

struct Held {
    body: Body,
    permit: Arc<RawBodyPermit>,
}

/// A frame's bytes and the permit dropped with the last of them.
struct Retained {
    bytes: Bytes,
    _permit: Arc<RawBodyPermit>,
}

impl AsRef<[u8]> for Retained {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

impl http_body::Body for Held {
    type Data = Bytes;
    type Error = axum::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<std::result::Result<Frame<Bytes>, axum::Error>>> {
        let this = self.get_mut();
        let frame = ready!(Pin::new(&mut this.body).poll_frame(cx));
        // (No connection polls a body the server itself reads.)
        let _ = SENDING.try_with(|sending| sending.replace(Arc::downgrade(&this.permit)));
        Poll::Ready(frame.map(|frame| {
            frame.map(|frame| {
                frame.map_data(|bytes| {
                    Bytes::from_owner(Retained {
                        bytes,
                        _permit: Arc::clone(&this.permit),
                    })
                })
            })
        }))
    }

    fn is_end_stream(&self) -> bool {
        self.body.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.body.size_hint()
    }
}
