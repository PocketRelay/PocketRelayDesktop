use std::sync::Arc;

use pocket_relay_desktop_blaze_networking::Packet;
use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPool;
use pocket_relay_desktop_services::{
    models::users::UserDto,
    services::game_manager::{GameManagerEvent, GameSetupEventContext},
};
use tokio::sync::mpsc;

use crate::blaze::{
    components::{game_manager, user_sessions},
    models::{
        game_manager::{
            AttributesChange, DatalessContext, GamePlayerData, GameSetupResponse,
            MatchmakingResult, PlayerState, SettingChange, StateChange,
        },
        util::{
            BlazeSocketAddrV4, IpPairAddress,
            NetworkAddress::{self},
            NotifyUserAdded, NotifyUserRemoved, NotifyUserUpdated, UserDataFlags,
            UserIdentification, UserSessionExtendedData, UserSessionExtendedDataUpdate,
        },
    },
    session::SessionLink,
};

use super::models::game_manager::GameSetupContext;

pub struct GameManagerSession {
    /// The underlying session handle for sending notification packets
    session: SessionLink,

    /// The current user data
    user: UserDto,

    /// Access to the socket tunnel pool to access the known ports of
    /// the tunnel sockets for coordinating player connections
    socket_tunnel_pool: Arc<SocketTunnelPool>,

    /// Channel for events from the game manager
    rx: mpsc::UnboundedReceiver<GameManagerEvent>,
}

impl GameManagerSession {
    pub fn new(
        session: SessionLink,
        user: UserDto,
        socket_tunnel_pool: Arc<SocketTunnelPool>,
        rx: mpsc::UnboundedReceiver<GameManagerEvent>,
    ) -> Self {
        Self {
            session,
            user,
            socket_tunnel_pool,
            rx,
        }
    }

    pub async fn start(mut self) {
        while let Some(msg) = self.rx.recv().await {
            match msg {
                GameManagerEvent::GameSetup(event) => {
                    const DEFAULT_FIT: u16 = 21600;

                    let context = match event.context {
                        GameSetupEventContext::Created => GameSetupContext::Dataless {
                            context: DatalessContext::CreateGameSetup,
                        },
                        GameSetupEventContext::Matchmaking => GameSetupContext::Matchmaking {
                            fit_score: DEFAULT_FIT,
                            max_fit_score: DEFAULT_FIT,
                            session_id: self.user.id,
                            result: MatchmakingResult::JoinedExistingGame,
                            player_id: self.user.id,
                        },
                    };

                    let attributes = event.attributes.into_iter().collect();
                    let sockets = self.socket_tunnel_pool.socket_addresses();

                    let player_data: Vec<GamePlayerData> = event
                        .player_data
                        .into_iter()
                        .zip(sockets)
                        .map(|(player, socket_addr)| {
                            let address = BlazeSocketAddrV4 {
                                addr: *socket_addr.ip(),
                                port: socket_addr.port(),
                            };

                            GamePlayerData {
                                game_id: 1,
                                // TODO: Proper slot tracking
                                slot: player.slot,
                                user: player.user,
                                // TODO: Proper state tracking
                                state: PlayerState::ActiveConnected,

                                network_address: NetworkAddress::AddressPair(IpPairAddress {
                                    external: address,
                                    internal: address,
                                }),
                            }
                        })
                        .collect();

                    self.session.notify(Packet::notify(
                        game_manager::COMPONENT,
                        game_manager::GAME_SETUP,
                        GameSetupResponse {
                            context,
                            id: 1,
                            state: event.state,
                            setting: event.settings,
                            attributes,
                            reporting_id: event.reporting_id,
                            seed: event.seed,
                            player_data,
                        },
                    ));
                }

                GameManagerEvent::AddUserSubscription(event) => {
                    // Notify the addition of this user data to the subscriber
                    self.session.notify(Packet::notify(
                        user_sessions::COMPONENT,
                        user_sessions::USER_ADDED,
                        NotifyUserAdded {
                            session_data: UserSessionExtendedData {
                                game: event.data.game,
                            },
                            user: UserIdentification::from_player(&event.user),
                        },
                    ));

                    // Notify the user that they are now subscribed to this user
                    self.session.notify(Packet::notify(
                        user_sessions::COMPONENT,
                        user_sessions::USER_UPDATED,
                        NotifyUserUpdated {
                            flags: UserDataFlags::SUBSCRIBED | UserDataFlags::ONLINE,
                            player_id: event.user.id,
                        },
                    ));
                }

                GameManagerEvent::RemoveUserSubscription(event) => {
                    // Notify the subscriber they've removed the user subscription
                    self.session.notify(Packet::notify(
                        user_sessions::COMPONENT,
                        user_sessions::USER_REMOVED,
                        NotifyUserRemoved {
                            player_id: event.user_id,
                        },
                    ))
                }

                GameManagerEvent::UserSubscriptionUpdate(event) => {
                    self.session.notify(Packet::notify(
                        user_sessions::COMPONENT,
                        user_sessions::USER_SESSION_EXTENDED_DATA_UPDATE,
                        UserSessionExtendedDataUpdate {
                            user_id: event.user.id,
                            data: UserSessionExtendedData {
                                game: event.data.game,
                            },
                        },
                    ));
                }

                GameManagerEvent::GameStateChange(event) => {
                    self.session.notify(Packet::notify(
                        game_manager::COMPONENT,
                        game_manager::GAME_STATE_CHANGE,
                        StateChange {
                            id: 1,
                            state: event.state,
                        },
                    ));
                }
                GameManagerEvent::GameSettingsChange(event) => {
                    self.session.notify(Packet::notify(
                        game_manager::COMPONENT,
                        game_manager::GAME_SETTINGS_CHANGE,
                        SettingChange {
                            id: 1,
                            settings: event.settings,
                        },
                    ));
                }
                GameManagerEvent::GameAttributesChange(event) => {
                    let attributes = event.attributes.into_iter().collect();
                    self.session.notify(Packet::notify(
                        game_manager::COMPONENT,
                        game_manager::GAME_ATTRIB_CHANGE,
                        AttributesChange { id: 1, attributes },
                    ));
                }
                _ => {}
            }
        }
    }
}
