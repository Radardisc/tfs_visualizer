// js/components/SequenceDiagram.js

import { MessagePopup  } from "./MessagePopup.js";

export const SequenceDiagram = ({ transaction }) => {
    
    const [diagram, setDiagram] = React.useState(null);
    const [selectedMessage, setSelectedMessage] = React.useState(null);

    window.handleSequenceDiagramMessageClick = (messageId) => {
        const message = transaction.messages.find(m => 
            m.sequenceNumber.toString() === messageId
        );
        if (message) {
            setSelectedMessage(message);
        }
    };

    window.debugMermaid = () => console.log(getMermaidDiagram());

    React.useEffect(() => {
        if (transaction) {
            renderDiagram();
        }
    }, [transaction, transaction?.messages.length]); // Add messages.length as dependency

    const renderDiagram = async () => {
        try {
            // Clear old diagram first to avoid id conflicts
            const element = document.getElementById('mermaid-diagram');
            if (element) {
                element.remove();
            }
            
            const { svg } = await mermaid.render('mermaid-diagram', getMermaidDiagram());
            setDiagram(svg);
        } catch (error) {
            console.error('Mermaid rendering error:', error);
            console.error('Diagram content:', getMermaidDiagram());
        }
    };
    

    const getMermaidDiagram = () => {
        if (!transaction || transaction.messages.length === 0) return '';
        
        let diagram = 'sequenceDiagram\n';
        
        // Get unique participant list
        const participants = new Set();
        transaction.messages.forEach(msg => {
            if (msg.from) participants.add(msg.from.node_uuid);
            participants.add(msg.to.node_uuid);
        });

        // Add participants with roles
        participants.forEach(nodeId => {
            const message = transaction.messages.find(m => 
                (m.from && m.from.node_uuid === nodeId) || m.to.node_uuid === nodeId
            );
            const node = message.from?.node_uuid === nodeId ? message.from : message.to;
            const displayName = node.role ? 
                `${node.name} as ${node.name}:${node.role}` :
                node.name;
            diagram += `participant ${displayName}\n`;
        });

        // Add messages
        transaction.messages.forEach((msg) => {
            if (msg.from && msg.to) {
                let displayMessage = "Unknown Type";
                try {
                    const msgContent = JSON.parse(msg.message);
                    if (typeof msgContent === 'object' && msgContent !== null) {
                        if (msgContent.type) {
                            displayMessage = msgContent.type;
                        } else {
                            const firstKey = Object.keys(msgContent)[0];
                            if (firstKey) {
                                displayMessage = firstKey;
                            }
                        }
                    }
                } catch (error) {
                    console.warn('Error parsing message JSON:', error);
                    displayMessage = msg.message
                }
                
                displayMessage = `${msg.sequenceNumber}. ${displayMessage}`;
                
                if (msg.request_participation_as_role) {
                    diagram += `Note over ${msg.to.name}: ${msg.sequenceNumber}. Assigned role: ${msg.request_participation_as_role}\n`;
                }
                
                diagram += `${msg.from.name}->>+${msg.to.name}: ${displayMessage}\n`;
            }
        });
        
        return diagram;
    };

    return React.createElement('div', null,
        transaction ? 
            React.createElement('div', { 
                dangerouslySetInnerHTML: { __html: diagram },
                key: transaction.messages.length
            }) : 
            React.createElement('div', null, 'Select a transaction'),
        selectedMessage && 
            React.createElement(MessagePopup, {
                message: selectedMessage.message,
                onClose: () => setSelectedMessage(null)
            })
    );
};