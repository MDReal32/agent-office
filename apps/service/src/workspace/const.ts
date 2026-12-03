export const WORKSPACE_ROOT = Symbol("WORKSPACE_ROOT");

export const OFFICE_CONFIG = Symbol("OFFICE_CONFIG");

export const OFFICE_DATA_DIRECTORY = Symbol("OFFICE_DATA_DIRECTORY");

/**
 * Where a workspace describes itself to the office, relative to its root.
 */
export const OFFICE_CONFIG_FILE = ".claude/office/office.yml";

/**
 * The office's own repository is an Nx workspace, so its root is the folder holding this file.
 */
export const OFFICE_ROOT_MARKER = "nx.json";

/**
 * Where the office keeps its data when `OFFICE_DATA_DIR` is unset, relative to the office's root.
 */
export const DEFAULT_DATA_DIRECTORY = "data";
