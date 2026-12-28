mod links;
mod media;
mod pages;
mod server;
mod services;

use std::env;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
#[tokio::main]
async fn main() {
    let router = server::router();

    let addr = server_addr();
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("failed to bind {addr}: {err}");
            return;
        }
    };
    services::start_cache().await;
    if let Err(err) = axum::serve(listener, router).await {
        eprintln!("server error: {err}");
    }
}

fn server_addr() -> SocketAddr {
    let port = env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3000);
    let ip = env::var("IP")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    SocketAddr::new(ip, port)
}
