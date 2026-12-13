mod parser;

use std::collections::HashMap;
use std::env;
use std::sync::Arc;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;

use parser::{Command, parse_command};

const DEFAULT_ADDR: &str = "127.0.0.1:7878";

type Store = Arc<Mutex<HashMap<String, String>>>;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_ADDR.to_string());

    let listener = TcpListener::bind(&addr).await?;
    let store: Store = Arc::new(Mutex::new(HashMap::new()));
    println!("KV server listening on {addr}");

    loop {
        let (socket, peer) = listener.accept().await?;
        let store = Arc::clone(&store);
        tokio::spawn(async move {
            println!("Client connected: {peer}");
            if let Err(e) = handle_connection(socket, store).await {
                eprintln!("Connection error from {peer}: {e}");
            }
            println!("Client disconnected: {peer}");
        });
    }
}

async fn handle_connection(
    socket: TcpStream,
    store: Store,
) -> Result<(), Box<dyn std::error::Error>> {
    let (reader, mut writer) = socket.into_split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    loop {
        line.clear();
        let n = reader.read_line(&mut line).await?;
        if n == 0 {
            // Peer closed the connection.
            return Ok(());
        }

        let response = match parse_command(&line) {
            Ok(Command::Get(key)) => {
                let store = store.lock().await;
                match store.get(&key) {
                    Some(value) => format!("{value}\n"),
                    None => "(nil)\n".to_string(),
                }
            }
            Ok(Command::Set { key, value }) => {
                let mut store = store.lock().await;
                store.insert(key, value);
                "+OK\n".to_string()
            }
            Ok(Command::Del(key)) => {
                let mut store = store.lock().await;
                let removed = store.remove(&key).is_some();
                if removed { ":1\n".to_string() } else { ":0\n".to_string() }
            }
            Err(e) => format!("-ERR {e}\n"),
        };

        writer.write_all(response.as_bytes()).await?;
    }
}