# Rust Async TCP Chat Server

## Overview
A real-time, multi-client chat server built with pure TCP sockets. This project demonstrates intermediate Rust concepts by handling numerous concurrent client connections without blocking the main thread, allowing users to broadcast messages and see active user counts.

## Learning Objectives
* **Asynchronous Programming:** Utilizing the `tokio` runtime to manage non-blocking I/O operations.
* **Shared State Concurrency:** Safely sharing the list of connected clients across multiple threads using `Arc<Mutex<HashMap>>`.
* **Stream Processing:** Reading raw byte streams from a `TcpStream` and safely decoding them into UTF-8 strings.

## Architecture
1. **The Listener:** A Tokio async task listens on a specified port (e.g., `8080`) for incoming TCP connections.
2. **The Connection Handler:** For every new connection, a new async task is spawned.
3. **The State Manager:** A thread-safe, atomically reference-counted Hash Map stores the active `TcpStream` writers for every connected user.
4. **The Broadcaster:** When a message is received from one client, the server acquires a lock on the state manager and iterates through all active connections, writing the message to each socket.

## Getting Started
### Prerequisites
* Rust and Cargo installed.
* `tokio` crate added to dependencies (with `full` features).

### Running the Project
1. Start the server: `cargo run`
2. Connect clients using a terminal: `nc localhost 8080` (or `telnet localhost 8080`).