export const NodeEventsList = ({ observabilityEvents, selectedNodeId, onNodeSelect }) => {
    // Extract unique nodes from observability events
    const nodes = React.useMemo(() => {
        const nodeMap = new Map();

        observabilityEvents.forEach(event => {
            const nodeKey = event.node_uuid;
            if (!nodeMap.has(nodeKey)) {
                nodeMap.set(nodeKey, {
                    id: nodeKey,
                    name: event.node_name,
                    eventCount: 0,
                    transactionCount: new Set(),
                    lastStatus: event.status,
                    lastUpdated: event.started
                });
            }
            const node = nodeMap.get(nodeKey);
            node.eventCount++;
            node.transactionCount.add(event.transaction_uuid);

            // Update last status if this event is more recent
            if (event.started > node.lastUpdated) {
                node.lastStatus = event.status;
                node.lastUpdated = event.started;
            }
        });

        // Convert transaction count Set to number
        return Array.from(nodeMap.values()).map(node => ({
            ...node,
            transactionCount: node.transactionCount.size
        }));
    }, [observabilityEvents]);

    if (nodes.length === 0) {
        return React.createElement('div', { className: 'node-events-empty' },
            React.createElement('p', null, 'No observability events received yet')
        );
    }

    return React.createElement('div', { className: 'node-events-list' },
        React.createElement('div', { className: 'node-events-header' },
            React.createElement('h3', null, `Nodes (${nodes.length})`),
            React.createElement('div', { className: 'node-events-count' },
                `Total events: ${observabilityEvents.length}`
            )
        ),
        React.createElement('div', { className: 'node-list' },
            nodes.map(node =>
                React.createElement('div', {
                    key: node.id,
                    className: `node-item ${selectedNodeId === node.id ? 'selected' : ''}`,
                    onClick: () => onNodeSelect(node.id)
                },
                    React.createElement('div', { className: 'node-header' },
                        React.createElement('span', { className: 'node-name' }, node.name),
                        React.createElement('span', {
                            className: `node-status status-${node.lastStatus.toLowerCase()}`
                        }, node.lastStatus)
                    ),
                    React.createElement('div', { className: 'node-id' },
                        node.id
                    ),
                    React.createElement('div', { className: 'node-stats' },
                        `${node.transactionCount} transaction${node.transactionCount !== 1 ? 's' : ''} • ${node.eventCount} event${node.eventCount !== 1 ? 's' : ''}`
                    )
                )
            )
        )
    );
};
