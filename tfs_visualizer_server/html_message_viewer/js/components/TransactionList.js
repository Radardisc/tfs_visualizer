export const TransactionList = ({ transactions, selectedId, onSelect, groupByType, onGroupByTypeChange, groupByTraceLabel, onGroupByTraceLabel }) => {
    const organizedTransactions = React.useMemo(() => {
        if (groupByTraceLabel) {
            return Array.from(transactions.values())
                .filter(txn => txn.trace_label)
                .reduce((acc, txn) => {
                    const label = txn.trace_label;
                    if (!acc[label]) acc[label] = [];
                    acc[label].push(txn);
                    return acc;
                }, {});
        }
        
        if (groupByType) {
            return Array.from(transactions.values()).reduce((acc, txn) => {
                const type = txn.type.name;
                if (!acc[type]) acc[type] = [];
                acc[type].push(txn);
                return acc;
            }, {});
        }
    
        return { "All Transactions": Array.from(transactions.values()) };
 
    }, [transactions, groupByType, groupByTraceLabel]);
 
    return React.createElement('div', { className: 'border-r p-4 w-64 h-screen overflow-auto' },
        React.createElement('div', { className: 'mb-4' },
            React.createElement('h2', { className: 'text-lg font-bold mb-2' }, 'Transactions'),
            React.createElement('div', { className: 'flex flex-col gap-2 transaction-filter-radio-group' },
                React.createElement('label', { className: 'flex items-center text-sm' },
                    React.createElement('input', {
                        type: 'radio',
                        name: 'grouping',
                        checked: !groupByType && !groupByTraceLabel,
                        onChange: () => {
                            onGroupByTypeChange(false);
                            onGroupByTraceLabel(false);
                        },
                        className: 'mr-2'
                    }),
                    'No Grouping'
                ),
                React.createElement('label', { className: 'flex items-center text-sm' },
                    React.createElement('input', {
                        type: 'radio',
                        name: 'grouping',
                        checked: groupByType,
                        onChange: () => {
                            onGroupByTypeChange(true);
                            onGroupByTraceLabel(false);
                        },
                        className: 'mr-2'
                    }),
                    'Group by Type'
                ),
                React.createElement('label', { className: 'flex items-center text-sm' },
                    React.createElement('input', {
                        type: 'radio',
                        name: 'grouping',
                        checked: groupByTraceLabel,
                        onChange: () => {
                            onGroupByTypeChange(false);
                            onGroupByTraceLabel(true);
                        },
                        className: 'mr-2'
                    }),
                    'Group by Trace Label'
                )
            )
        ),
        Object.entries(organizedTransactions).map(([group, txns]) => 
            React.createElement('div', { key: group, className: 'mb-4' },
                React.createElement('h3', { className: 'font-bold mb-2' }, group),
                txns
                    .sort((a, b) => a.sequence - b.sequence)
                    .map(txn => 
                        React.createElement('div', {
                            key: txn.id,
                            onClick: () => onSelect(txn.id),
                            className: `transaction-button ${selectedId === txn.id ? 'selected' : ''}`,
                        },
                            React.createElement('div', { className: 'transaction-title' },
                                `${txn.sequence}. ${txn.type.name}`
                            ),
                            React.createElement('div', { className: 'transaction-info' },
                                `${txn.id}`
                            ),
                            React.createElement('div', { className: 'transaction-info' },
                                `Started: ${txn.startTime.toLocaleTimeString()}`
                            ),
                            React.createElement('div', { className: 'transaction-info' },
                                `${txn.messages.length} messages`
                            )
                        )
                    )
            )
        )
    );
 };