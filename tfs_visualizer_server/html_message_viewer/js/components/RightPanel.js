import { SequenceDiagram } from './SequenceDiagram.js';
import { NodeEventsView } from './NodeEventsView.js';

export const RightPanel = ({ selectedTransaction, selectedNodeEvents, selectedNodeId }) => {
    // Determine what to display
    const showNodeEvents = selectedNodeEvents && selectedNodeId;
    const showTransaction = !showNodeEvents && selectedTransaction;

    return React.createElement('div', { className: 'right-panel' },
        React.createElement('div', { className: 'right-panel-header' },
            showNodeEvents ?
                React.createElement('h2', { className: 'right-panel-title' },
                    'Node Events'
                ) :
            showTransaction ?
                React.createElement('h2', { className: 'right-panel-title' },
                    `Transaction: ${selectedTransaction.type.name}`
                ) :
                React.createElement('h2', { className: 'right-panel-title' },
                    'Select a transaction or node'
                )
        ),
        React.createElement('div', { className: 'right-panel-content' },
            showNodeEvents ?
                React.createElement(NodeEventsView, {
                    nodeId: selectedNodeId,
                    events: selectedNodeEvents
                }) :
                React.createElement(SequenceDiagram, {
                    transaction: selectedTransaction
                })
        )
    );
};