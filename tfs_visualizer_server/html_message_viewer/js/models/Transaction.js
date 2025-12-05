// js/models/Transaction.js
export class Transaction {
    constructor(id, type, trace_label, sequence) {
        this.id = id;           // UUID
        this.type = type;       // StateMachineType
        this.sequence = sequence; // Order of appearance
        this.messages = [];
        this.messageSequence = 1;
        this.startTime = new Date();
        this.trace_label = trace_label;
    }

    addMessage(message) {
        const messageWithSequence = {
            ...message,
            sequenceNumber: this.messageSequence++
        };
        this.messages.push(messageWithSequence);
        return messageWithSequence;
    }
}