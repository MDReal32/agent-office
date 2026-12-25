use super::release_picture::ReleasePicture;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::work_task::WorkTask;

/// Everything a release pull request is written from.
#[derive(Debug)]
pub struct ReleaseFacts<'a> {
    /// What the release brings, oldest first.
    pub features: &'a [Feature],
    /// What is parked and only the owner can unblock.
    pub parked: &'a [Feature],
    pub tasks: &'a [WorkTask],
    /// Which files the release changes.
    pub files: &'a [String],
    pub pictures: &'a [ReleasePicture],
    /// The project's page, for the pictures' links.
    pub page: Option<&'a str>,
}
