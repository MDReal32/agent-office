const SERVER_TOOL = /^mcp__(.+?)__(.+)$/;

/** A tool's name as people read it, such as `browser: take screenshot` for `mcp__browser__browser_take_screenshot`. */
export const formatTool = (tool: string) => {
  const [, server, name] = SERVER_TOOL.exec(tool) ?? [];
  if (!server || !name) {
    return tool;
  }

  return `${server}: ${name.replace(/^browser_/, "").replaceAll("_", " ")}`;
};
