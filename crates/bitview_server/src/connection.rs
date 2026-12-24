//! How connections are served, how many at once ([`MAX_CONNECTIONS`]), and what closes one that stops
//! moving: a request's head that doesn't arrive within [`HEAD_TIMEOUT`], or a write that takes no byte
//! for [`SEND_STALL`] ([`WANTED_STALL`] while someone waits for what it holds: its place, or its
//! answer's share of a body budget). A request's body is bounded by its route.

use std::{
    future::Future,
    io::{self, IoSlice},
    pin::{Pin, pin},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll, ready},
    time::Duration,
};

use axum::{Router, serve::Listener};
use futures_util::future::poll_immediate;
use hyper::{rt, server::conn::http1};
use hyper_util::{rt::TokioIo, service::TowerToHyperService};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::{TcpListener, TcpStream},
    sync::{Notify, Semaphore, oneshot::Receiver},
    time::{Instant, Sleep, sleep, sleep_until},
};
use tracing::warn;

use crate::{budget, raw_body::RawBodyPermit};

/// Connections served at once: each is an open file, and the block and database files need the rest
/// of the 15,000 the process asks for. One more is accepted and waits for a place, the others in the
/// kernel's queue.
const MAX_CONNECTIONS: usize = 4_096;

/// The most of a request's head kept while the rest of it arrives, past which it is refused: hyper's own limit lets
/// each slow client hold about 400 KB. (A URL can't be longer anyway: the `http` crate takes none past 65,534 bytes.)
const MAX_HEAD_BYTES: usize = 64 * 1024;

/// How often the log says the server is full, at most.
const FULL_LOG: Duration = Duration::from_secs(60);

/// How long a connection may take to send its next request's head (request line and headers), from
/// its accept or from the last answer's last byte being written: one limit on a silent client, a slow
/// head and an idle keep-alive connection. Longer than common proxies keep their own idle connections
/// to a server (cloudflared 90 s, Caddy 2 min), so they close first and send no request on a
/// connection closing here.
const HEAD_TIMEOUT: Duration = Duration::from_secs(150);

/// The same once a client has waited for a place, for every connection open then: idle ones close at
/// once, and one just accepted still has the time its request needs to arrive.
const FULL_HEAD_TIMEOUT: Duration = Duration::from_secs(1);

/// How long a write may make no progress. A client that stops reading would otherwise hold its
/// response, and the admission a large one keeps until sent, for as long as it likes. It's enforced
/// on the socket: while one is blocked, no one polls the response's body.
///
/// Any progress starts it over, but a slow reader's socket takes nothing for a while too: its kernel
/// keeps the window shut until the reader has emptied a large part of its buffer, so a stall lasts
/// about that part divided by the read rate (32 s at 16 KiB/s on macOS, over loopback). The limit
/// therefore picks the slowest reader kept: 15 s kept 64 KiB/s but cut about half the downloads of
/// a 4 MB block at 16 KiB/s, which this one keeps. `TCP_NOTSENT_LOWAT` didn't shorten the stall,
/// and more downloads were cut with it.
const SEND_STALL: Duration = Duration::from_secs(45);

/// The same while a request waits for the body budget this connection's answer holds a permit of, or
/// a client for its place, looked at again every [`STALL_CHECK`]: a request has `REQUEST_TIMEOUT` in
/// all, its answer built after the wait. Longer cuts fewer honest readers, for the stalls above (this
/// cut some at 136 KiB/s, none from 144, measured on macOS), but needs a margin: at 5 s a request
/// asked as the clients stalled had no time left, and stalls began up to 0.2 s after them.
const WANTED_STALL: Duration = Duration::from_millis(4500);

const STALL_CHECK: Duration = Duration::from_secs(1);

/// Serves `starting` over HTTP/1 on every connection `listener` accepts until the `site` is there, then the site for as
/// long as it runs: the connections accepted before keep the first, which closes each after its answer.
/// (`axum::serve` gives hyper no timer, without which hyper times nothing.)
pub async fn serve(mut listener: TcpListener, starting: Router, mut site: Receiver<Router>) -> ! {
    // Turned into routes here, once, not on each request.
    let mut app: Router = starting.with_state(());
    let places = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    let mut round = Arc::new(Round::default());
    let mut logged: Option<Instant> = None;
    loop {
        // axum's accept: a failure is logged and retried, after a second when out of files.
        let (stream, _) = Listener::accept(&mut listener).await;
        if places.available_permits() == 0 {
            std::mem::take(&mut round).hurry();
            if logged.is_none_or(|logged| logged.elapsed() >= FULL_LOG) {
                logged = Some(Instant::now());
                warn!(
                    "All {MAX_CONNECTIONS} connections are taken: new clients wait while idle and \
                     slow ones are closed. Nothing to do, unless this line keeps coming back: then \
                     put a proxy in front (Caddy, Cloudflare), which serves many clients over a few \
                     connections"
                );
            }
        }
        let place = budget::acquire(&places, 1).await.expect("never closed");
        if let Ok(site) = site.try_recv() {
            app = site.with_state(());
        }
        let connection = http1::Builder::new()
            .timer(HeadTimer(Arc::clone(&round)))
            .header_read_timeout(HEAD_TIMEOUT)
            .max_header_size(MAX_HEAD_BYTES)
            .serve_connection(
                TokioIo::new(StallLimited::new(stream, Arc::clone(&places))),
                TowerToHyperService::new(app.clone()),
            );
        let round = Arc::clone(&round);
        tokio::spawn(RawBodyPermit::track(async move {
            let _place = place;
            // Polled once, it wakes this task when the round is hurried: hyper then polls `HeadWait`.
            let mut hurried = pin!(round.hurried.notified());
            poll_immediate(hurried.as_mut()).await;
            // It fails only by its client: gone, too slow, or not speaking HTTP/1.
            let _ = connection.await;
        }));
    }
}

/// The connections accepted since a client last had to wait for a place: hurried together when the
/// next one has to, each once.
#[derive(Default)]
struct Round {
    hurry: AtomicBool,
    hurried: Notify,
}

impl Round {
    /// From now on its connections have [`FULL_HEAD_TIMEOUT`] to send a request's head.
    fn hurry(&self) {
        self.hurry.store(true, Ordering::Release);
        self.hurried.notify_waiters();
    }
}

/// hyper's timer, for all it times here: the wait for a request's head.
struct HeadTimer(Arc<Round>);

impl rt::Timer for HeadTimer {
    fn sleep(&self, duration: Duration) -> Pin<Box<dyn rt::Sleep>> {
        self.sleep_until(std::time::Instant::now() + duration)
    }

    fn sleep_until(&self, deadline: std::time::Instant) -> Pin<Box<dyn rt::Sleep>> {
        Box::pin(HeadWait {
            round: Arc::clone(&self.0),
            hurried: false,
            sleep: Box::pin(sleep_until(deadline.into())),
        })
    }
}

/// [`HEAD_TIMEOUT`], cut to [`FULL_HEAD_TIMEOUT`] once its round is hurried.
struct HeadWait {
    round: Arc<Round>,
    hurried: bool,
    sleep: Pin<Box<Sleep>>,
}

impl rt::Sleep for HeadWait {}

impl Future for HeadWait {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if !self.hurried && self.round.hurry.load(Ordering::Acquire) {
            self.hurried = true;
            let deadline = self.sleep.deadline() - (HEAD_TIMEOUT - FULL_HEAD_TIMEOUT);
            self.sleep.as_mut().reset(deadline);
        }
        self.sleep.as_mut().poll(cx)
    }
}

/// A stream whose writes are limited by [`SEND_STALL`], and [`WANTED_STALL`] while others wait.
struct StallLimited {
    stream: TcpStream,
    places: Arc<Semaphore>,
    stall: Pin<Box<Sleep>>,
    /// Since when a write has made no progress.
    stalled: Option<Instant>,
}

impl StallLimited {
    fn new(stream: TcpStream, places: Arc<Semaphore>) -> Self {
        Self {
            stream,
            places,
            stall: Box::pin(sleep(SEND_STALL)),
            stalled: None,
        }
    }

    /// A write's outcome: if pending, an error once it has been for its limit.
    fn limit(
        &mut self,
        cx: &mut Context<'_>,
        write: Poll<io::Result<usize>>,
    ) -> Poll<io::Result<usize>> {
        if write.is_ready() {
            self.stalled = None;
            return write;
        }
        let since = *self.stalled.get_or_insert_with(|| {
            let now = Instant::now();
            self.stall.as_mut().reset(now + WANTED_STALL);
            now
        });
        loop {
            ready!(self.stall.as_mut().poll(cx));
            if since.elapsed() >= SEND_STALL || self.wanted() {
                return Poll::Ready(Err(io::ErrorKind::TimedOut.into()));
            }
            self.stall.as_mut().reset(Instant::now() + STALL_CHECK);
        }
    }

    /// Whether a client waits for this connection's place, or a request for its answer's budget.
    fn wanted(&self) -> bool {
        budget::wanted(&self.places) || RawBodyPermit::wanted()
    }
}

impl AsyncRead for StallLimited {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_read(cx, buf)
    }
}

impl AsyncWrite for StallLimited {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        let write = Pin::new(&mut this.stream).poll_write(cx, buf);
        this.limit(cx, write)
    }

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        let write = Pin::new(&mut this.stream).poll_write_vectored(cx, bufs);
        this.limit(cx, write)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_shutdown(cx)
    }
}
