use std::{
    sync::{Arc, Mutex},
    thread,
};

use bitview_plugin::UpdateContext;
use bitview_error::{Error, Result};
use rayon::Scope;
use tracing::error;

use crate::{STACK_SIZE, serial};

/// The first error of the roots, reported once the scope ends.
pub type Failed = Mutex<Option<Error>>;

fn record(failed: &Failed, result: Result<()>) {
    if let Err(err) = result {
        let mut slot = failed.lock().unwrap();
        if slot.is_some() {
            error!("Additional compute branch failed: {err}");
        } else {
            *slot = Some(err);
        }
    }
}

/// Runs `work` on a dedicated OS thread with [`STACK_SIZE`] outside rayon's pool so no worker
/// waiting in a join can steal it; errors go to `failed` (in serial CPU mode `work` runs inline).
///
/// Because `work` runs outside rayon's pool, any parallel call it makes is injected into the
/// global pool: it waits behind local work, and the worker that takes it runs it whole. Prefer
/// forking single-threaded branches and keeping parallel ones in place on the pool worker.
pub fn fork_branch<'s, 'e>(
    threads: &'s thread::Scope<'s, 'e>,
    failed: &'s Failed,
    name: &str,
    work: impl FnOnce() -> Result<()> + Send + 's,
) -> Result<()> {
    if serial::enabled() {
        return work();
    }
    thread::Builder::new()
        .name(name.into())
        .stack_size(STACK_SIZE)
        .spawn_scoped(threads, move || record(failed, work()))
        .map_err(|err| Error::from(err).context(format!("spawning {name} thread")))?;
    Ok(())
}

/// A branch that holds its worker for long: a plugin's loop over the blocks, or a chain of them.
/// Boxed, as the roots are different closures queued together.
pub type Root<'s> = Box<dyn FnOnce(&Scope<'s>) -> Result<()> + Send + 's>;

/// Runs `own` on the caller and the roots on the other workers, each root taken by the first
/// worker to come free, the caller too once `own` is done; errors from the roots go to `failed`.
/// The roots are broadcast jobs, which only their own worker runs, so no worker waiting in a join
/// can take one and hold its own work until the root ends, as it can a whole plugin pushed by a
/// join or a spawn; the caller's copy does nothing, or `own`'s waits would take roots. Call it with
/// the pool otherwise idle: a worker already waiting inside another job would run roots there. In
/// the bench's serial CPU recompute `own` runs, then the roots in order. Once a shutdown is pending, no root
/// starts (the drainers park) and a running one parks at its next plugin: the process exits when the
/// sections under way end.
///
/// Inside a root, the same holds for every rayon join: its pushed side can be taken by a worker
/// waiting in any other join and is run to its end first. So a root never pushes a whole plugin
/// onto rayon's pool: independent single-threaded branches fork onto dedicated OS threads via
/// [`fork_branch`], while parallel plugins run in place on the pool worker.
pub fn spread<'s>(
    scope: &Scope<'s>,
    failed: &'s Failed,
    context: UpdateContext<'s>,
    roots: Vec<Root<'s>>,
    own: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let queue = Arc::new(Mutex::new(roots.into_iter().rev().collect::<Vec<_>>()));
    if !serial::enabled() {
        let caller = rayon::current_thread_index();
        debug_assert!(caller.is_some(), "spread runs on a pool worker, or every copy drains");
        let shared = queue.clone();
        scope.spawn_broadcast(move |scope, broadcast| {
            if Some(broadcast.index()) != caller {
                drain(scope, &shared, failed, context);
            }
        });
    }
    let own = own();
    drain(scope, &queue, failed, context);
    own
}

/// Launches one root on a pool worker other than the caller using the same broadcast dispatch as
/// [`spread`]: skipping the caller's copy stops a subsequent join on the caller from picking up
/// this root and nesting it. Another worker waiting in a join or `par_iter` (such as addresses,
/// transactions, or the mining chain) may still pop its broadcast copy and run this root nested,
/// so callers should only offload shorter non-critical roots here. Runs synchronously in place in
/// serial CPU recompute mode or on a single-thread pool.
pub fn spawn_root<'s>(
    scope: &Scope<'s>,
    failed: &'s Failed,
    context: UpdateContext<'s>,
    root: Root<'s>,
) {
    if serial::enabled() || rayon::current_num_threads() <= 1 {
        context.exit().park_if_shutting_down();
        record(failed, root(scope));
        return;
    }
    let caller = rayon::current_thread_index();
    let slot = Arc::new(Mutex::new(Some(root)));
    scope.spawn_broadcast(move |scope, broadcast| {
        if Some(broadcast.index()) != caller {
            // Drop the lock before running `root`: a Rust 2024 let-chain holds the temporary
            // `MutexGuard` across the `if` body, deadlocking every other worker's broadcast copy
            // if `root` waits on a rayon join.
            let root = slot.lock().unwrap().take();
            if let Some(root) = root {
                context.exit().park_if_shutting_down();
                record(failed, root(scope));
            }
        }
    });
}

fn drain<'s>(
    scope: &Scope<'s>,
    queue: &Mutex<Vec<Root<'s>>>,
    failed: &Failed,
    context: UpdateContext<'s>,
) {
    loop {
        context.exit().park_if_shutting_down();
        let Some(root) = queue.lock().unwrap().pop() else {
            return;
        };
        record(failed, root(scope));
    }
}

/// Where two branches meet: each hands its value over, and the second to arrive runs `then` with
/// both, in place (or takes `(left, right, then)` to schedule it via [`spawn_root`]). Neither
/// waits for the other; one that fails never arrives, so `then` never runs.
pub struct Meet<A, B, F> {
    slots: Mutex<Slots<A, B, F>>,
}

struct Slots<A, B, F> {
    left: Option<A>,
    right: Option<B>,
    then: Option<F>,
}

impl<A, B, F> Slots<A, B, F> {
    fn met(&mut self) -> Option<(A, B, F)> {
        match (self.left.take(), self.right.take()) {
            (Some(left), Some(right)) => Some((left, right, self.then.take().expect("met twice"))),
            (left, right) => {
                (self.left, self.right) = (left, right);
                None
            }
        }
    }
}

impl<A, B, F: FnOnce(A, B) -> Result<()>> Meet<A, B, F> {
    pub fn new(then: F) -> Self {
        Self {
            slots: Mutex::new(Slots {
                left: None,
                right: None,
                then: Some(then),
            }),
        }
    }

    pub fn take_left(&self, value: A) -> Option<(A, B, F)> {
        let mut slots = self.slots.lock().unwrap();
        slots.left = Some(value);
        slots.met()
    }

    pub fn take_right(&self, value: B) -> Option<(A, B, F)> {
        let mut slots = self.slots.lock().unwrap();
        slots.right = Some(value);
        slots.met()
    }

    pub fn left(&self, value: A) -> Result<()> {
        self.take_left(value)
            .map_or(Ok(()), |(left, right, then)| then(left, right))
    }

    pub fn right(&self, value: B) -> Result<()> {
        self.take_right(value)
            .map_or(Ok(()), |(left, right, then)| then(left, right))
    }
}
