use std::collections::HashSet;

use crate::floor_plan::floor_plan::FloorPlan;
use crate::work::projects::known_projects::KnownProjects;

/// The names of all projects and repositories of the office but `own`, the name of either, and what
/// belongs to it. A repository the office doesn't work on by itself has its coordinator on the floor plan.
pub fn find_other_names(projects: &KnownProjects, plan: &FloorPlan, own: &str) -> HashSet<String> {
    let mut names: HashSet<&str> = HashSet::new();
    let mut own_names = HashSet::from([own]);
    for project in projects.configs.keys() {
        let repository = projects.offices.get(project).map(|office| office.name.as_str());
        names.insert(project);
        names.extend(repository);
        if project == own {
            own_names.extend(repository);
        }
        if repository == Some(own) {
            own_names.insert(project);
        }
    }
    for seated in &plan.occupants {
        let coordinated = seated.coordination.as_ref().and_then(|seat| seat.repository.as_deref());
        names.extend(seated.repository.as_deref().or(coordinated));
    }

    names.difference(&own_names).map(|name| name.to_lowercase()).collect()
}
