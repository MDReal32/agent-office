/** A piece of a longer text, the line it starts at, and whether that line is a heading. */
export interface MarkdownSection {
  line: number;
  text: string;
  hasHeading: boolean;
}
