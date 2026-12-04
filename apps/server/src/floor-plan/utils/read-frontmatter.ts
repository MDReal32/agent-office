import { splitFrontmatter } from "./split-frontmatter";

/**
 * The parsed YAML between a markdown file's opening `---` lines, or null when it has none.
 */
export const readFrontmatter = (markdown: string) => splitFrontmatter(markdown).frontmatter;
