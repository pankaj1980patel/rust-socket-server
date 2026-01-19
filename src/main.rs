use axum::routing::get;
use socketioxide::{SocketIo, extract::SocketRef};

use jemallocator::Jemalloc;

#[global_allocator]
static GLOBAL: Jemalloc = Jemalloc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pid = std::process::id();
    println!("Server PID: {}", pid);

    let (layer, io) = SocketIo::new_layer();

    // Register a handler for the default namespace
    io.ns("/", async |s: SocketRef| {
        s.on("message", async |s: SocketRef| {
            s.emit("message-back", "Hello World!").ok();
        });
    });

    let app = axum::Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .layer(layer);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
