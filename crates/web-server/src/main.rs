use std::net::SocketAddr;
use std::path::PathBuf;

use axum::Router;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let web_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../frontend/web");
    let app = Router::new().fallback_service(ServeDir::new(web_dir));
    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));

    println!("serving http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind 127.0.0.1:8080");
    axum::serve(listener, app).await.expect("serve wasm frontend");
}
