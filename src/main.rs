use std::env;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const DEFAULT_ADDR: &str = "127.0.0.1:7878";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_ADDR.to_string());

    let listener = TcpListener::bind(&addr).await?;
    println!("Echo server listening on {addr}");

    loop {
        let (socket, peer) = listener.accept().await?;
        tokio::spawn(async move {
            println!("Client connected: {peer}");
            if let Err(e) = handle_connection(socket).await {
                eprintln!("Connection error from {peer}: {e}");
            }
            println!("Client disconnected: {peer}");
        });
    }
}

async fn handle_connection(mut socket: TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    let mut buf = [0u8; 4096];
    loop {
        let n = socket.read(&mut buf).await?;
        if n == 0 {
            // Peer closed the connection.
            return Ok(());
        }
        socket.write_all(&buf[..n]).await?;
    }
}