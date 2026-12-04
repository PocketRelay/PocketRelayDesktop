use std::sync::Arc;

use anyhow::Context;
use gpui_kit::component::{Theme, ThemeMode, TitleBar};
use gpui_kit::*;
use pocket_relay_desktop_iroh_game_manager::IrohGameManager;
use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPool;
use pocket_relay_desktop_server::services::Services;
use pocket_relay_desktop_server::services::blaze::BlazeServerDependencies;
use pocket_relay_desktop_server::services::rpc::RpcServer;
use pocket_relay_desktop_services::services::game_manager::GameManagerService;
use pocket_relay_desktop_services::services::users::UsersService;

use crate::config::{Config, load_config_from_path, save_rpc_state};
use crate::screens::app::AppScreen;
use crate::services::DummyUsersService;
use crate::state::config::ConfigState;
use crate::utils::gpui_tokio::{Tokio, init_tokio};
use crate::utils::logging;
use crate::utils::paths::get_project_dirs;

pub mod config;
pub mod screens;
pub mod services;
pub mod state;
pub mod utils;

fn init_theme(cx: &mut App) {
    // Set the theme to dark
    Theme::change(ThemeMode::Dark, None, cx);

    // Move the notifications to the bottom right
    let theme = Theme::global_mut(cx);
    theme.notification.placement = Anchor::BottomRight;
}

fn init_user_service() -> Arc<dyn UsersService> {
    // TODO: In future this would use an actual implementation that interacts with the
    // remote user service
    Arc::new(DummyUsersService::default())
}

fn main() -> anyhow::Result<()> {
    logging::setup();

    let paths = get_project_dirs().context("failed to load project dirs")?;

    application().with_assets(assets::Assets).run(move |cx| {
        init(cx);
        init_theme(cx);
        init_tokio(cx);

        let config_base_path = paths.config_dir();
        let config_path = config_base_path.join("config.json");

        let read_config_path = config_path.clone();

        let config = Tokio::block_on(
            cx,
            async move { load_config_from_path(&read_config_path).await },
        );

        let users_service = init_user_service();

        let sockets = Tokio::block_on(cx, SocketTunnelPool::allocate(4));
        let sockets_pool = match sockets {
            Ok(value) => value,
            Err(error) => {
                // TODO: Render a dedicated app window instead
                tracing::error!(?error, "failed to start socket pool");
                cx.show_system_notification(SystemNotification {
                    tag: "startup-failure".into(),
                    title: "Failed to start socket pool".into(),
                    body: "One or more internal service failed to start, Pocket Relay will be unavailable".into(),
                    actions: Default::default(),
                });
                return;
            }
        };

        let socket_tunnel_pool = sockets_pool.pool.clone();

        let iroh_game_manager = Tokio::block_on(cx, IrohGameManager::create(sockets_pool));
        let iroh_game_manager = match iroh_game_manager {
            Ok(value) => value,
            Err(error) => {
                // TODO: Render a dedicated app window instead
                tracing::error!(?error, "failed to start game manager");
                cx.show_system_notification(SystemNotification {
                    tag: "startup-failure".into(),
                    title: "Failed to start game manager".into(),
                    body: "One or more internal service failed to start, Pocket Relay will be unavailable".into(),
                    actions: Default::default(),
                });
                return;
            }
        };

        let game_manager_service: Box<dyn GameManagerService> = Box::new(iroh_game_manager);

        let blaze_dependencies = BlazeServerDependencies { users_service, game_manager_service, socket_tunnel_pool };
        let services = Tokio::block_on(cx, Services::start(blaze_dependencies));
        let services = match services {
            Ok(value) => value,
            Err(error) => {
                // TODO: Render a dedicated app window instead
                tracing::error!(?error, "failed to start services");
                cx.show_system_notification(SystemNotification {
                    tag: "startup-failure".into(),
                    title: "Failed to start services".into(),
                    body: "One or more internal service failed to start, Pocket Relay will be unavailable".into(),
                    actions: Default::default(),
                });
                return;
            }
        };


        let rpc_service = Tokio::block_on(cx, RpcServer::start(services));
        let rpc_service = match rpc_service {
            Ok(value) => value,
            Err(error) => {
                // TODO: Render a dedicated app window instead
                tracing::error!(?error, "failed to start rpc service");
                cx.show_system_notification(SystemNotification {
                    tag: "startup-failure".into(),
                    title: "Failed to start rpc service".into(),
                    body: "The internal RPC service failed to start, Pocket Relay will be unable to communicate with the client and is thus unavailable".into(),
                    actions: Default::default(),
                });
                return;
            }
        };

        let config = match config {
            Ok(value) => value,
            Err(error) => {
                tracing::error!(?error, "failed to load configuration");
                Config::default()
            }
        };

        dbg!(&config_path, &config);

        if let Some(game_executable) = config.game_executable.clone() {
            let rpc_addr = rpc_service.addr;
            if let Err(error) = Tokio::block_on(cx,async move {
                let game_executable = game_executable;
                save_rpc_state(&game_executable,rpc_addr).await
            }){
                tracing::error!(?error, "failed to start rpc service");
                cx.show_system_notification(SystemNotification {
                    tag: "startup-failure".into(),
                    title: "Failed to enroll rpc service".into(),
                    body: "The internal RPC service failed to enroll for the game client, Pocket Relay will be unable to communicate with the client and is thus unavailable".into(),
                    actions: Default::default(),
                });
            }
        }

        let config_state = ConfigState::new(config, config_path, rpc_service, cx);
        cx.set_global(config_state);

        let bounds = Bounds::centered(None, size(px(800.0), px(600.0)), cx);

        open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Pocket Relay Desktop".into()),
                    ..TitleBar::title_bar_options()
                }),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                // Make sure linux lets us handle the window decorations
                // window_decorations: Some(WindowDecorations::Client),
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| AppScreen::default()),
        )
        .expect("Failed to open window");
    });

    Ok(())
}
