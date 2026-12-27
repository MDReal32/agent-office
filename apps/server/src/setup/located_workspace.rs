use crate::workspace::office_info::OfficeInfo;
use crate::workspace::office_layout::OfficeLayout;

/// The workspace setup runs in. A new one has no `office.yml` yet: setup writes it once every question
/// is answered. `office` is there for an office home that describes itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatedWorkspace {
    pub layout: OfficeLayout,
    pub is_new: bool,
    pub office: Option<OfficeInfo>,
    pub github_org: Option<String>,
}
