use std::sync::Arc;

use anyhow::Context;
use futures::{SinkExt, StreamExt};
use iroh::{
    endpoint::{RecvStream, SendStream},
    protocol::ProtocolHandler,
};
use tokio::task::AbortHandle;
use tokio_util::codec::{FramedRead, FramedWrite};

use crate::{
    game::{GameIneligibleReason, IrohGameActorAcceptOutcome},
    game_protocol_actor::{GameProtocolActorWriteRef, create_game_protocol_actor_writer},
    game_protocol_codec::{
        GameProtocolCodec, GameProtocolMessage, GameProtocolMessageJoinFailed,
        GameProtocolMessageJoined, GameProtocolMessagePlayerSnapshot,
    },
    state::IrohGameManagerState,
};

pub const ALPN: &[u8] = b"/pocket-relay/1";

/// Game protocol, service is run by the host player and clients
/// connect to the host player constructing [GameProtocolActor]
/// instances
#[derive(Debug)]
pub struct GameProtocolHandler {
    state: Arc<IrohGameManagerState>,
}

impl GameProtocolHandler {
    pub fn new(state: Arc<IrohGameManagerState>) -> Self {
        Self { state }
    }
}

impl ProtocolHandler for GameProtocolHandler {
    async fn accept(
        &self,
        connection: iroh::endpoint::Connection,
    ) -> Result<(), iroh::protocol::AcceptError> {
        let (write, read) = connection.accept_bi().await.unwrap();
        let read = FramedRead::new(read, GameProtocolCodec);

        let write = FramedWrite::new(write, GameProtocolCodec);
        let msg_tx = create_game_protocol_actor_writer(write);

        let actor = GameProtocolActor::new(connection, read, msg_tx, self.state.clone(), None);
        actor.start();
        Ok(())
    }
}

pub struct GameProtocolActor {
    /// Network connection
    connection: iroh::endpoint::Connection,

    /// Sender for sending messages
    pub msg_tx: GameProtocolActorWriteRef,

    /// Readable stream for incoming messages
    read: FramedRead<RecvStream, GameProtocolCodec>,

    /// Game manager state
    state: Arc<IrohGameManagerState>,
    /// Index of the player (Only present if join has completed)
    player_index: Option<usize>,
}

impl GameProtocolActor {
    pub fn new(
        connection: iroh::endpoint::Connection,
        read: FramedRead<RecvStream, GameProtocolCodec>,
        msg_tx: GameProtocolActorWriteRef,
        state: Arc<IrohGameManagerState>,
        player_index: Option<usize>,
    ) -> Self {
        Self {
            connection,
            read,
            msg_tx,
            state,
            player_index,
        }
    }

    pub fn start(self) -> AbortHandle {
        tokio::spawn(self.run()).abort_handle()
    }

    async fn run(mut self) {
        loop {
            let msg = match self.read.next().await {
                Some(Ok(value)) => value,
                Some(Err(error)) => {
                    tracing::error!(?error, "error reading from actor");
                    return;
                }
                None => return,
            };

            if let Err(error) = self.handle_message(msg) {
                tracing::error!(?error, "failed to handle message");
                break;
            }
        }
    }

    fn handle_message(&mut self, message: GameProtocolMessage) -> anyhow::Result<()> {
        match message {
            GameProtocolMessage::Join(message) => {
                // Attempt to accept the player trying to join
                match self.state.try_accept_actor(
                    self.connection.remote_id(),
                    self.msg_tx.clone(),
                    message.user,
                ) {
                    Ok(IrohGameActorAcceptOutcome::Accepted(accepted)) => {
                        self.player_index = Some(accepted.index);
                        self.msg_tx
                            .send(GameProtocolMessage::Joined(GameProtocolMessageJoined {
                                index: accepted.index,
                                state: accepted.state.state,
                                setting: accepted.state.setting,
                                attributes: accepted.state.attributes,
                                players: accepted
                                    .players
                                    .into_iter()
                                    .map(|player| GameProtocolMessagePlayerSnapshot {
                                        addr: player.addr,
                                        user: player.user.clone(),
                                    })
                                    .collect(),
                                seed: accepted.state.seed,
                            }))
                            .context("connection closed")?;
                    }
                    Ok(IrohGameActorAcceptOutcome::Ineligible(reason)) => {
                        tracing::warn!(?reason, "failed to accept actor (ineligible)");
                        self.msg_tx
                            .send(GameProtocolMessage::JoinFailed(
                                GameProtocolMessageJoinFailed { reason },
                            ))
                            .context("connection closed")?;
                    }
                    Err(error) => {
                        tracing::error!(?error, "failed to accept actor (error)");
                        self.msg_tx
                            .send(GameProtocolMessage::JoinFailed(
                                GameProtocolMessageJoinFailed {
                                    reason: GameIneligibleReason::Error,
                                },
                            ))
                            .context("connection closed")?;
                    }
                }
            }

            GameProtocolMessage::Data(message) => {
                let player_index = match self.player_index {
                    Some(value) => value,
                    None => {
                        tracing::warn!(
                            "attempted to forward data for a player that isn't connected to a game slot"
                        );
                        return Ok(());
                    }
                };

                // Forward the message out the pool through the respective socket
                if let Err(error) = self.state.pool.send(player_index, message.message) {
                    tracing::error!(?error, "failed to send message through pool")
                }
            }

            GameProtocolMessage::GameManagerEvent(event) => {
                // Forward the game message to ourselves through the current game
                if let Err(error) = self.state.forward_game_manager_event(event) {
                    tracing::error!(?error, "failed to forward game manager event");
                }
            }

            _ => {}
        }

        Ok(())
    }
}

pub async fn request_response(
    read: &mut FramedRead<RecvStream, GameProtocolCodec>,
    write: &mut FramedWrite<SendStream, GameProtocolCodec>,
    msg: GameProtocolMessage,
) -> anyhow::Result<GameProtocolMessage> {
    write.send(msg).await.context("failed to send message")?;

    let response = read
        .next()
        .await
        .context("connection closed without a response")?
        .context("failed to read response")?;

    Ok(response)
}
