use super::office_mark::OfficeMark;

/// Which office uses the owner's server, as its channels tell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerUser {
    /// This office's mark is there, and no other's.
    Ours,
    /// No office's mark is there, and this office may take the server.
    Free,
    /// Another office uses it. An earlier office left no mark, so its id is empty.
    Other { server_name: String, office: OfficeMark },
}
