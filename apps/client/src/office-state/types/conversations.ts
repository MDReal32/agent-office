/**
 * The chats the page offers: the coordinators', the office's own first as null, and the other agents',
 * each by its desk's id.
 */
export interface Conversations {
  coordinators: (string | null)[];
  agents: string[];
}
