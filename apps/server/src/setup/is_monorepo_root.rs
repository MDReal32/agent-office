use std::path::Path;

use super::constants::{PACKAGE_MANIFEST_FILE, PNPM_WORKSPACE_FILE};
use super::read_json_object::read_json_object;

/// Whether `directory` is a Node monorepo's root: it holds pnpm's workspace file, or a `package.json`
/// that lists its workspaces as npm, Yarn and Bun read them, an array or Yarn's older object with
/// `packages`.
pub fn is_monorepo_root(directory: &Path) -> bool {
    if directory.join(PNPM_WORKSPACE_FILE).is_file() {
        return true;
    }

    read_json_object(&directory.join(PACKAGE_MANIFEST_FILE)).is_ok_and(|manifest| {
        manifest
            .get("workspaces")
            .is_some_and(|workspaces| workspaces.is_array() || workspaces["packages"].is_array())
    })
}
