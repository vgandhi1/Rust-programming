use std::collections::HashMap;
use std::sync::Arc;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::OwnedWriteHalf;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;

const DEFAULT_PORT: u16 = 8080;

type ClientId = u64;
type Clients = Arc<Mutex<HashMap<ClientId, OwnedWriteHalf>>>;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(DEFAULT_PORT);

    let listener = TcpListener::bind(("0.0.0.0", port)).await?;
    let clients: Clients = Arc::new(Mutex::new(HashMap::new()));
    let mut next_id: ClientId = 1;

    println!("Chat server listening on port {port}");
    println!("Connect with: nc localhost {port}");

    loop {
        let (stream, addr) = listener.accept().await?;
        let client_id = next_id;
        next_id += 1;

        let clients = Arc::clone(&clients);
        tokio::spawn(async move {
            if let Err(err) = handle_client(stream, client_id, clients).await {
                eprintln!("Client {client_id} ({addr}) error: {err}");
            }
        });
    }
}

async fn handle_client(
    stream: TcpStream,
    client_id: ClientId,
    clients: Clients,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let (reader, writer) = stream.into_split();

    {
        let mut map = clients.lock().await;
        map.insert(client_id, writer);
        let count = map.len();
        let join_msg = format!("[server] User-{client_id} joined ({count} online)\n");
        broadcast(&mut map, &join_msg, None).await;
    }

    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    loop {
        line.clear();
        let bytes_read = reader.read_line(&mut line).await?;
        if bytes_read == 0 {
            break;
        }

        let message = line.trim_end();
        if message.is_empty() {
            continue;
        }

        let outgoing = format!("[User-{client_id}] {message}\n");
        let mut map = clients.lock().await;
        broadcast(&mut map, &outgoing, None).await;
    }

    {
        let mut map = clients.lock().await;
        map.remove(&client_id);
        let count = map.len();
        let leave_msg = format!("[server] User-{client_id} left ({count} online)\n");
        broadcast(&mut map, &leave_msg, None).await;
    }

    Ok(())
}

async fn broadcast(
    clients: &mut HashMap<ClientId, OwnedWriteHalf>,
    message: &str,
    exclude: Option<ClientId>,
) {
    let mut disconnected = Vec::new();

    for (&id, writer) in clients.iter_mut() {
        if exclude == Some(id) {
            continue;
        }
        if writer.write_all(message.as_bytes()).await.is_err() {
            disconnected.push(id);
        }
    }

    for id in disconnected {
        clients.remove(&id);
    }
}
