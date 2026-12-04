import { OFFICE_SCRIPTS } from "../const";
import type { WorkspaceManifest } from "../types/workspace-manifest";

/**
 * The manifest with the office's scripts added, leaving a script of the same name the workspace
 * already has as it is, and the names it added.
 */
export const withOfficeScripts = (manifest: WorkspaceManifest) => {
  const scripts = manifest.scripts ?? {};
  const added = Object.keys(OFFICE_SCRIPTS).filter(name => !(name in scripts));

  return {
    manifest: {
      ...manifest,
      scripts: { ...scripts, ...Object.fromEntries(added.map(name => [name, OFFICE_SCRIPTS[name]])) }
    },
    added
  };
};
