/// Example demonstrating how to use the TFS Visualizer HTTP client
///
/// This example shows:
/// 1. Starting the visualizer server
/// 2. Creating an HTTP client
/// 3. Sending events to the server
/// 4. Events being broadcast to WebSocket clients (browser)
///
/// To run this example:
/// ```
/// cd tfs_visualizer
/// cargo run --example http_client_demo
/// ```
///
/// Then open http://localhost:9001 in your browser to see the events

use tfs_visualizer_client::{VisualizerHttpClient, NodeEvent};
use tfs_visualizer_server::VisualizerServer;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    println!("=== TFS Visualizer HTTP Client Demo ===\n");

    // Step 1: Start the visualizer server
    println!("1. Starting visualizer server on port 9001...");
    let _server = VisualizerServer::new(9001, true).await;
    sleep(Duration::from_secs(2)).await;

    // Step 2: Create HTTP client
    println!("2. Creating HTTP client...");
    let client = VisualizerHttpClient::new("http://localhost:9001/events");
    println!("   Client URL: {}\n", client.server_url());

    // Step 3: Send some sample events
    println!("3. Sending sample transaction events...\n");

    let events = vec![
        (
            "Node A joins the grid",
            NodeEvent::new(
                "tx-001".to_string(),
                "join_grid|0.1.0".to_string(),
                Some("initial-join".to_string()),
                "node-a".to_string(),
                "Node[A]".to_string(),
                "icn".to_string(),
                "ICN".to_string(),
                "RequestJoin".to_string(),
                Some("candidate".to_string()),
            ),
        ),
        (
            "ICN approves Node A",
            NodeEvent::new(
                "tx-001".to_string(),
                "join_grid|0.1.0".to_string(),
                Some("initial-join".to_string()),
                "icn".to_string(),
                "ICN".to_string(),
                "node-a".to_string(),
                "Node[A]".to_string(),
                "Approved".to_string(),
                None,
            ),
        ),
        (
            "Node B joins the grid",
            NodeEvent::new(
                "tx-002".to_string(),
                "join_grid|0.1.0".to_string(),
                Some("second-join".to_string()),
                "node-b".to_string(),
                "Node[B]".to_string(),
                "icn".to_string(),
                "ICN".to_string(),
                "RequestJoin".to_string(),
                Some("candidate".to_string()),
            ),
        ),
        (
            "Node A distributes status",
            NodeEvent::new(
                "tx-003".to_string(),
                "node_status_distributor|0.1.0".to_string(),
                None,
                "node-a".to_string(),
                "Node[A]".to_string(),
                "node-b".to_string(),
                "Node[B]".to_string(),
                "StatusUpdate".to_string(),
                None,
            ),
        ),
    ];

    for (description, event) in events {
        println!("   Sending: {}", description);
        match client.send_event(&event).await {
            Ok(_) => println!("    Event sent successfully"),
            Err(e) => println!("    Failed to send event: {}", e),
        }
        println!();
        sleep(Duration::from_millis(500)).await;
    }

    println!("4. Demo complete!");
    println!("\nThe visualizer server is still running.");
    println!("Open http://localhost:9001 in your browser to see the events.");
    println!("Press Ctrl+C to stop the server.\n");

    // Keep running until Ctrl+C
    tokio::signal::ctrl_c()
        .await
        .expect("Failed to listen for Ctrl+C");

    println!("\nShutting down...");
}
