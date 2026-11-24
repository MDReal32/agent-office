import { parse } from "yaml";

const FRONTMATTER = /^---\r?\n([\s\S]*?)\r?\n---(?:\r?\n|$)/;

/**
 * The parsed YAML between a markdown file's opening `---` lines, or null when it has none.
 */
export const readFrontmatter = (markdown: string) => {
  const match = FRONTMATTER.exec(markdown);

  return match ? parse(match[1]) : null;
};
