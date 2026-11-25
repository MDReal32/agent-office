import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";

import { MARKDOWN_COMPONENTS } from "./markdown-components";

interface ChatMarkdownProps {
  text: string;
}

/**
 * A message written in markdown, as Claude and the agents write, drawn with GitHub's extensions such
 * as tables and task lists. Raw HTML in the text is shown as text, never as markup.
 */
export const ChatMarkdown = ({ text }: ChatMarkdownProps) => (
  <div className="[&>*:first-child]:mt-0 [&>*:last-child]:mb-0">
    <Markdown remarkPlugins={[remarkGfm]} components={MARKDOWN_COMPONENTS}>
      {text}
    </Markdown>
  </div>
);
