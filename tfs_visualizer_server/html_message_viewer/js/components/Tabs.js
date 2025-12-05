export const Tabs = ({ tabs, activeTab, onTabChange }) => {
    return React.createElement('div', { className: 'tabs' },
        React.createElement('div', { className: 'tab-buttons' },
            tabs.map(tab =>
                React.createElement('button', {
                    key: tab.id,
                    className: `tab-button ${activeTab === tab.id ? 'active' : ''}`,
                    onClick: () => onTabChange(tab.id)
                }, tab.label)
            )
        ),
        React.createElement('div', { className: 'tab-content' },
            tabs.find(tab => tab.id === activeTab)?.content
        )
    );
};
