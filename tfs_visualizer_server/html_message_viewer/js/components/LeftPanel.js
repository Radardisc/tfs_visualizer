import { TransactionList } from './TransactionList.js';
import { Tabs } from './Tabs.js';
import { NodeEventsList } from './NodeEventsList.js';

export const LeftPanel = ({
    transactions,
    selectedId,
    followLatest,
    setFollowLatest,
    onSelect,
    groupByType,
    onGroupByTypeChange,
    groupByTraceLabel,
    onGroupByTraceLabel,
    observabilityEvents,
    selectedNodeId,
    onNodeSelect }) => {
    const startTime = React.useMemo(() => new Date().toLocaleTimeString(), []);
    const [activeTab, setActiveTab] = React.useState('transactions');

    const tabs = [
        {
            id: 'transactions',
            label: 'Transactions',
            content: React.createElement('div', { className: 'transaction-list-container' },
                React.createElement(TransactionList, {
                    transactions,
                    selectedId,
                    onSelect,
                    groupByType,
                    onGroupByTypeChange,
                    groupByTraceLabel,
                    onGroupByTraceLabel
                })
            )
        },
        {
            id: 'node-events',
            label: 'Node Events',
            content: React.createElement(NodeEventsList, {
                observabilityEvents,
                selectedNodeId,
                onNodeSelect
            })
        }
    ];

    return React.createElement('div', { className: 'left-panel' },
        React.createElement('div', { className: 'test-info' },
            React.createElement('div', { className: 'test-start-time' },
                `Started: ${startTime}`
            )
        ),
        React.createElement('div', { className: 'follow-toggle' },
            React.createElement('label', {
                className: 'flex items-center transaction-info'
            },
                React.createElement('input', {
                    type: 'checkbox',
                    checked: followLatest,
                    onChange: (e) => setFollowLatest(e.target.checked),
                    className: 'mr-2'
                }),
                'Follow latest messages'
            )
        ),
        React.createElement(Tabs, {
            tabs,
            activeTab,
            onTabChange: setActiveTab
        })
    );
};