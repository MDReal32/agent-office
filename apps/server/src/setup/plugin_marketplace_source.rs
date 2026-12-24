use serde_json::{Value, json};

use super::constants::{OFFICE_VERSION, PLUGIN_DESCRIPTION, PLUGIN_MARKETPLACE, PLUGIN_NAME, PLUGIN_PACKAGE_NAME};
use super::office_source::OfficeSource;

/// Where Claude Code finds the office's plugin: a marketplace written out in the workspace's settings,
/// whose one plugin is an npm package at the office's version, so every machine that clones the
/// workspace finds it, or the checkout's folder, which only this machine has. Claude Code has a
/// marketplace of the type `npm` too, but fails to load one.
pub fn plugin_marketplace_source(office_source: &OfficeSource) -> Value {
    match office_source {
        OfficeSource::Package => json!({
            "source": "settings",
            "name": PLUGIN_MARKETPLACE,
            "plugins": [{
                "name": PLUGIN_NAME,
                "description": PLUGIN_DESCRIPTION,
                "source": { "source": "npm", "package": PLUGIN_PACKAGE_NAME, "version": OFFICE_VERSION }
            }]
        }),
        OfficeSource::Checkout(root) => json!({ "source": "directory", "path": root }),
    }
}
