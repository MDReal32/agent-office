/**
 * One line of a label, sized in CSS pixels like the text it replaces.
 */
export interface LabelLine {
  text: string;
  fontSize: number;
  fontWeight: number;
  color: string;
  letterSpacing?: number;
}
