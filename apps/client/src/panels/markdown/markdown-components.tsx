import type { Components } from "react-markdown";

import { MarkdownLink } from "./MarkdownLink";

/**
 * How each markdown element looks in a chat bubble, sized for the chat's small text on its dark
 * card. `node`, the syntax tree react-markdown passes along, is kept off the DOM. An image is only
 * linked to, since loading one would let a message send what it knows to any address unseen. A table's
 * cells never get narrower than a word, whatever the text around it does, so a wide one scrolls.
 */
export const MARKDOWN_COMPONENTS: Components = {
  p: ({ node: _node, ...props }) => <p className="my-2" {...props} />,
  strong: ({ node: _node, ...props }) => <strong className="font-semibold text-neutral-50" {...props} />,
  a: ({ node: _node, ...props }) => <MarkdownLink {...props} />,
  img: ({ src, alt }) => <MarkdownLink href={src}>{alt || src}</MarkdownLink>,
  ul: ({ node: _node, ...props }) => <ul className="my-2 list-disc space-y-1 pl-5" {...props} />,
  ol: ({ node: _node, ...props }) => <ol className="my-2 list-decimal space-y-1 pl-5" {...props} />,
  li: ({ node: _node, ...props }) => <li className="pl-0.5 [&>ol]:my-1 [&>p]:my-1 [&>ul]:my-1" {...props} />,
  h1: ({ node: _node, ...props }) => <h1 className="mt-3 mb-1.5 text-base font-semibold" {...props} />,
  h2: ({ node: _node, ...props }) => <h2 className="mt-3 mb-1.5 text-base font-semibold" {...props} />,
  h3: ({ node: _node, ...props }) => <h3 className="mt-3 mb-1.5 font-semibold" {...props} />,
  h4: ({ node: _node, ...props }) => <h4 className="mt-3 mb-1.5 font-semibold" {...props} />,
  blockquote: ({ node: _node, ...props }) => (
    <blockquote className="my-2 border-l-2 border-white/20 pl-3 text-neutral-300" {...props} />
  ),
  code: ({ node: _node, ...props }) => (
    <code className="rounded bg-white/10 px-1 py-0.5 font-mono text-[0.85em]" {...props} />
  ),
  pre: ({ node: _node, ...props }) => (
    <pre
      className="my-2 overflow-x-auto rounded-lg bg-black/40 p-3 text-xs leading-relaxed [&_code]:bg-transparent [&_code]:p-0"
      {...props}
    />
  ),
  hr: ({ node: _node, ...props }) => <hr className="my-3 border-white/10" {...props} />,
  table: ({ node: _node, ...props }) => (
    <div className="my-2 overflow-x-auto">
      <table className="border-collapse text-xs" {...props} />
    </div>
  ),
  th: ({ node: _node, ...props }) => (
    <th className="border border-white/10 bg-white/5 px-2 py-1 text-left font-semibold wrap-break-word" {...props} />
  ),
  td: ({ node: _node, ...props }) => (
    <td className="border border-white/10 px-2 py-1 align-top wrap-break-word" {...props} />
  ),
  input: ({ node: _node, ...props }) => <input className="mr-1.5 accent-(--accent)" {...props} />
};
