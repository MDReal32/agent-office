import { useId } from "react";
import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";

import { MARKDOWN_COMPONENTS } from "./markdown-components";

interface ChatMarkdownProps {
  text: string;
}

/**
 * A message written in markdown, as Claude and the agents write, drawn with GitHub's extensions such
 * as tables and task lists. Raw HTML in the text is shown as text, never as markup. Each message's
 * footnotes get ids of their own, so a link to one never jumps to another message's.
 */
export const ChatMarkdown = ({ text }: ChatMarkdownProps) => {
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
};
