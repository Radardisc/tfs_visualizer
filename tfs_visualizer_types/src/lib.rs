use serde::{Deserialize, Serialize};

/// Unified event type that can carry either transaction messages or observability events
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum VisualizerEvent {
    #[serde(rename = "transaction_message")]
    TransactionMessage(TransactionMessageJson),

    #[serde(rename = "observability")]
    Observability(ObservabilityEvent),
}

/// Observability event from the TFS observability manager
/// Tracks transaction lifecycle events (started, completed, stopped, aborted) on a specific node
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ObservabilityEvent {
    /// The node this event originated from
    pub node_uuid: String,
    pub node_name: String,

    /// Transaction information
    pub transaction_uuid: String,
    pub state_machine_type: String,
    pub role: String,

    /// Lifecycle information
    pub status: String,  // "Active", "Completed", "Stopped", "Aborted"
    pub started: String,  // ISO 8601 timestamp
    pub ended: Option<String>,  // ISO 8601 timestamp
    pub termination_reason: Option<String>,
}

/// Represents a transaction event between nodes in the TFS system
/// This is the core message type sent to the visualizer server
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeEvent {
    /// Unique identifier for the grid transaction
    pub grid_transaction_id: String,

    /// Transaction type/state machine type (e.g., "join_grid|0.1.0")
    pub state_machine_type: String,

    /// Optional trace label for the transaction
    pub trace_label: Option<String>,

    /// ID of the node sending the message
    pub from_node: String,

    /// Name of the node sending the message
    pub from_node_name: String,

    /// ID of the node receiving the message
    pub to_node: String,

    /// Name of the node receiving the message
    pub to_node_name: String,

    /// The message content
    pub message: String,

    /// Optional role that the recipient is being asked to participate as
    pub request_participation_as_role: Option<String>,
}

impl NodeEvent {
    /// Create a new NodeEvent
    pub fn new(
        grid_transaction_id: String,
        state_machine_type: String,
        trace_label: Option<String>,
        from_node: String,
        from_node_name: String,
        to_node: String,
        to_node_name: String,
        message: String,
        request_participation_as_role: Option<String>,
    ) -> Self {
        Self {
            grid_transaction_id,
            state_machine_type,
            trace_label,
            from_node,
            from_node_name,
            to_node,
            to_node_name,
            message,
            request_participation_as_role,
        }
    }

    /// Convert to JSON string
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Parse from JSON string
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

/// State machine type structure for JSON serialization
/// This matches the format expected by the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateMachineTypeJson {
    pub name: String,
    pub version: String,
}

impl StateMachineTypeJson {
    /// Parse from the "name|version" format
    pub fn from_string(s: &str) -> Self {
        let parts: Vec<&str> = s.split('|').collect();
        Self {
            name: parts.get(0).unwrap_or(&"unknown").to_string(),
            version: parts.get(1).unwrap_or(&"0.0.0").to_string(),
        }
    }
}

/// Grid transaction ID structure for JSON serialization
/// This matches the format expected by the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridTransactionIdJson {
    pub transaction_uuid: String,
    pub state_machine_type: StateMachineTypeJson,
    pub trace_label: Option<String>,
}

/// Node information structure for JSON serialization
/// This matches the format expected by the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeInfo {
    pub node_uuid: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// Legacy type alias for backward compatibility with existing visualizer code
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionMessageJson {
    pub grid_transaction_id: GridTransactionIdJson,
    pub from: NodeInfo,
    pub to: NodeInfo,
    pub message: String,
    pub request_participation_as_role: Option<String>,
}

impl TransactionMessageJson {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
}

impl From<NodeEvent> for TransactionMessageJson {
    fn from(event: NodeEvent) -> Self {
        Self {
            grid_transaction_id: GridTransactionIdJson {
                transaction_uuid: event.grid_transaction_id,
                state_machine_type: StateMachineTypeJson::from_string(&event.state_machine_type),
                trace_label: event.trace_label,
            },
            from: NodeInfo {
                node_uuid: event.from_node,
                name: event.from_node_name,
                role: None,
            },
            to: NodeInfo {
                node_uuid: event.to_node,
                name: event.to_node_name,
                role: event.request_participation_as_role.clone(),
            },
            message: event.message,
            request_participation_as_role: event.request_participation_as_role,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_event_serialization() {
        let event = NodeEvent::new(
            "tx-123".to_string(),
            "join_grid|0.1.0".to_string(),
            Some("test-trace".to_string()),
            "node-1".to_string(),
            "Node[0]".to_string(),
            "node-2".to_string(),
            "Node[1]".to_string(),
            "Hello".to_string(),
            Some("candidate".to_string()),
        );

        let json = event.to_json().unwrap();
        let parsed = NodeEvent::from_json(&json).unwrap();

        assert_eq!(event, parsed);
    }

    #[test]
    fn test_transaction_message_json_conversion() {
        let event = NodeEvent::new(
            "tx-456".to_string(),
            "simple_join_grid|0.1.0".to_string(),
            Some("test-trace".to_string()),
            "node-a".to_string(),
            "Node[A]".to_string(),
            "node-b".to_string(),
            "Node[B]".to_string(),
            "Test message".to_string(),
            None,
        );

        let legacy: TransactionMessageJson = event.clone().into();

        assert_eq!(legacy.grid_transaction_id.transaction_uuid, event.grid_transaction_id);
        assert_eq!(legacy.grid_transaction_id.state_machine_type.name, "simple_join_grid");
        assert_eq!(legacy.grid_transaction_id.state_machine_type.version, "0.1.0");
        assert_eq!(legacy.grid_transaction_id.trace_label, event.trace_label);
        assert_eq!(legacy.from.node_uuid, event.from_node);
        assert_eq!(legacy.from.name, event.from_node_name);
        assert_eq!(legacy.to.node_uuid, event.to_node);
        assert_eq!(legacy.to.name, event.to_node_name);
        assert_eq!(legacy.message, event.message);
    }

    #[test]
    fn test_transaction_message_json_format() {
        // Test that the JSON format matches what the frontend expects
        let event = NodeEvent::new(
            "550e8400-e29b-41d4-a716-446655440000".to_string(),
            "simple_join_grid|0.1.0".to_string(),
            Some("my-trace".to_string()),
            "node-uuid-1".to_string(),
            "Node[0]".to_string(),
            "node-uuid-2".to_string(),
            "Node[1]".to_string(),
            "Test message content".to_string(),
            Some("candidate".to_string()),
        );

        let msg: TransactionMessageJson = event.into();
        let json = msg.to_json();

        // Parse back to verify structure
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();

        // Verify the structure matches frontend expectations
        assert!(parsed.get("grid_transaction_id").is_some());
        let grid_tx_id = parsed.get("grid_transaction_id").unwrap();

        // These are the fields the frontend accesses (see app.js:84-92)
        assert_eq!(grid_tx_id.get("transaction_uuid").unwrap().as_str().unwrap(),
                   "550e8400-e29b-41d4-a716-446655440000");

        // Verify state_machine_type is an object with name and version
        let state_machine_type = grid_tx_id.get("state_machine_type").unwrap();
        assert_eq!(state_machine_type.get("name").unwrap().as_str().unwrap(), "simple_join_grid");
        assert_eq!(state_machine_type.get("version").unwrap().as_str().unwrap(), "0.1.0");

        assert_eq!(grid_tx_id.get("trace_label").unwrap().as_str().unwrap(),
                   "my-trace");

        // Verify from/to NodeInfo structure (see SequenceDiagram.js:52-64)
        assert!(parsed.get("from").is_some());
        let from = parsed.get("from").unwrap();
        assert_eq!(from.get("node_uuid").unwrap().as_str().unwrap(), "node-uuid-1");
        assert_eq!(from.get("name").unwrap().as_str().unwrap(), "Node[0]");

        assert!(parsed.get("to").is_some());
        let to = parsed.get("to").unwrap();
        assert_eq!(to.get("node_uuid").unwrap().as_str().unwrap(), "node-uuid-2");
        assert_eq!(to.get("name").unwrap().as_str().unwrap(), "Node[1]");
        assert_eq!(to.get("role").unwrap().as_str().unwrap(), "candidate");

        // Print for manual inspection
        println!("JSON output:\n{}", serde_json::to_string_pretty(&parsed).unwrap());
    }

    #[test]
    fn test_visualizer_event_transaction_message() {
        let node_event = NodeEvent::new(
            "tx-123".to_string(),
            "join_grid|0.1.0".to_string(),
            Some("test-trace".to_string()),
            "node-1".to_string(),
            "Node[0]".to_string(),
            "node-2".to_string(),
            "Node[1]".to_string(),
            "Hello".to_string(),
            Some("candidate".to_string()),
        );

        let transaction_msg: TransactionMessageJson = node_event.into();
        let event = VisualizerEvent::TransactionMessage(transaction_msg.clone());
        let json = serde_json::to_string(&event).unwrap();

        // Verify JSON structure has type field
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.get("type").unwrap().as_str().unwrap(), "transaction_message");
        assert!(parsed.get("data").is_some());

        // Verify the data has the correct nested structure
        let data = parsed.get("data").unwrap();
        assert!(data.get("grid_transaction_id").is_some());
        let grid_tx_id = data.get("grid_transaction_id").unwrap();
        assert_eq!(grid_tx_id.get("transaction_uuid").unwrap().as_str().unwrap(), "tx-123");

        // Verify state_machine_type is an object with name and version
        let sm_type = grid_tx_id.get("state_machine_type").unwrap();
        assert_eq!(sm_type.get("name").unwrap().as_str().unwrap(), "join_grid");
        assert_eq!(sm_type.get("version").unwrap().as_str().unwrap(), "0.1.0");

        // Verify round-trip
        let deserialized: VisualizerEvent = serde_json::from_str(&json).unwrap();
        match deserialized {
            VisualizerEvent::TransactionMessage(evt) => {
                assert_eq!(evt.grid_transaction_id.transaction_uuid, "tx-123");
            }
            _ => panic!("Expected TransactionMessage variant"),
        }
    }

    #[test]
    fn test_visualizer_event_observability() {
        let obs_event = ObservabilityEvent {
            node_uuid: "node-uuid-1".to_string(),
            node_name: "Node[0]".to_string(),
            transaction_uuid: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            started: "2024-01-01T12:00:00Z".to_string(),
            ended: Some("2024-01-01T12:01:00Z".to_string()),
            state_machine_type: "join_grid|0.1.0".to_string(),
            role: "coordinator".to_string(),
            status: "Completed".to_string(),
            termination_reason: None,
        };

        let event = VisualizerEvent::Observability(obs_event.clone());
        let json = serde_json::to_string(&event).unwrap();

        // Verify JSON structure has type field
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.get("type").unwrap().as_str().unwrap(), "observability");
        assert!(parsed.get("data").is_some());

        // Verify round-trip
        let deserialized: VisualizerEvent = serde_json::from_str(&json).unwrap();
        match deserialized {
            VisualizerEvent::Observability(evt) => {
                assert_eq!(evt, obs_event);
            }
            _ => panic!("Expected Observability variant"),
        }
    }

    #[test]
    fn test_visualizer_event_json_format() {
        // Test that the JSON format is what we expect for the frontend
        let node_event = NodeEvent::new(
            "tx-456".to_string(),
            "test|0.1.0".to_string(),
            None,
            "node-a".to_string(),
            "Node A".to_string(),
            "node-b".to_string(),
            "Node B".to_string(),
            "Test message".to_string(),
            None,
        );

        let transaction_msg: TransactionMessageJson = node_event.into();
        let event = VisualizerEvent::TransactionMessage(transaction_msg);
        let json = serde_json::to_string_pretty(&event).unwrap();

        println!("VisualizerEvent JSON:\n{}", json);

        // Verify it has the expected structure
        assert!(json.contains("\"type\": \"transaction_message\""));
        assert!(json.contains("\"data\""));
        assert!(json.contains("\"grid_transaction_id\""));
    }
}
