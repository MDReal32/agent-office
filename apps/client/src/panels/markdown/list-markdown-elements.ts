import { isValidElement, type ReactNode } from "react";

import type { MarkdownElement } from "./types/markdown-element";

/** The elements among what react-markdown put into another, without the line breaks between them. */
export const listMarkdownElements = (children: ReactNode): MarkdownElement[] =>
  (Array.isArray(children) ? children : [children]).filter(child => isValidElement<MarkdownElement["props"]>(child));
