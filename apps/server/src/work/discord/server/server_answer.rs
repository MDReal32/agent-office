use serde::{Deserialize, Serialize};

use super::constants::SERVER_ANSWER;
use super::office_mark::OfficeMark;
use super::server_choice::ServerChoice;

/// The owner's last answer about a server, and the office that used it when they gave it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerAnswer {
    pub choice: ServerChoice,
    pub office: OfficeMark,
}

impl ServerAnswer {
    /// Where the answer about this server is kept.
    pub fn key(server_id: &str) -> String {
        format!("{SERVER_ANSWER}{server_id}")
    }

    /// Whether it still holds while `office` uses the server. Only “continue here” is about that office
    /// alone, so a third one that marks the server is asked about again.
    pub fn holds_against(&self, office: &OfficeMark) -> bool {
        self.choice != ServerChoice::ContinueHere || self.office.id == office.id
    }
}

#[cfg(test)]
mod tests {
    use super::ServerAnswer;
    use crate::work::discord::server::office_mark::OfficeMark;
    use crate::work::discord::server::server_choice::ServerChoice;

    fn office(id: &str) -> OfficeMark {
        OfficeMark {
            name: "Blog office".to_owned(),
            id: id.to_owned(),
        }
    }

    #[test]
    fn continues_only_against_the_office_it_was_given_about() {
        let answer = |choice| ServerAnswer {
            choice,
            office: office("first"),
        };

        assert!(answer(ServerChoice::ContinueHere).holds_against(&office("first")));
        assert!(!answer(ServerChoice::ContinueHere).holds_against(&office("third")));
        assert!(answer(ServerChoice::NewServer).holds_against(&office("third")));
        assert!(answer(ServerChoice::NotThisServer).holds_against(&office("third")));
    }
}
