use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;

pub use tfs_visualizer_types::NodeEvent;
use tfs::tfs::{
    grid_transaction::GridTransactionId,
    message::Message,
    message_processor::{MessageDispatcher, MessageDispatcherError},
    node_id::NodeId,
};

#[derive(Error, Debug)]
pub enum VisualizerClientError {
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("Invalid server URL: {0}")]
    InvalidUrl(String),

    #[error("Server returned error status: {0}")]
    ServerError(String),
}

pub type Result<T> = std::result::Result<T, VisualizerClientError>;

/// HTTP client for sending events to the TFS Visualizer Server
#[derive(Clone)]
pub struct VisualizerHttpClient {
    server_url: String,
    client: Client,
    enabled: bool,
}

impl VisualizerHttpClient {
    /// Create a new HTTP client for the visualizer server
    ///
    /// # Arguments
    /// * `server_url` - Full URL to the visualizer events endpoint (e.g., "http://localhost:9001/events")
    ///
    /// # Example
    /// ```no_run
    /// use tfs_visualizer_client::VisualizerHttpClient;
    ///
    /// let client = VisualizerHttpClient::new("http://localhost:9001/events");
    /// ```
    pub fn new(server_url: &str) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            server_url: server_url.to_string(),
            client,
            enabled: true,
        }
    }

    /// Create a disabled client that does nothing (useful for optional visualizer)
    pub fn disabled() -> Self {
        Self {
            server_url: String::new(),
            client: Client::new(),
            enabled: false,
        }
    }

    /// Create a client from an optional URL
    /// Returns a disabled client if the URL is None
    pub fn from_optional_url(server_url: Option<&str>) -> Self {
        match server_url {
            Some(url) => Self::new(url),
            None => Self::disabled(),
        }
    }

    /// Send an event to the visualizer server
    ///
    /// This is a non-blocking async operation. If the server is unreachable,
    /// the error is logged but not propagated to avoid disrupting the main application.
    pub async fn send_event(&self, event: &NodeEvent) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }

        let response = self
            .client
            .post(&self.server_url)
            .json(event)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(VisualizerClientError::ServerError(format!(
                "Status: {}",
                response.status()
            )));
        }

        Ok(())
    }

    /// Send an event to the visualizer server without waiting for response
    ///
    /// This spawns a background task and returns immediately.
    /// Errors are logged but not returned.
    pub fn send_event_fire_and_forget(&self, event: NodeEvent) {
        if !self.enabled {
            return;
        }

        let client = self.clone();
        tokio::spawn(async move {
            if let Err(e) = client.send_event(&event).await {
                eprintln!("Failed to send event to visualizer: {}", e);
            }
        });
    }

    /// Check if the client is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Get the server URL
    pub fn server_url(&self) -> &str {
        &self.server_url
    }
}

/// Trait for visualizer clients to enable mocking and abstraction
pub trait VisualizerClient: Send + Sync {
    fn send_event_async(&self, event: NodeEvent);
    fn is_enabled(&self) -> bool;
}

impl VisualizerClient for VisualizerHttpClient {
    fn send_event_async(&self, event: NodeEvent) {
        self.send_event_fire_and_forget(event);
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }
}

impl VisualizerClient for Arc<VisualizerHttpClient> {
    fn send_event_async(&self, event: NodeEvent) {
        self.send_event_fire_and_forget(event);
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }
}

/// MessageDispatcher wrapper that sends events to the visualizer while delegating
/// actual message dispatch to an inner dispatcher
pub struct VisualizerMessageDispatcher {
    inner: Box<dyn MessageDispatcher>,
    visualizer_client: VisualizerHttpClient,
    runtime_handle: tokio::runtime::Handle,
}

impl VisualizerMessageDispatcher {
    /// Create a new VisualizerMessageDispatcher that wraps an inner dispatcher
    ///
    /// # Arguments
    /// * `inner` - The actual message dispatcher to delegate to
    /// * `visualizer_url` - URL to the visualizer server events endpoint
    pub fn new(inner: Box<dyn MessageDispatcher>, visualizer_url: &str) -> Self {
        // Get or create a tokio runtime handle
        let runtime_handle = tokio::runtime::Handle::try_current()
            .unwrap_or_else(|_| {
                // If there's no current runtime, this is a problem - we should panic early
                panic!("VisualizerMessageDispatcher requires a tokio runtime context");
            });

        Self {
            inner,
            visualizer_client: VisualizerHttpClient::new(visualizer_url),
            runtime_handle,
        }
    }

    /// Create a VisualizerMessageDispatcher from an optional URL
    /// If URL is None, visualizer is disabled but dispatcher still works
    pub fn from_optional_url(inner: Box<dyn MessageDispatcher>, visualizer_url: Option<&str>) -> Self {
        // Get or create a tokio runtime handle
        let runtime_handle = tokio::runtime::Handle::try_current()
            .unwrap_or_else(|_| {
                panic!("VisualizerMessageDispatcher requires a tokio runtime context");
            });

        Self {
            inner,
            visualizer_client: VisualizerHttpClient::from_optional_url(visualizer_url),
            runtime_handle,
        }
    }

    /// Send event to visualizer in a fire-and-forget manner
    /// This is safe to call from any thread context
    fn send_event_async(&self, event: NodeEvent) {
        if !self.visualizer_client.is_enabled() {
            return;
        }

        let client = self.visualizer_client.clone();
        let handle = self.runtime_handle.clone();

        // Spawn on the runtime handle, which works from any thread
        handle.spawn(async move {
            if let Err(e) = client.send_event(&event).await {
                eprintln!("Failed to send event to visualizer: {}", e);
            }
        });
    }
}

impl MessageDispatcher for VisualizerMessageDispatcher {
    fn dispatch_message(
        &self,
        this_node_id: &NodeId,
        grid_transaction_id: &GridTransactionId,
        message: &Message,
    ) -> std::result::Result<(), MessageDispatcherError> {
        // First dispatch the actual message
        let result = self.inner.dispatch_message(this_node_id, grid_transaction_id, message);

        // If visualizer is enabled, send event (fire and forget)
        if self.visualizer_client.is_enabled() {
            let event = NodeEvent::new(
                grid_transaction_id.transaction_uuid.to_string(),
                grid_transaction_id.state_machine_type.to_string(),
                grid_transaction_id.trace_label.clone(),
                this_node_id.node_uuid.to_string(),
                this_node_id.name.clone(),
                message.to_node().node_uuid.to_string(),
                message.to_node().name.clone(),
                message.get_message_string(),
                message.request_participation_as_role().clone(),
            );

            self.send_event_async(event);
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disabled_client() {
        let client = VisualizerHttpClient::disabled();
        assert!(!client.is_enabled());
    }

    #[test]
    fn test_optional_url_none() {
        let client = VisualizerHttpClient::from_optional_url(None);
        assert!(!client.is_enabled());
    }

    #[test]
    fn test_optional_url_some() {
        let client = VisualizerHttpClient::from_optional_url(Some("http://localhost:9001/events"));
        assert!(client.is_enabled());
        assert_eq!(client.server_url(), "http://localhost:9001/events");
    }

    #[tokio::test]
    async fn test_send_event_disabled() {
        let client = VisualizerHttpClient::disabled();
        let event = NodeEvent::new(
            "tx-1".to_string(),
            "test|0.1.0".to_string(),
            None,
            "node-a".to_string(),
            "Node A".to_string(),
            "node-b".to_string(),
            "Node B".to_string(),
            "test".to_string(),
            None,
        );

        // Should not fail even though client is disabled
        assert!(client.send_event(&event).await.is_ok());
    }
}
