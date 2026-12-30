export type Say = (text: string, action?: { text: string; run: () => void }) => void;
