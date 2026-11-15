use std::net::{SocketAddr, SocketAddrV4};

use anyhow::Context;
use tokio::{net::TcpListener, task::AbortHandle};

use crate::{
    services::{
        blaze::{BlazeServer, BlazeServerDependencies},
        http::HttpServer,
        redirector::RedirectorServer,
    },
    utils::addr::any_localhost,
};

pub mod blaze;
mod http;
mod redirector;
pub mod rpc;

/// Handle referencing a service bound to a local socket, contains
/// the address and a handle to abort the task
#[derive(Clone)]
pub struct ServiceHandle {
    /// Local socket address of the server
    pub addr: SocketAddrV4,
    /// Handle to abort the server task
    pub handle: AbortHandle,
}

/// Binds a localhost TCP listener on any available port
pub async fn any_tcp_listener() -> anyhow::Result<(TcpListener, SocketAddrV4)> {
    let listener: TcpListener = TcpListener::bind(any_localhost())
        .await
        .context("failed to bind listener")?;
    let addr = listener
        .local_addr()
        .context("failed to determine local address")?;

    let addr = match addr {
        SocketAddr::V4(addr) => addr,
        SocketAddr::V6(addr) => {
            anyhow::bail!("expected local socket address to be IPv4 but got IPv6: {addr}");
        }
    };

    Ok((listener, addr))
}

#[derive(Clone)]
pub struct Services {
    blaze: ServiceHandle,
    redirector: ServiceHandle,
    http: ServiceHandle,
}

impl Services {
    pub async fn start(blaze_dependencies: BlazeServerDependencies) -> anyhow::Result<Services> {
        let blaze = BlazeServer::start(blaze_dependencies)
            .await
            .context("failed to start blaze server")?;
        let redirector = RedirectorServer::start(blaze.addr)
            .await
            .context("failed to start redirector")?;
        let http = HttpServer::start()
            .await
            .context("failed to start http server")?;

        Ok(Services {
            blaze,
            redirector,
            http,
        })
    }
}
