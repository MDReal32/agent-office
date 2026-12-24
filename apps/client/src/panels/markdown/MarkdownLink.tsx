import type { ComponentProps } from "react";

export const MarkdownLink = (props: ComponentProps<"a">) => (
  <a
    className="text-(--accent) underline underline-offset-2 hover:text-(--accent-strong)"
    target="_blank"
    rel="noreferrer"
    {...props}
  />
);
