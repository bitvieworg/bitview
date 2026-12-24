use bitview_website::{Said, router};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    // (3111 when 3110 is taken, so the example runs beside a local server.)
    let listener = match TcpListener::bind(("0.0.0.0", 3110)).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("port 3110 unavailable ({error}), trying 3111");
            TcpListener::bind(("0.0.0.0", 3111)).await?
        }
    };
    println!("website server listening on {}", listener.local_addr()?);
    axum::serve(listener, router(false, None, async |_, _| Said::PLAIN)).await
}
