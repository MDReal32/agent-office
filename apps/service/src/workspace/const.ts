export const WORKSPACE_ROOT = Symbol("WORKSPACE_ROOT");

export const OFFICE_CONFIG = Symbol("OFFICE_CONFIG");

/**
 * Where a workspace describes itself to the office, relative to its root.
 */
export const OFFICE_CONFIG_FILE = ".claude/office/office.yml";

/**
 * The office's own repository is an Nx workspace, so its root is the folder holding this file.
 */
export const OFFICE_ROOT_MARKER = "nx.json";
