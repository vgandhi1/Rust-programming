# TCP Chat Server

Async multi-client chat server on TCP port 8080 (configurable via `PORT`).

## Prerequisites

- **Rust** (rustc + cargo) — see [RUST_INSTALL.md](../RUST_INSTALL.md) for Windows, Linux, and macOS setup
- `nc` (netcat) or `telnet` for testing clients (Linux/macOS/WSL; on Windows use [WSL](https://learn.microsoft.com/en-us/windows/wsl/) or install netcat via your package manager)

## Build & run server

```bash
cd tcp-chat-server
cargo run
```

Release build:

```bash
cargo build --release
./target/release/tcp-chat-server
```

Custom port:

```bash
PORT=9000 cargo run
```

## Connect clients

Open one or more terminals:

```bash
nc localhost 8080
```

Or with telnet:

```bash
telnet localhost 8080
```

Type a message and press Enter. All connected clients receive broadcasts. Join/leave events show the active user count.

### Example session

**Terminal 1 (server):**

```bash
cargo run
# Chat server listening on port 8080
```

**Terminal 2:**

```bash
nc localhost 8080
hello everyone
```

**Terminal 3:**

```bash
nc localhost 8080
# Sees join notification and messages from other clients
```

## Behavior

- Listens on `0.0.0.0:8080` by default.
- Spawns one async task per TCP connection (Tokio).
- Shared `Arc<Mutex<HashMap>>` holds each client's write half.
- Incoming lines are broadcast to all connected clients.
- Disconnect removes the client and notifies others.

## Project layout

| Path | Purpose |
|------|---------|
| `src/main.rs` | Listener, per-client tasks, broadcast |
| `Cargo.toml` | `tokio` with `full` features |

See [plan.md](./plan.md) for architecture and learning objectives.
