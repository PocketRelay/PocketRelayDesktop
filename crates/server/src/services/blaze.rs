use crate::{
    blaze::{
        routes::router,
        session::{Session, SessionLink},
    },
    services::{ServiceHandle, any_tcp_listener},
};
use pocket_relay_desktop_blaze_networking::BlazeRouter;
use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPool;
use pocket_relay_desktop_services::services::{
    game_manager::GameManagerService, users::UsersService,
};
use std::sync::Arc;
use tokio::net::TcpListener;

/// Server for handling blaze connections
pub struct BlazeServer {
    listener: TcpListener,
    router: Arc<BlazeRouter<SessionLink>>,
}

pub struct BlazeServerDependencies {
    pub users_service: Arc<dyn UsersService>,
    pub game_manager_service: Box<dyn GameManagerService>,
    pub socket_tunnel_pool: Arc<SocketTunnelPool>,
}

impl BlazeServer {
    pub async fn start(dependencies: BlazeServerDependencies) -> anyhow::Result<ServiceHandle> {
        let (listener, addr) = any_tcp_listener().await?;

        let router = router()
            .extension(dependencies.users_service)
            .extension(dependencies.game_manager_service)
            .extension(dependencies.socket_tunnel_pool)
            .build();

        let server = BlazeServer { listener, router };
        let handle = tokio::spawn(server.run()).abort_handle();

        Ok(ServiceHandle { addr, handle })
    }

    async fn run(self) {
        loop {
            let client_stream = match self.listener.accept().await {
                Ok((value, _)) => value,
                Err(error) => {
                    tracing::error!(?error, "failed to accept connection");
                    break;
                }
            };

            Session::start(client_stream, self.router.clone());
        }
    }
}
