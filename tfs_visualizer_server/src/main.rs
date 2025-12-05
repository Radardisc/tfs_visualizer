use clap::Parser;
use tfs_visualizer_server::VisualizerServer;

#[derive(Parser, Debug)]
#[command(author, version, about = "TFS Visualizer Server - Transaction visualization for distributed TFS nodes", long_about = None)]
struct Args {
    /// Port to listen on
    #[arg(short, long, default_value_t = 9001)]
    port: u16,

    /// Open browser automatically
    #[arg(short, long, default_value_t = false)]
    browser: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    println!("Starting TFS Visualizer Server...");
    println!("Port: {}", args.port);
    println!("Auto-open browser: {}", args.browser);
    println!();

    let server = VisualizerServer::new(args.port, args.browser).await;

    println!();
    println!("Server is running. Press Ctrl+C to stop.");
    println!();

    // Wait indefinitely (until Ctrl+C)
    tokio::signal::ctrl_c()
        .await
        .expect("Failed to listen for Ctrl+C");

    println!("Shutting down...");
    drop(server);
}
