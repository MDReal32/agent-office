use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::work::owner::owner_place::OwnerPlace;

/// What the office made in the owner's server, so it finds it again when it was renamed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerPlaces {
    pub server_id: String,
    /// The channel about the office itself.
    pub general_channel: Option<String>,
    /// Each project's channel, those put away included.
    pub project_channels: IndexMap<String, String>,
    /// The projects the office no longer has, whose channels are put away.
    pub put_away: Vec<String>,
    /// The category those channels are in.
    pub archive: Option<String>,
    /// The forum with one post per idea.
    pub ideas_channel: Option<String>,
    /// The role to call each colleague by.
    pub roles: IndexMap<String, String>,
    /// The channels another office left in the server, which moved out of the way when this one took
    /// it over and are never this office's.
    pub moved_channels: Vec<String>,
}

impl ServerPlaces {
    /// Whether the office has made or found nothing of its own in this server yet.
    pub fn is_empty(&self) -> bool {
        *self
            == Self {
                server_id: self.server_id.clone(),
                moved_channels: self.moved_channels.clone(),
                ..Self::default()
            }
    }

    /// Whether the channel is one the office uses or moved out of the way.
    pub fn knows(&self, channel_id: &str) -> bool {
        self.ideas_channel.as_deref() == Some(channel_id) || self.taken_channels().iter().any(|id| id == channel_id)
    }

    pub fn channel_of_project(&self, project: &str) -> Option<&str> {
        if self.put_away.iter().any(|gone| gone == project) {
            return None;
        }

        self.project_channels.get(project).map(String::as_str)
    }

    /// The channel for what is said in `place`, where a project without one is talked about in the
    /// office's own. None is the owner's direct messages.
    pub fn channel_of(&self, place: &OwnerPlace) -> Option<&str> {
        let general = self.general_channel.as_deref();
        match place {
            OwnerPlace::Direct => None,
            OwnerPlace::General => general,
            OwnerPlace::Project(project) => self.channel_of_project(project).or(general),
        }
    }

    /// What a channel is for, or None when the owner and the coordinator don't talk there.
    pub fn place_of(&self, channel_id: &str) -> Option<OwnerPlace> {
        if self.general_channel.as_deref() == Some(channel_id) {
            return Some(OwnerPlace::General);
        }

        self.project_channels
            .iter()
            .find(|(project, id)| *id == channel_id && self.channel_of_project(project).is_some())
            .map(|(project, _)| OwnerPlace::Project(project.clone()))
    }

    /// The channels the owner and the coordinator talk in.
    pub fn open_channels(&self) -> Vec<&str> {
        self.general_channel
            .as_deref()
            .into_iter()
            .chain(
                self.project_channels
                    .keys()
                    .filter_map(|project| self.channel_of_project(project)),
            )
            .collect()
    }

    /// Every channel that is somebody's already, so nothing else takes it for its own.
    pub fn taken_channels(&self) -> Vec<String> {
        self.general_channel
            .iter()
            .chain(self.project_channels.values())
            .chain(&self.moved_channels)
            .cloned()
            .collect()
    }

    pub fn forget(&mut self, channel_id: &str) {
        if self.general_channel.as_deref() == Some(channel_id) {
            self.general_channel = None;
        }
        if self.ideas_channel.as_deref() == Some(channel_id) {
            self.ideas_channel = None;
        }
        self.project_channels.retain(|_, id| id != channel_id);
    }
}

#[cfg(test)]
mod tests {
    use indexmap::IndexMap;

    use super::ServerPlaces;

    fn places() -> ServerPlaces {
        ServerPlaces {
            server_id: "7".to_owned(),
            general_channel: Some("1".to_owned()),
            project_channels: IndexMap::from([("shop".to_owned(), "2".to_owned())]),
            ideas_channel: Some("3".to_owned()),
            moved_channels: vec!["4".to_owned()],
            ..ServerPlaces::default()
        }
    }

    #[test]
    fn keeps_moved_channels_taken_and_out_of_its_own() {
        let places = places();

        assert_eq!(places.taken_channels(), ["1", "2", "4"]);
        assert!(["1", "2", "3", "4"].iter().all(|id| places.knows(id)));
        assert!(!places.knows("5"));

        let only_moved = ServerPlaces {
            server_id: "7".to_owned(),
            moved_channels: vec!["4".to_owned()],
            ..ServerPlaces::default()
        };
        assert!(only_moved.is_empty());
        assert!(only_moved.knows("4"));
    }

    #[test]
    fn forgets_any_channel_of_its_own() {
        let mut places = places();
        for id in ["1", "2", "3"] {
            places.forget(id);
        }

        assert_eq!(places.general_channel, None);
        assert!(places.project_channels.is_empty());
        assert_eq!(places.ideas_channel, None);
        assert_eq!(places.moved_channels, ["4"]);
    }
}
