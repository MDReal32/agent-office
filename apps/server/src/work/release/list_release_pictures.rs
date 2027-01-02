use super::constants::SCREENSHOTS_PER_FEATURE;
use super::list_last_passes::list_last_passes;
use super::release_picture::ReleasePicture;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::task_phase::TaskPhase;

/// The screenshots of the tests a release rests on: alpha's before the local ones, and only as many
/// as somebody looks at.
pub fn list_release_pictures(features: &[Feature]) -> Vec<ReleasePicture> {
    features
        .iter()
        .flat_map(|feature| {
            let mut tests = list_last_passes(feature);
            tests.sort_by_key(|test| test.phase == TaskPhase::TestLocally);
            tests
                .into_iter()
                .flat_map(|test| test.screenshots.iter().map(|file| (test.phase, file)))
                .filter(|(_, file)| file.is_file())
                .take(SCREENSHOTS_PER_FEATURE)
                .enumerate()
                .map(|(index, (phase, file))| ReleasePicture {
                    feature_id: feature.id,
                    phase,
                    file: file.clone(),
                    path: format!(
                        "feature-{}/{}.{}",
                        feature.id,
                        index + 1,
                        file.extension().unwrap_or_default().to_string_lossy()
                    ),
                })
                .collect::<Vec<_>>()
        })
        .collect()
}
