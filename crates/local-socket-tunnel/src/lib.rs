use anyhow::Context;
use bytes::Bytes;
use futures::{StreamExt, future::try_join_all};
use std::{
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    sync::Arc,
};
use tokio::{net::UdpSocket, sync::mpsc};
use tokio_stream::wrappers::UnboundedReceiverStream;
use tokio_util::{codec::BytesCodec, udp::UdpFramed};

/// Localhost address that will automatically determine the port
pub const SOCKET_ANY_ADDRESS: SocketAddr =
    SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0));

/// Port that the game itself is on
pub const GAME_HOST_PORT: u16 = 3659;

// Local address the client uses to send packets
pub static LOCAL_SEND_TARGET: SocketAddr =
    SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, GAME_HOST_PORT));

#[derive(Debug)]
struct LocalSocket {
    /// Channel to send messages through the socket
    tx: mpsc::UnboundedSender<Bytes>,
    /// Address the socket is bound to
    address: SocketAddrV4,
}

#[derive(Debug)]
pub struct SocketTunnelPool {
    /// Pool of available sockets
    sockets: Vec<LocalSocket>,
}

/// Handle for the owner of a socket tunnel pool, contains the owned
/// receiver for socket messages and a arc to the pool for sending
/// responses and requesting addresses
pub struct SocketTunnelPoolOwner {
    pub receiver: mpsc::UnboundedReceiver<SocketMessage>,
    pub pool: Arc<SocketTunnelPool>,
}

pub struct SocketMessage {
    /// Inbound bytes
    pub message: Bytes,

    /// Socket the message came from
    pub socket_id: usize,
}

async fn start_socket(addr: SocketAddr) -> anyhow::Result<(UdpSocket, SocketAddrV4)> {
    let socket = UdpSocket::bind(addr).await?;
    let local_addr = match socket.local_addr()? {
        SocketAddr::V4(addr) => addr,
        addr => anyhow::bail!(
            "local bound address was exected to be an IPv4 address but instead {addr} was bound"
        ),
    };
    socket.connect(LOCAL_SEND_TARGET).await?;
    Ok((socket, local_addr))
}

/// Turns a [UdpSocket] into a receiver that produces the bytes sent to
/// the socket and sends any bytes from `rx` to the socket
///
/// Turns a [UdpSocket] into a messaging based channel
///
/// Any messages send through `rx` will be sent through the underlying socket
///
/// Any messages received by the socket will be sent through the `tx` channel
fn create_socket_channel(
    socket_id: usize,
    socket: UdpSocket,
    rx: mpsc::UnboundedReceiver<Bytes>,
    tx: mpsc::UnboundedSender<SocketMessage>,
) {
    let framed = UdpFramed::new(socket, BytesCodec::new());
    let (mut socket_sink, mut socket_stream) = framed.split();

    // Background task to forward everything from the send stream into the socket sink
    tokio::spawn(async move {
        let stream = UnboundedReceiverStream::new(rx).map(|bytes| Ok((bytes, LOCAL_SEND_TARGET)));
        if let Err(error) = stream.forward(&mut socket_sink).await {
            tracing::error!(?error, "failed to send udp message");
        }
    });

    tokio::spawn(async move {
        while let Some(item) = socket_stream.next().await {
            let (bytes, _socket_addr) = match item {
                Ok(value) => value,
                Err(error) => {
                    tracing::error!(?error, "error while reading from socket");
                    return;
                }
            };

            if tx
                .send(SocketMessage {
                    socket_id,
                    message: bytes.freeze(),
                })
                .is_err()
            {
                break;
            }
        }
    });
}

async fn allocate_socket(
    socket_id: usize,
    recv_tx: mpsc::UnboundedSender<SocketMessage>,
) -> anyhow::Result<LocalSocket> {
    let (send_tx, send_rx) = mpsc::unbounded_channel();
    let (socket, address) = start_socket(SOCKET_ANY_ADDRESS).await?;
    create_socket_channel(socket_id, socket, send_rx, recv_tx);

    Ok(LocalSocket {
        tx: send_tx,
        address,
    })
}

impl SocketTunnelPool {
    fn new(sockets: Vec<LocalSocket>) -> Self {
        Self { sockets }
    }

    /// Allocate a new socket pool
    pub async fn allocate(count: usize) -> anyhow::Result<SocketTunnelPoolOwner> {
        let (recv_tx, recv_rx) = mpsc::unbounded_channel();

        let futures = (0..count).map(|index| allocate_socket(index, recv_tx.clone()));
        let sockets = try_join_all(futures).await?;
        let pool = Arc::new(Self::new(sockets));

        Ok(SocketTunnelPoolOwner {
            receiver: recv_rx,
            pool,
        })
    }

    /// Send a message back to a return address
    pub fn send(&self, socket_id: usize, message: Bytes) -> anyhow::Result<()> {
        let socket = self.sockets.get(socket_id).context("socket not found")?;

        socket.tx.send(message).context("socket closed")
    }

    /// Get the addresses of all the sockets in the pool
    pub fn socket_addresses(&self) -> Vec<SocketAddrV4> {
        self.sockets
            .iter()
            .map(|socket| socket.address)
            .collect::<Vec<SocketAddrV4>>()
    }
}
