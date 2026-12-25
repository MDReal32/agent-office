/** The brief's text as it should be, and the text it was changed from, null when there was none. */
export interface BriefEdit {
  text: string;
  replaces: string | null;
}
