export const WORKSPACE_ROOT = Symbol("WORKSPACE_ROOT");

export const OFFICE_CONFIG = Symbol("OFFICE_CONFIG");

/**
 * Where a workspace describes itself to the office, relative to its root.
 */
export const OFFICE_CONFIG_FILE = ".claude/office/office.yml";

/**
 * The office's root holds the marketplace of its Claude Code plugin, in a checkout of its repository
 * and in its installed package alike, so the folder holding this file is the root.
 */
export const OFFICE_ROOT_MARKER = ".claude-plugin/marketplace.json";
