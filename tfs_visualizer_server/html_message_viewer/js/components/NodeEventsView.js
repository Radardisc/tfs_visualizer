export const NodeEventsView = ({ nodeId, events }) => {
    if (!events || events.length === 0) {
        return React.createElement('div', { className: 'node-events-view-empty' },
            React.createElement('p', null, 'No events for this node')
        );
    }

    // Sort events by timestamp (oldest first)
    const sortedEvents = [...events].sort((a, b) =>
        new Date(a.started) - new Date(b.started)
    );

    const firstEvent = sortedEvents[0];

    // Get unique transactions
    const uniqueTransactions = new Set(events.map(e => e.transaction_uuid)).size;

    return React.createElement('div', { className: 'node-events-view' },
        React.createElement('div', { className: 'node-events-view-header' },
            React.createElement('h2', null, `Node Event Log: ${firstEvent.node_name}`),
            React.createElement('div', { className: 'node-info-summary' },
                React.createElement('div', { className: 'node-info-row' },
                    React.createElement('span', { className: 'node-info-label' }, 'Node UUID:'),
                    React.createElement('span', { className: 'node-info-value monospace' }, nodeId)
                ),
                React.createElement('div', { className: 'node-info-row' },
                    React.createElement('span', { className: 'node-info-label' }, 'Transactions:'),
                    React.createElement('span', { className: 'node-info-value' }, uniqueTransactions)
                ),
                React.createElement('div', { className: 'node-info-row' },
                    React.createElement('span', { className: 'node-info-label' }, 'Total Events:'),
                    React.createElement('span', { className: 'node-info-value' }, events.length)
                )
            )
        ),
        React.createElement('div', { className: 'events-timeline' },
            sortedEvents.map((event, index) => {
                const startTime = new Date(event.started);
                const endTime = event.ended ? new Date(event.ended) : null;
                const duration = endTime ?
                    ((endTime - startTime) / 1000).toFixed(2) + 's' :
                    'ongoing';

                return React.createElement('div', {
                    key: index,
                    className: 'event-item'
                },
                    React.createElement('div', { className: 'event-marker' },
                        React.createElement('div', {
                            className: `event-dot status-${event.status.toLowerCase()}`
                        })
                    ),
                    React.createElement('div', { className: 'event-content' },
                        React.createElement('div', { className: 'event-header' },
                            React.createElement('div', { className: 'event-header-left' },
                                React.createElement('span', {
                                    className: `event-status status-${event.status.toLowerCase()}`
                                }, event.status),
                                React.createElement('span', { className: 'event-role' }, event.role)
                            ),
                            React.createElement('span', { className: 'event-time' },
                                startTime.toLocaleTimeString()
                            )
                        ),
                        React.createElement('div', { className: 'event-details' },
                            React.createElement('div', { className: 'event-detail-row' },
                                React.createElement('span', { className: 'detail-label' }, 'Transaction:'),
                                React.createElement('span', { className: 'detail-value monospace' },
                                    event.transaction_uuid
                                )
                            ),
                            React.createElement('div', { className: 'event-detail-row' },
                                React.createElement('span', { className: 'detail-label' }, 'State Machine:'),
                                React.createElement('span', { className: 'detail-value' }, event.state_machine_type)
                            ),
                            React.createElement('div', { className: 'event-detail-row' },
                                React.createElement('span', { className: 'detail-label' }, 'Duration:'),
                                React.createElement('span', { className: 'detail-value' }, duration)
                            ),
                            event.ended && React.createElement('div', { className: 'event-detail-row' },
                                React.createElement('span', { className: 'detail-label' }, 'Ended:'),
                                React.createElement('span', { className: 'detail-value' },
                                    endTime.toLocaleTimeString()
                                )
                            ),
                            event.termination_reason && React.createElement('div', {
                                className: 'event-detail-row termination-reason'
                            },
                                React.createElement('span', { className: 'detail-label' }, 'Reason:'),
                                React.createElement('span', { className: 'detail-value' },
                                    event.termination_reason
                                )
                            )
                        )
                    )
                );
            })
        )
    );
};
