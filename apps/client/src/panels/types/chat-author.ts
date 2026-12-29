/**
 * Who somebody is in the chat. `role` is null for whoever goes by their role alone.
 */
export interface ChatAuthor {
  name: string;
  role: string | null;
}
