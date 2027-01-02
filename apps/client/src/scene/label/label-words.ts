import { LABEL_BREAK_AFTER } from "./const";

/**
 * A line's text cut after each place it may break, every word keeping the characters it breaks after.
 */
export const labelWords = (text: string) => text.match(LABEL_BREAK_AFTER) ?? [text];
