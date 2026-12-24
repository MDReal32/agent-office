import type { ComponentProps } from "react";

const LINK_CLASS = "text-(--accent) underline underline-offset-2 hover:text-(--accent-strong)";

/**
 * A link opens beside the office, except one within its own message, such as a footnote's. An address
 * that leads nowhere from this page, like a path in the workspace or one react-markdown emptied for
 * being unsafe, is shown as text: as a link it would open the office a second time.
 */
export const MarkdownLink = ({ href = "", children, ...props }: ComponentProps<"a">) => {
  if (href.startsWith("#")) {
    return (
      <a className={LINK_CLASS} href={href} {...props}>
        {children}
      </a>
    );
  }
  if (!URL.canParse(href)) {
    return <span title={href || undefined}>{children}</span>;
  }

  return (
    <a className={LINK_CLASS} href={href} target="_blank" rel="noreferrer" {...props}>
      {children}
    </a>
  );
};
