use std::io::{Error, ErrorKind};
use std::net::SocketAddr;

use axum::serve::Listener;
use futures_util::future::select_all;
use tokio::net::{TcpListener, TcpStream, lookup_host};

/// Listens on every address the office's host stands for. `localhost` is both `127.0.0.1` and `::1`:
/// an office on only one of them would leave the other to a different program, which the browser may
/// open instead.
#[derive(Debug, Default)]
pub struct OfficeListener {
    listeners: Vec<TcpListener>,
}

impl OfficeListener {
    /// Fails when any of the addresses is taken, and passes over one this machine doesn't have, such
    /// as `::1` where IPv6 is off.
    pub async fn bind(address: &str) -> std::io::Result<Self> {
        let mut listeners = Vec::new();
        for resolved in lookup_host(address).await? {
            match TcpListener::bind(resolved).await {
                Ok(listener) => listeners.push(listener),
                Err(error) if error.kind() == ErrorKind::AddrNotAvailable => {}
                Err(error) => return Err(error),
            }
        }
        if listeners.is_empty() {
            return Err(Error::from(ErrorKind::AddrNotAvailable));
        }

        Ok(Self { listeners })
    }

    /// Listens where `other` does too.
    pub fn join(&mut self, other: Self) {
        self.listeners.extend(other.listeners);
    }
}

impl Listener for OfficeListener {
    type Io = TcpStream;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        let accepting = self
            .listeners
            .iter_mut()
            .map(|listener| Box::pin(Listener::accept(listener)));

        select_all(accepting).await.0
    }

    fn local_addr(&self) -> std::io::Result<Self::Addr> {
        self.listeners
            .first()
            .ok_or_else(|| Error::from(ErrorKind::NotConnected))?
            .local_addr()
    }
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;

    use axum::serve::Listener;
    use tokio::net::{TcpListener, TcpStream};

    use super::OfficeListener;

    async fn free_port() -> u16 {
        TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    }

    #[tokio::test]
    async fn answers_on_every_address_of_localhost() {
        let port = free_port().await;
        let mut listener = OfficeListener::bind(&format!("localhost:{port}")).await.unwrap();

        for address in ["127.0.0.1", "::1"] {
            let Ok(page) = TcpStream::connect((address, port)).await else {
                assert_eq!(address, "::1", "the office doesn't answer on {address}");
                continue;
            };
            let (_, from) = listener.accept().await;
            assert_eq!(from, page.local_addr().unwrap());
        }
    }

    #[tokio::test]
    async fn answers_where_a_joined_listener_does() {
        let mut listener = OfficeListener::bind("127.0.0.1:0").await.unwrap();
        let other = OfficeListener::bind("127.0.0.1:0").await.unwrap();
        let address = other.local_addr().unwrap();
        listener.join(other);

        let page = TcpStream::connect(address).await.unwrap();

        assert_eq!(listener.accept().await.1, page.local_addr().unwrap());
    }

    #[tokio::test]
    async fn refuses_an_address_another_program_has_even_when_the_other_one_is_free() {
        let other_program = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = other_program.local_addr().unwrap().port();

        let error = OfficeListener::bind(&format!("localhost:{port}")).await.unwrap_err();

        assert_eq!(error.kind(), ErrorKind::AddrInUse);
    }
}
