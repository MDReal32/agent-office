/**
 * What a one-time import of the old data folder brought over, and how many lines it couldn't read.
 */
export interface LegacyImport {
  superadmin: boolean;
  chatMessages: number;
  images: number;
  agentSessions: number;
  pmSession: boolean;
  unreadable: number;
}
