use std::{
    sync::{Arc, Mutex},
    thread,
};

use bitview_plugin::UpdateContext;
use bitview_error::{Error, Result};
use rayon::Scope;
use tracing::error;

use crate::{STACK_SIZE, serial};

/// The first error of the roots, returned once the scope ends: a failure before a shutdown's stop.
/// Once it holds one, no queued root starts.
pub type Failed = Mutex<Option<Error>>;

/// Logs a failure at once: the roots still running can take minutes to end, and a pending shutdown
/// may end the process before the error returned gets anywhere.
fn record(failed: &Failed, result: Result<()>) {
    if let Err(err) = result {
        // (Where the disk lacks room the process doesn't end: the start waits, and says so.)
        if !err.is_shutdown() && err.no_room().is_none() {
            error!("Compute failed, the process ends once the plugins still running do: {err}");
        }
        let mut slot = failed.lock().unwrap();
        if slot.as_ref().is_none_or(Error::is_shutdown) {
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
/// worker to come free, the caller too once `own` is done; every error goes to `failed`.
/// The roots are broadcast jobs, which only their own worker runs, so no worker waiting in a join
/// can take one and hold its own work until the root ends, as it can a whole plugin pushed by a
/// join or a spawn; the caller's copy does nothing, or `own`'s waits would take roots. Call it with
/// the pool otherwise idle: a worker already waiting inside another job would run roots there. In
/// the bench's serial CPU recompute `own` runs, then the roots in order. Once a shutdown is pending
/// or one of them failed, no root starts; a running one ends with the shutdown's error at its next
/// check. None ever blocks on a shutdown: a root can run on top of another's guarded write.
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
) {
    let queue = offer(scope, failed, context, roots);
    record(failed, own());
    drain(scope, &queue, failed, context);
}

/// Launches one root on a pool worker other than the caller, as [`spread`] does its own. Another
/// worker waiting in a join or `par_iter` (such as addresses, transactions, or the mining chain)
/// may still pop its broadcast copy and run this root nested, so callers should only offload
/// shorter non-critical roots here. Runs synchronously in place in serial CPU recompute mode or on
/// a single-thread pool.
pub fn spawn_root<'s>(
    scope: &Scope<'s>,
    failed: &'s Failed,
    context: UpdateContext<'s>,
    root: Root<'s>,
) {
    let queue = offer(scope, failed, context, vec![root]);
    if serial::enabled() || rayon::current_num_threads() <= 1 {
        drain(scope, &queue, failed, context);
    }
}

type Queue<'s> = Mutex<Vec<Root<'s>>>;

/// Queues the roots for every worker but the caller, whose copy skips them: left to it, a later
/// join on the caller would pick them up and nest them. Serially, nobody takes them but the caller.
fn offer<'s>(
    scope: &Scope<'s>,
    failed: &'s Failed,
    context: UpdateContext<'s>,
    mut roots: Vec<Root<'s>>,
) -> Arc<Queue<'s>> {
    roots.reverse();
    let queue = Arc::new(Mutex::new(roots));
    if !serial::enabled() {
        let caller = rayon::current_thread_index();
        debug_assert!(caller.is_some(), "roots start from a pool worker, or every copy drains");
        let shared = queue.clone();
        scope.spawn_broadcast(move |scope, broadcast| {
            if Some(broadcast.index()) != caller {
                drain(scope, &shared, failed, context);
            }
        });
    }
    queue
}

fn drain<'s>(
    scope: &Scope<'s>,
    queue: &Queue<'s>,
    failed: &Failed,
    context: UpdateContext<'s>,
) {
    while failed.lock().unwrap().is_none() {
        // The queue's lock drops here, before the root runs: held while it waits on a join, every
        // other worker's copy would wait on it, and the join on them.
        let Some(root) = queue.lock().unwrap().pop() else {
            return;
        };
        record(failed, context.exit().check().map_err(Error::from).and_then(|()| root(scope)));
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
