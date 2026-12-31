use super::cannot_ask::CannotAsk;
use super::connection::Connection;
use super::connection_state::ConnectionState;
use super::disconnection::Disconnection;

/// What the page asks the owner about a home's repositories: one to connect or one to take out, and never
/// both, since the office changes one repository at a time.
#[derive(Debug, Default)]
pub struct HomeRequests {
    pub connection: Option<Connection>,
    pub disconnection: Option<Disconnection>,
}

impl HomeRequests {
    /// Refuses a further repository while one is being connected or one leaves. A connection the owner hasn't
    /// answered gives way to the new one.
    pub fn check_connect(&self) -> Result<(), CannotAsk> {
        if self.is_connecting() {
            return Err(CannotAsk::Busy);
        }

        self.check_disconnection()
    }

    /// Refuses to take a repository out while the owner is asked about any other, or one is under way.
    pub fn check_disconnect(&self) -> Result<(), CannotAsk> {
        match &self.connection {
            Some(_) if self.is_connecting() => Err(CannotAsk::Busy),
            Some(connection) => Err(CannotAsk::Unanswered(connection.name.clone())),
            None => self.check_disconnection(),
        }
    }

    /// Whether a repository is being connected or taken out right now, which a restart would break off.
    pub fn is_under_way(&self) -> bool {
        self.is_connecting()
            || self
                .disconnection
                .as_ref()
                .is_some_and(|disconnection| disconnection.state.is_under_way())
    }

    fn is_connecting(&self) -> bool {
        self.connection
            .as_ref()
            .is_some_and(|connection| connection.state == ConnectionState::Connecting)
    }

    fn check_disconnection(&self) -> Result<(), CannotAsk> {
        match &self.disconnection {
            Some(disconnection) if disconnection.state.is_under_way() => Err(CannotAsk::Busy),
            Some(disconnection) => Err(CannotAsk::Unanswered(disconnection.name.clone())),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::HomeRequests;
    use crate::connect::cannot_ask::CannotAsk;
    use crate::connect::connection::Connection;
    use crate::connect::connection_state::ConnectionState;
    use crate::connect::disconnection::Disconnection;
    use crate::connect::disconnection_state::DisconnectionState;

    fn connection(state: ConnectionState) -> Option<Connection> {
        Some(Connection {
            id: "1".to_owned(),
            github: "example-org/blog".to_owned(),
            name: "blog".to_owned(),
            address: "https://github.com/example-org/blog".to_owned(),
            description: None,
            is_private: false,
            branch: "main".to_owned(),
            pushed_at: None,
            state,
        })
    }

    fn disconnection(state: DisconnectionState) -> Option<Disconnection> {
        Some(Disconnection {
            id: "2".to_owned(),
            name: "shop".to_owned(),
            github: "example-org/shop".to_owned(),
            address: "https://github.com/example-org/shop".to_owned(),
            unfinished_features: 0,
            running_agents: 0,
            folder: "/home/.state/disconnected/shop".to_owned(),
            state,
        })
    }

    fn failed() -> DisconnectionState {
        DisconnectionState::Failed {
            problem: "git".to_owned(),
        }
    }

    #[test]
    fn asks_about_either_when_nothing_is_open() {
        let requests = HomeRequests::default();

        assert_eq!(requests.check_connect(), Ok(()));
        assert_eq!(requests.check_disconnect(), Ok(()));
        assert!(!requests.is_under_way());
    }

    #[test]
    fn lets_a_new_connection_take_the_place_of_one_the_owner_has_not_answered() {
        let requests = HomeRequests {
            connection: connection(ConnectionState::Asked),
            disconnection: None,
        };

        assert_eq!(requests.check_connect(), Ok(()));
        assert!(!requests.is_under_way());
    }

    #[test]
    fn takes_nothing_out_while_the_page_asks_about_a_connection() {
        let failed = ConnectionState::Failed {
            problem: "git".to_owned(),
        };
        for state in [ConnectionState::Asked, failed] {
            let requests = HomeRequests {
                connection: connection(state),
                disconnection: None,
            };

            assert_eq!(
                requests.check_disconnect(),
                Err(CannotAsk::Unanswered("blog".to_owned()))
            );
        }
    }

    #[test]
    fn asks_about_nothing_while_a_repository_is_being_connected() {
        let requests = HomeRequests {
            connection: connection(ConnectionState::Connecting),
            disconnection: None,
        };

        assert_eq!(requests.check_connect(), Err(CannotAsk::Busy));
        assert_eq!(requests.check_disconnect(), Err(CannotAsk::Busy));
        assert!(requests.is_under_way());
    }

    #[test]
    fn asks_about_nothing_while_the_page_asks_whether_a_repository_leaves() {
        for state in [DisconnectionState::Asked, failed()] {
            let requests = HomeRequests {
                connection: None,
                disconnection: disconnection(state),
            };
            let refusal = Err(CannotAsk::Unanswered("shop".to_owned()));

            assert_eq!(requests.check_connect(), refusal);
            assert_eq!(requests.check_disconnect(), refusal);
            assert!(!requests.is_under_way());
        }
    }

    #[test]
    fn asks_about_nothing_while_a_repository_leaves() {
        for state in [DisconnectionState::Stopping, DisconnectionState::Disconnecting] {
            let requests = HomeRequests {
                connection: None,
                disconnection: disconnection(state),
            };

            assert_eq!(requests.check_connect(), Err(CannotAsk::Busy));
            assert_eq!(requests.check_disconnect(), Err(CannotAsk::Busy));
            assert!(requests.is_under_way());
        }
    }
}
