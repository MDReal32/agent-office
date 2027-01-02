use std::path::Path;

use super::office_config::OfficeConfig;

/// What the office is called: as its home's `office.yml` names it, or else after its only project, or
/// else after its folder.
pub fn name_office(config: &OfficeConfig, office_root: &Path) -> String {
    let projects = &config.work.projects;

    config
        .office
        .as_ref()
        .and_then(|office| office.name.clone())
        .or_else(|| match projects.len() {
            1 => projects.keys().next().cloned(),
            _ => None,
        })
        .or_else(|| office_root.file_name().map(|name| name.to_string_lossy().into_owned()))
        .unwrap_or_else(|| office_root.display().to_string())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::name_office;
    use crate::workspace::office_config::OfficeConfig;

    const ONE_PROJECT: &str = "work: {projects: {shop: {}}}";
    const TWO_PROJECTS: &str = "work: {projects: {shop: {}, blog: {}}}";

    fn name(config: &str) -> String {
        let config: OfficeConfig = serde_norway::from_str(&format!("coordinator: {{agent: pm}}\n{config}")).unwrap();

        name_office(&config, Path::new("/work/example-office"))
    }

    #[test]
    fn takes_the_name_the_home_gives() {
        assert_eq!(
            name("office: {name: Example Office}\nrepos: {shop: {github: example-org/shop}}"),
            "Example Office"
        );
    }

    #[test]
    fn takes_the_only_projects_name_without_one() {
        assert_eq!(name(ONE_PROJECT), "shop");
    }

    #[test]
    fn takes_the_folders_name_with_several_projects_or_none() {
        assert_eq!(name(TWO_PROJECTS), "example-office");
        assert_eq!(name(""), "example-office");
    }
}
