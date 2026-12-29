import { memo, useId } from "react";
import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";

import { MARKDOWN_COMPONENTS } from "./markdown-components";

interface ChatMarkdownProps {
  text: string;
}

/**
 * A message written in markdown, as Claude and the agents write, drawn with GitHub's extensions such
 * as tables and task lists. Raw HTML in the text is shown as text, never as markup. Each message's
 * footnotes get ids of their own, so a link to one never jumps to another message's. The text is worked out
 * again only when it changes, since that is the slowest part of drawing a page full of them.
 */
export const ChatMarkdown = memo(({ text }: ChatMarkdownProps) => {
  const messageId = useId();

  return (
    <div className="[&>*:first-child]:mt-0 [&>*:last-child]:mb-0">
      <Markdown
        remarkPlugins={[remarkGfm]}
        remarkRehypeOptions={{ clobberPrefix: `${messageId}-` }}
        components={MARKDOWN_COMPONENTS}
      >
        {text}
      </Markdown>
    </div>
  );
});
