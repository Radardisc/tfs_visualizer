use futures::StreamExt;
use serde_json::json;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::hash::{Hash, Hasher};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_stream::wrappers::UnboundedReceiverStream;
use uuid::Uuid;
use warp::ws::{Message, WebSocket};
use warp::Filter;
use warp::reply::with_header;
use http::header::HeaderValue;
use include_dir::{include_dir, Dir};

pub use tfs_visualizer_types::{NodeEvent, ObservabilityEvent, TransactionMessageJson, VisualizerEvent};

#[derive(Debug, Clone)]
struct ClientSender {
    id: Uuid,
    sender: mpsc::UnboundedSender<Result<Message, warp::Error>>
}

impl ClientSender {
    fn new(sender: mpsc::UnboundedSender<Result<Message, warp::Error>>) -> Self {
        Self {
            id: Uuid::new_v4(),
            sender
        }
    }
}

impl Hash for ClientSender {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl PartialEq for ClientSender {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for ClientSender {}

type Clients = Arc<Mutex<HashSet<ClientSender>>>;

// Embed the assets directory at compile time
static ASSETS: Dir = include_dir!("$CARGO_MANIFEST_DIR/html_message_viewer");

fn resolve_file_path(path: &str) -> String {
    if path.is_empty() || path.ends_with('/') {
        if path.is_empty() {
            "index.html".to_string()
        } else {
            format!("{}index.html", path)
        }
    } else {
        path.to_string()
    }
}

// Create a warp filter for serving embedded files
pub fn embedded_files() -> impl Filter<Extract = impl warp::Reply, Error = warp::Rejection> + Clone {
    warp::path::tail().and_then(|tail: warp::path::Tail| async move {
        let path = resolve_file_path(tail.as_str());

        // Try to get the file from embedded directory
        match ASSETS.get_file(&path) {
            Some(file) => {
                let mime_type = mime_guess::from_path(&path)
                    .first_or_octet_stream();

                let header = HeaderValue::from_str(mime_type.as_ref()).unwrap();

                let response = warp::http::Response::builder()
                    .header("content-type", header.to_str().unwrap())
                    .body(file.contents().to_vec())
                    .unwrap();

                Ok(response)
            }
            None => Err(warp::reject::not_found())
        }
    })
}

pub struct VisualizerServer {
    clients: Clients,
    port: u16,
    server_handle: Option<JoinHandle<()>>
}

impl VisualizerServer {
    pub async fn new(port: u16, open_browser: bool) -> Self {
        let clients: Clients = Arc::new(Mutex::new(HashSet::new()));
        let clients_clone = clients.clone();

        // WebSocket route
        let clients_filter = warp::any().map(move || clients_clone.clone());
        let ws_route = warp::path("ws")
            .and(warp::ws())
            .and(clients_filter)
            .map(|ws: warp::ws::Ws, clients| {
                ws.on_upgrade(move |socket| handle_client_connection(socket, clients))
            });

        // HTTP POST endpoint for receiving events from nodes
        let clients_for_events = clients.clone();
        let events_route = warp::path("events")
            .and(warp::post())
            .and(warp::body::json())
            .map(move |event: NodeEvent| {
                broadcast_event(&clients_for_events, &event);
                warp::reply::json(&json!({"status": "ok"}))
            });

        // Combine routes with cache-control headers
        let routes = ws_route
            .or(events_route)
            .or(embedded_files())
            .map(|reply| {
                with_header(
                    with_header(
                        with_header(
                            reply,
                            "Cache-Control",
                            "no-cache, no-store, must-revalidate"
                        ),
                        "Pragma",
                        "no-cache"
                    ),
                    "Expires",
                    "0"
                )
            });

        // Start the server in a separate task
        let server_handle = tokio::spawn(warp::serve(routes).run(([0, 0, 0, 0], port)));

        // Open the browser if requested
        if open_browser {
            #[cfg(target_os = "windows")]
            std::process::Command::new("cmd")
                .args(["/C", &format!("start http://localhost:{}", port)])
                .spawn()
                .ok();

            #[cfg(not(target_os = "windows"))]
            std::process::Command::new("xdg-open")
                .arg(&format!("http://localhost:{}", port))
                .spawn()
                .ok();
        }

        println!("Visualizer server started on port {}", port);
        println!("  - WebSocket: ws://0.0.0.0:{}/ws", port);
        println!("  - HTTP Events: http://0.0.0.0:{}/events", port);
        println!("  - Web UI: http://localhost:{}", port);

        Self {
            clients,
            port,
            server_handle: Some(server_handle)
        }
    }

    pub fn send_event(&self, event: &NodeEvent) {
        broadcast_event(&self.clients, event);
    }

    pub fn send_observability_event(&self, event: &ObservabilityEvent) {
        broadcast_observability_event(&self.clients, event);
    }

    pub async fn wait_for_completion(&self) {
        let mut had_connection = false;

        loop {
            let client_count = self.clients.lock().unwrap().len();

            if client_count > 0 {
                had_connection = true;
            } else if had_connection {
                // We had clients before but now we don't
                break;
            }

            // Sleep a bit to avoid busy waiting
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }
    }

    pub fn port(&self) -> u16 {
        self.port
    }
}

impl Drop for VisualizerServer {
    fn drop(&mut self) {
        if let Some(handle) = self.server_handle.take() {
            handle.abort();
        }
    }
}

fn broadcast_event(clients: &Clients, event: &NodeEvent) {
    // Convert to legacy format for frontend compatibility
    let legacy: TransactionMessageJson = event.clone().into();

    // Wrap in VisualizerEvent envelope
    let visualizer_event = VisualizerEvent::TransactionMessage(legacy);
    let message_str = serde_json::to_string(&visualizer_event)
        .expect("Failed to serialize VisualizerEvent");

    broadcast_to_clients(clients, &message_str);
}

fn broadcast_observability_event(clients: &Clients, event: &ObservabilityEvent) {
    // Wrap in VisualizerEvent envelope
    let visualizer_event = VisualizerEvent::Observability(event.clone());
    let message_str = serde_json::to_string(&visualizer_event)
        .expect("Failed to serialize VisualizerEvent");

    broadcast_to_clients(clients, &message_str);
}

fn broadcast_to_clients(clients: &Clients, message_str: &str) {
    let clients_guard = clients.lock().unwrap();

    for client in clients_guard.iter() {
        if let Err(e) = client.sender.send(Ok(Message::text(message_str))) {
            eprintln!("Failed to send message to client: {}", e);
        }
    }
}

async fn handle_client_connection(ws: WebSocket, clients: Clients) {
    let (ws_sender, mut ws_receiver) = ws.split();
    let (client_sender, client_receiver) = mpsc::unbounded_channel();

    let receiver_stream = UnboundedReceiverStream::new(client_receiver);

    // Spawn the forwarding task
    tokio::task::spawn(async move {
        if let Err(e) = receiver_stream.forward(ws_sender).await {
            eprintln!("Error sending websocket msg: {}", e);
        }
    });

    // Add the sender to our clients list
    let sender_wrapper = ClientSender::new(client_sender);
    clients.lock().unwrap().insert(sender_wrapper.clone());
    println!("Client connected. Total clients: {}", clients.lock().unwrap().len());

    // Handle incoming messages
    while let Some(result) = ws_receiver.next().await {
        match result {
            Ok(_) => {
                // Handle normal messages if needed
            }
            Err(e) => {
                eprintln!("Error in websocket connection: {}", e);
                break;
            }
        }
    }

    // Client disconnected - remove from the set
    clients.lock().unwrap().remove(&sender_wrapper);
    println!("Client disconnected. Total clients: {}", clients.lock().unwrap().len());
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{sleep, Duration};

    #[tokio::test]
    #[ignore]
    async fn test_server_startup() {
        let server = VisualizerServer::new(9002, false).await;
        sleep(Duration::from_secs(1)).await;
        assert_eq!(server.port(), 9002);
    }

    #[tokio::test]
    //#[ignore]
    async fn test_send_event() {
        let server = VisualizerServer::new(9003, false).await;
        sleep(Duration::from_secs(1)).await;

        let event = NodeEvent::new(
            "test-tx-123".to_string(),
            "test|0.1.0".to_string(),
            Some("test-trace".to_string()),
            "node-1".to_string(),
            "Node[0]".to_string(),
            "node-2".to_string(),
            "Node[1]".to_string(),
            "Test message".to_string(),
            None,
        );

        server.send_event(&event);
        sleep(Duration::from_millis(100)).await;
    }

    #[tokio::test]
    //#[ignore = "Interactive test - requires manual verification"]
    async fn test_message_flow() {
        use rand::seq::SliceRandom;
        use rand::Rng;
        use tokio::time;

        // Only start visualization if in debug mode
        let visualizer = if true {
            let res = Some(VisualizerServer::new(9001, true).await);
            sleep(Duration::from_secs(1)).await;
            res
        } else {
            return;
        };

        // Create an array of different transaction types
        let transaction_types = [
            "test_1|0.1.0",
            "test_2|0.1.0",
            "test_3|0.1.0",
            "test_4|0.1.0",
            "test_5|0.1.0",
        ];

        // Create transaction IDs - some with trace labels, some without
        let transactions: Vec<(String, String, Option<String>)> = transaction_types
            .iter()
            .enumerate()
            .map(|(index, t)| {
                let uuid = Uuid::new_v4().to_string();
                let state_machine_type = (*t).to_string();
                let trace_label = if index > 2 {
                    Some((*t).to_owned())
                } else {
                    None
                };
                (uuid, state_machine_type, trace_label)
            })
            .collect();

        let from_node_id = "from-node-id".to_string();
        let from_node_name = "Node[From]".to_string();
        let to_node_id = "to-node-id".to_string();
        let to_node_name = "Node[To]".to_string();

        // Random message content options
        let messages = [
            "Hello there",
            "Status update",
            "Processing request",
            "Awaiting confirmation",
            "Task completed",
        ];

        // Observability event status options
        let statuses = ["Active", "Completed", "Stopped", "Aborted"];
        let roles = ["coordinator", "participant", "observer", "validator"];

        // Create some test nodes
        let nodes = vec![
            ("node-1-uuid", "Node[Alice]"),
            ("node-2-uuid", "Node[Bob]"),
            ("node-3-uuid", "Node[Charlie]"),
        ];

        let mut rng = rand::thread_rng();
        let mut event_counter = 0;

        loop {
            if let Some(ref vis) = visualizer {
                // Randomly choose between sending a transaction message or observability event
                let send_observability = rng.gen_bool(0.3); // 30% chance of observability event

                if send_observability {
                    // Pick a random node
                    let (node_uuid, node_name) = nodes.choose(&mut rng).unwrap();

                    // Pick a random transaction for observability
                    let (tx_id, state_machine_type, _) =
                        transactions.choose(&mut rng).unwrap().clone();

                    let status = *statuses.choose(&mut rng).unwrap();
                    let now = chrono::Utc::now();
                    let ended = if status == "Active" {
                        None
                    } else {
                        Some((now + chrono::Duration::seconds(5)).to_rfc3339())
                    };

                    // Create observability event
                    let obs_event = ObservabilityEvent {
                        node_uuid: node_uuid.to_string(),
                        node_name: node_name.to_string(),
                        transaction_uuid: tx_id.clone(),
                        started: now.to_rfc3339(),
                        ended,
                        state_machine_type,
                        role: roles.choose(&mut rng).unwrap().to_string(),
                        status: status.to_string(),
                        termination_reason: if status == "Aborted" {
                            Some("Simulated abort".to_string())
                        } else {
                            None
                        },
                    };

                    vis.send_observability_event(&obs_event);
                    println!("Sent observability event #{}: {} on {} - {}", event_counter, tx_id, node_name, status);
                } else {
                    // Pick a random transaction
                    let (tx_id, state_machine_type, trace_label) =
                        transactions.choose(&mut rng).unwrap().clone();

                    // Create an event with random content
                    let event = NodeEvent::new(
                        tx_id.clone(),
                        state_machine_type,
                        trace_label,
                        from_node_id.clone(),
                        from_node_name.clone(),
                        to_node_id.clone(),
                        to_node_name.clone(),
                        messages.choose(&mut rng).unwrap().to_string(),
                        Some("some_role".to_owned()),
                    );

                    vis.send_event(&event);
                    println!("Sent transaction event #{}: {}", event_counter, tx_id);
                }

                event_counter += 1;
            }

            time::sleep(Duration::from_secs(1)).await;
        }

        // Note: The wait_for_completion part is unreachable due to the infinite loop above
        // If you want to exit cleanly, you could add a condition to break the loop
        // if let Some(vis) = visualizer {
        //     vis.wait_for_completion().await;
        // }
    }
}
