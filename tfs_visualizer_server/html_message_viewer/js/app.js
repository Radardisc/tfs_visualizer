// js/app.js

import { Transaction } from './models/Transaction.js';
import { LeftPanel } from './components/LeftPanel.js';
import { RightPanel } from './components/RightPanel.js';

const SplitLayout = ({ leftContent, rightContent }) => {
    return React.createElement('div', { className: 'split-layout' },
            leftContent,
        React.createElement('div', { className: 'right-panel' },
            rightContent
        )
    );
};


const MessageSequence = () => {
    const [transactions, setTransactions] = React.useState(new Map());
    const [selectedTransactionId, setSelectedTransactionId] = React.useState(null);
    const [selectedNodeId, setSelectedNodeId] = React.useState(null);
    const [wsStatus, setWsStatus] = React.useState('Disconnected');
    const [groupByType, setGroupByType] = React.useState(false);
    const [groupByTraceLabel, setGroupByTraceLabel] = React.useState(false);
    const [followLatest, setFollowLatest] = React.useState(false);
    const [observabilityEvents, setObservabilityEvents] = React.useState([]);
    const wsRef = React.useRef(null);
    const transactionSequence = React.useRef(1);

    React.useEffect(() => {
        mermaid.initialize({ 
            startOnLoad: false,
            theme: 'default',
            securityLevel: 'loose',
            sequence: {
                diagramMarginX: 50,
                diagramMarginY: 10,
                boxTextMargin: 5,
                noteMargin: 10,
                messageMargin: 35,
                mirrorActors: true,
                useMaxWidth: false,
                actorFontSize: 14,
                noteFontSize: 14,
                messageFontSize: 14,
                messageAlign: 'center',
                showSequenceNumbers: true
            }
        });

        connectWebSocket();

        return () => {
            if (wsRef.current) {
                wsRef.current.close();
            }
        };
    }, []);

    const connectWebSocket = () => {
        const ws = new WebSocket(`ws://${window.location.host}/ws`);
        wsRef.current = ws;

        ws.onopen = () => setWsStatus('Connected');
        ws.onclose = () => {
            setWsStatus('Disconnected');
        };
        ws.onerror = (error) => {
            console.error('WebSocket error:', error);
            setWsStatus('Error');
        };

        ws.onmessage = (event) => {
            try {
                const envelope = JSON.parse(event.data);
                handleVisualizerEvent(envelope);
            } catch (error) {
                console.warn('Error processing message:', error);
            }
        };
    };

    const handleVisualizerEvent = (envelope) => {
        // Handle different event types
        if (envelope.type === 'transaction_message') {
            handleTransactionMessage(envelope.data);
        } else if (envelope.type === 'observability') {
            handleObservabilityEvent(envelope.data);
        } else {
            console.warn('Unknown event type:', envelope.type);
        }
    };

    const handleObservabilityEvent = (event) => {
        setObservabilityEvents(prev => [...prev, event]);
        console.log('Received observability event:', event);
    };

    const handleTransactionMessage = (message) => {
        setTransactions(prev => {
            const newTransactions = new Map(prev);
            const txnId = message.grid_transaction_id.transaction_uuid;
            
            let transaction = newTransactions.get(txnId);
            if (!transaction) {
                transaction = new Transaction(
                    txnId, 
                    message.grid_transaction_id.state_machine_type,
                    message.grid_transaction_id.trace_label,
                    transactionSequence.current++
                );
                newTransactions.set(txnId, transaction);
                
                // Only auto-select if following and no transaction is selected
                if (followLatest && !selectedTransactionId) {
                    setSelectedTransactionId(txnId);
                }
            }
            
            transaction.addMessage(message);
    
            // If following and this is the latest transaction, select it
            if (followLatest && txnId === selectedTransactionId) {
                // Force a re-render of the diagram
                setSelectedTransactionId(txnId);
            }
    
            return newTransactions;
        });
    };

    const selectedTransaction = selectedTransactionId ?
        transactions.get(selectedTransactionId) : null;

    // Get events for selected node
    const selectedNodeEvents = React.useMemo(() => {
        if (!selectedNodeId) return null;
        return observabilityEvents.filter(event => event.node_uuid === selectedNodeId);
    }, [selectedNodeId, observabilityEvents]);

    // Handler to select transaction (clears node selection)
    const handleTransactionSelect = (id) => {
        setSelectedTransactionId(id);
        setSelectedNodeId(null);
    };

    // Handler to select node (clears transaction selection)
    const handleNodeSelect = (id) => {
        setSelectedNodeId(id);
        setSelectedTransactionId(null);
    };

    return React.createElement(SplitLayout, {
        leftContent: React.createElement(LeftPanel, {
            transactions,
            selectedId: selectedTransactionId,
            followLatest,
            setFollowLatest,
            onSelect: handleTransactionSelect,
            groupByType,
            onGroupByTypeChange: setGroupByType,
            groupByTraceLabel,
            onGroupByTraceLabel: setGroupByTraceLabel,
            observabilityEvents,
            selectedNodeId,
            onNodeSelect: handleNodeSelect
        }),
        rightContent: React.createElement(RightPanel, {
            selectedTransaction,
            selectedNodeEvents,
            selectedNodeId
        })
    });
};


const root = ReactDOM.createRoot(document.getElementById('root'));
root.render(React.createElement(MessageSequence));