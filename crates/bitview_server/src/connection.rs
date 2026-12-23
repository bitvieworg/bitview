//! How connections are served, and what closes one that stops moving: a request's head that doesn't
//! arrive within [`HEAD_TIMEOUT`], or a write that takes no byte for [`SEND_STALL`] ([`WANTED_STALL`]
//! while a request waits for what it holds). A request's body is bounded by its route.

use std::{
    future::Future,
    io::{self, IoSlice},
    pin::Pin,
    task::{Context, Poll, ready},
    time::Duration,
};

use axum::{Router, serve::Listener};
use hyper::server::conn::http1;
use hyper_util::{
    rt::{TokioIo, TokioTimer},
    service::TowerToHyperService,
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::{TcpListener, TcpStream},
    select,
    sync::oneshot::Receiver,
    time::{Instant, Sleep, sleep},
};

use crate::raw_body::RawBodyPermit;

/// How long a connection may take to send its next request's head (request line and headers), from
/// its accept or from the last answer's last byte being written: one limit on a silent client, a slow
/// head and an idle keep-alive connection. Longer than common proxies keep their own idle connections
/// to a server (cloudflared 90 s, Caddy 2 min), so they close first and send no request on a
/// connection closing here.
const HEAD_TIMEOUT: Duration = Duration::from_secs(150);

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

/// The same while a request waits for the body budget this connection's answer holds a permit of,
/// looked at again every [`STALL_CHECK`]: that request has `REQUEST_TIMEOUT` in all, its answer
/// built after the wait. Longer cuts fewer honest readers, for the stalls above (this cut some at
/// 136 KiB/s, none from 144, measured on macOS), but needs a margin: at 5 s a request asked as the
/// clients stalled had no time left, and stalls began up to 0.2 s after them.
const WANTED_STALL: Duration = Duration::from_millis(4500);

const STALL_CHECK: Duration = Duration::from_secs(1);

/// Serves `starting` until the `site` is there, then the site for as long as it runs: the connections accepted
/// before keep the first, which closes each after its answer.
pub async fn serve(mut listener: TcpListener, starting: Router, site: Receiver<Router>) {
    let site = select! {
        site = site => site,
        never = accept(&mut listener, starting) => never,
    };
    if let Ok(site) = site {
        accept(&mut listener, site).await
    }
}

/// Serves `app` over HTTP/1 on every connection `listener` accepts.
/// (`axum::serve` gives hyper no timer, without which hyper times nothing.)
async fn accept(listener: &mut TcpListener, app: Router) -> ! {
    let mut http = http1::Builder::new();
    http.timer(TokioTimer::new())
        .header_read_timeout(HEAD_TIMEOUT);
    // Turned into routes here, once, not on each request.
    let app: Router = app.with_state(());
    loop {
        // axum's accept: a failure is logged and retried, after a second when out of files.
        let (stream, _) = Listener::accept(listener).await;
        let connection = http.serve_connection(
            TokioIo::new(StallLimited::new(stream)),
            TowerToHyperService::new(app.clone()),
        );
        // It fails only by its client: gone, too slow, or not speaking HTTP/1.
        tokio::spawn(RawBodyPermit::track(connection));
    }
}

/// A stream whose writes are limited by [`SEND_STALL`], and [`WANTED_STALL`] while others wait.
struct StallLimited {
    stream: TcpStream,
    stall: Pin<Box<Sleep>>,
    /// Since when a write has made no progress.
    stalled: Option<Instant>,
}

impl StallLimited {
    fn new(stream: TcpStream) -> Self {
        Self {
            stream,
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
            if since.elapsed() >= SEND_STALL || RawBodyPermit::wanted() {
                return Poll::Ready(Err(io::ErrorKind::TimedOut.into()));
            }
            self.stall.as_mut().reset(Instant::now() + STALL_CHECK);
        }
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
