import { parse } from "yaml";

const FRONTMATTER = /^---\r?\n([\s\S]*?)\r?\n---(?:\r?\n|$)/;

/**
 * A markdown file's parsed YAML between its opening `---` lines, null when it has none, and the text
 * after it.
 */
export const splitFrontmatter = (markdown: string) => {
  const match = FRONTMATTER.exec(markdown);
  if (!match) {
    return { frontmatter: null, body: markdown };
  }

  return { frontmatter: parse(match[1]) as unknown, body: markdown.slice(match[0].length) };
};
