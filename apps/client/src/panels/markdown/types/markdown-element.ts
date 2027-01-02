import type { CSSProperties, ReactElement, ReactNode } from "react";
import type { ExtraProps } from "react-markdown";

/** A formatted block as react-markdown hands it over, before it is on the page. */
export type MarkdownElement = ReactElement<
  ExtraProps & { children?: ReactNode; className?: string; start?: number; style?: CSSProperties }
>;
