export const MessagePopup = ({ message, onClose }) => {
    return React.createElement('div', {
        className: 'message-popup-overlay',
        onClick: onClose
    },
        React.createElement('div', {
            className: 'message-popup',
            onClick: e => e.stopPropagation()
        },
            React.createElement('div', { className: 'message-popup-header' },
                React.createElement('h3', null, 'Message Details'),
                React.createElement('button', { 
                    className: 'close-button',
                    onClick: onClose 
                }, '×')
            ),
            React.createElement('div', { className: 'message-popup-content' },
                React.createElement('pre', null, 
                    JSON.stringify(JSON.parse(message), null, 2)
                )
            )
        )
    );
 };
 