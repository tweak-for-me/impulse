//! The remote panel's server: the built panel, pairing and the WebSocket, on this machine's LAN address. It keeps no
//! app state: pairing, tokens, commands and covers go to the app through `client::api::ServerSide`.

mod address;
mod http;
mod socket;

use std::{
    future::Future,
    io,
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener as StdListener},
    time::Duration,
};

use async_io::Timer;
use async_net::TcpListener;
use client::api::ServerSide;
use futures::{FutureExt, StreamExt, future, select, stream::FuturesUnordered};

pub use address::networks;

const CONNECTIONS: usize = 16;
/// The panel's port, or one of the next free ones.
const PORT: u16 = 8742;
const PORTS: u16 = 20;
/// Reading a request, writing an answer, waiting for the app.
const DEADLINE: Duration = Duration::from_secs(10);

pub struct Server {
    listener: TcpListener,
    address: SocketAddr,
}

impl Server {
    /// Listens on `chosen` while this PC has it, else on the LAN address the route picks; on `PORT` or one of the next
    /// free ones.
    pub fn bind(chosen: Option<Ipv4Addr>) -> io::Result<Self> {
        let listen = |ip: IpAddr| (PORT..PORT + PORTS).find_map(|port| StdListener::bind((ip, port)).ok());
        let listener = match chosen.and_then(|ip| listen(ip.into())) {
            Some(listener) => listener,
            None => listen(address::lan()?).ok_or_else(|| io::Error::new(io::ErrorKind::AddrInUse, "no free port"))?,
        };
        Self::over(listener)
    }

    fn over(listener: StdListener) -> io::Result<Self> {
        let address = listener.local_addr()?;
        Ok(Self { listener: listener.try_into()?, address })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// Serves until dropped; dropping it closes every connection.
    pub async fn serve(self, side: ServerSide) {
        // Declared first: the connections borrow it and drop before it.
        let busy = http::Busy::default();
        let mut connections = FuturesUnordered::new();
        loop {
            // Full: the rest wait in the backlog.
            let full = connections.len() >= CONNECTIONS;
            let accept = async { if full { future::pending().await } else { self.listener.accept().await } };
            select! {
                accepted = accept.fuse() => match accepted {
                    Ok((stream, peer)) if address::private(peer.ip()) => {
                        connections.push(http::connection(stream, self.address, &side, &busy));
                    }
                    Ok(_) => {}
                    Err(e) => {
                        log::warn!("remote: accept: {e}");
                        Timer::after(Duration::from_millis(200)).await;
                    }
                },
                () = connections.select_next_some() => {}
            }
        }
    }
}

/// `work`, unless it takes longer than `DEADLINE`.
async fn within<T>(work: impl Future<Output = T>) -> Option<T> {
    select! {
        done = work.fuse() => Some(done),
        _ = FutureExt::fuse(Timer::after(DEADLINE)) => None,
    }
}

#[cfg(test)]
mod tests;
