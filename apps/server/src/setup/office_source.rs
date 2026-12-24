use std::path::{Path, PathBuf};

use serde_json::Value;

use super::constants::{MARKETPLACE_FILE, PLUGIN_MARKETPLACE};

/// Where the office that runs came from: its npm package, or a checkout of its repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfficeSource {
    Package,
    Checkout(PathBuf),
}

impl OfficeSource {
    /// A checkout builds its executable inside itself, so the folders above the executable tell: one of
    /// them is the office's own plugin marketplace.
    pub fn of(executable: &Path) -> Self {
        let is_checkout = |directory: &&Path| {
            std::fs::read(directory.join(MARKETPLACE_FILE))
                .ok()
                .and_then(|text| serde_json::from_slice::<Value>(&text).ok())
                .is_some_and(|marketplace| marketplace["name"] == PLUGIN_MARKETPLACE)
        };

        executable
            .ancestors()
            .skip(1)
            .find(is_checkout)
            .map_or(OfficeSource::Package, |root| OfficeSource::Checkout(root.to_path_buf()))
    }
}

#[cfg(test)]
mod tests {
    use super::OfficeSource;

    #[test]
    fn tells_a_checkout_from_an_installed_package() {
        let folder = tempfile::tempdir().unwrap();
        let built = folder.path().join("dist/target/release/agent-office");
        assert_eq!(OfficeSource::of(&built), OfficeSource::Package);

        let marketplace = folder.path().join(".claude-plugin/marketplace.json");
        std::fs::create_dir_all(marketplace.parent().unwrap()).unwrap();
        std::fs::write(&marketplace, r#"{"name": "somebody-else"}"#).unwrap();
        assert_eq!(OfficeSource::of(&built), OfficeSource::Package);

        std::fs::write(&marketplace, r#"{"name": "agent-office"}"#).unwrap();
        assert_eq!(
            OfficeSource::of(&built),
            OfficeSource::Checkout(folder.path().to_path_buf())
        );
    }
}
