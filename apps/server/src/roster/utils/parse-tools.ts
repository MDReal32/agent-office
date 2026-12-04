/**
 * An agent's tools as a list, from Claude Code's comma-separated string or a YAML list.
 */
export const parseTools = (tools: string | string[] | undefined) => {
  const names = typeof tools === "string" ? tools.split(",") : (tools ?? []);

  return names.map(name => name.trim()).filter(name => name !== "");
};
