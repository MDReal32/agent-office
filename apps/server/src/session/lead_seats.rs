use std::sync::Arc;

use tokio::sync::watch;

use super::lead_seat::LeadSeat;

/// The seat a session's lead has now. Whoever gives them another needs not know the session.
#[derive(Debug)]
pub struct LeadSeats {
    current: watch::Sender<Arc<LeadSeat>>,
}

impl LeadSeats {
    pub fn new(seat: LeadSeat) -> Self {
        Self {
            current: watch::Sender::new(Arc::new(seat)),
        }
    }

    /// Has the lead work in another folder or as something else once they are done with what they do now, in
    /// the same conversation.
    pub fn give(&self, seat: LeadSeat) {
        self.current.send_modify(|current| {
            let earlier_root = if current.root == seat.root {
                current.earlier_root.clone()
            } else {
                Some(current.root.clone())
            };
            *current = Arc::new(LeadSeat { earlier_root, ..seat });
        });
    }

    pub fn subscribe(&self) -> watch::Receiver<Arc<LeadSeat>> {
        self.current.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use super::{LeadSeat, LeadSeats};
    use crate::session::build_agent_role::build_agent_role;

    #[test]
    fn remembers_where_the_conversation_is_until_the_folder_changes_again() {
        let role = build_agent_role("coordinator", None);
        let seat = |root: &str| LeadSeat::new(Arc::new(PathBuf::from(root)), role.clone());
        let seats = LeadSeats::new(seat("/home/repos/shop"));
        let current = seats.subscribe();

        seats.give(seat("/home"));
        seats.give(seat("/home"));

        let earlier_root = current.borrow().earlier_root.clone();
        assert_eq!(earlier_root, Some(Arc::new(PathBuf::from("/home/repos/shop"))));
    }
}
