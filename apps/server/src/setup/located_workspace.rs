use crate::workspace::office_layout::OfficeLayout;

/// The workspace setup runs in. A new one has no `office.yml` yet: setup writes it once every question
/// is answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatedWorkspace {
    pub layout: OfficeLayout,
    pub is_new: bool,
    pub github_org: Option<String>,
}
