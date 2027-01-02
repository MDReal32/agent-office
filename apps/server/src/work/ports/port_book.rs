use std::collections::BTreeSet;
use std::net::{Ipv4Addr, TcpListener};
use std::sync::{Arc, Mutex, PoisonError};

use super::constants::{FIRST_PORT, PORT_BLOCKS, PORTS_PER_STEP};
use super::port_block::PortBlock;

/// Gives every step ports of its own.
#[derive(Debug, Default)]
pub struct PortBook {
    taken: Arc<Mutex<BTreeSet<u16>>>,
}

impl PortBook {
    /// Ports that no other step has and nothing listens on. Each office on a machine starts to look at
    /// another place, for one can't know what the other gave out.
    pub fn reserve(&self) -> Option<PortBlock> {
        let mut taken = self.taken.lock().unwrap_or_else(PoisonError::into_inner);
        let offset = u16::try_from(std::process::id() % u32::from(PORT_BLOCKS)).unwrap_or(0);
        let first = (0..PORT_BLOCKS)
            .map(|step| FIRST_PORT + (offset + step) % PORT_BLOCKS * PORTS_PER_STEP)
            .find(|first| !taken.contains(first) && is_free(*first))?;
        taken.insert(first);

        Some(PortBlock {
            first,
            taken: self.taken.clone(),
        })
    }
}

fn is_free(first: u16) -> bool {
    (first..first + PORTS_PER_STEP).all(|port| TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok())
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, TcpListener};
    use std::sync::{Mutex, PoisonError};

    use super::PortBook;
    use crate::work::ports::constants::PORTS_PER_STEP;

    /// Both tests look at the same ports, and a look holds a port for a moment.
    static PORTS: Mutex<()> = Mutex::new(());

    #[test]
    fn gives_no_port_twice_while_it_is_held() {
        let _turn = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
        let book = PortBook::default();

        let one = book.reserve().unwrap();
        let other = book.reserve().unwrap();
        assert!(one.first.abs_diff(other.first) >= PORTS_PER_STEP);

        let first = one.first;
        drop(one);
        assert!(!book.taken.lock().unwrap().contains(&first));
    }

    #[test]
    fn passes_over_ports_that_something_listens_on() {
        let _turn = PORTS.lock().unwrap_or_else(PoisonError::into_inner);
        let book = PortBook::default();
        let free = book.reserve().unwrap();
        let first = free.first;
        let _server = TcpListener::bind((Ipv4Addr::LOCALHOST, first + 3)).unwrap();
        drop(free);

        assert_ne!(book.reserve().unwrap().first, first);
    }
}
