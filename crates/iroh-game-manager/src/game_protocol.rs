use std::sync::Arc;

use anyhow::Context;
use futures::{SinkExt, StreamExt};
use iroh::{
    endpoint::{RecvStream, SendStream},
    protocol::ProtocolHandler,
};
use tokio::{select, sync::mpsc, task::AbortHandle};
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

        let actor = GameProtocolActor::new(connection, read, msg_tx, self.state.clone());
        actor.start();
        Ok(())
    }
}

pub struct GameProtocolActor {
    /// Network connection
    connection: iroh::endpoint::Connection,

    /// Sender for sending messages
    msg_tx: GameProtocolActorWriteRef,

    /// Reference to self for sending messages
    pub actor_ref: GameProtocolActorRef,

    /// Channel for receiving messages sent to the actor ref from the game
    /// manager
    msg_rx: mpsc::UnboundedReceiver<GameProtocolMessage>,

    /// Readable stream for incoming messages
    read: FramedRead<RecvStream, GameProtocolCodec>,

    /// Game manager state
    state: Arc<IrohGameManagerState>,
    /// Index of the player (Only present if join has completed)
    player_index: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct GameProtocolActorRef {
    pub tx: mpsc::UnboundedSender<GameProtocolMessage>,
}

impl GameProtocolActor {
    pub fn new(
        connection: iroh::endpoint::Connection,
        read: FramedRead<RecvStream, GameProtocolCodec>,
        msg_tx: GameProtocolActorWriteRef,
        state: Arc<IrohGameManagerState>,
    ) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let actor_ref: GameProtocolActorRef = GameProtocolActorRef { tx };

        Self {
            connection,
            read,
            msg_tx,
            msg_rx: rx,
            actor_ref,
            state,
            player_index: None,
        }
    }

    pub fn start(self) -> AbortHandle {
        tokio::spawn(self.run()).abort_handle()
    }

    async fn run(mut self) {
        loop {
            select! {
                // Messages from the game manager
                msg = self.msg_rx.recv() => {
                    let msg= match msg {
                        Some(value)=> value,
                        None => return,
                    };

                    if let Err(error)= self.handle_message(msg, true).await {
                        tracing::error!(?error, "failed to handle message");
                        break;
                    }
                }

                // Messages from the network
                msg = self.read.next() => {
                    let msg = match msg {
                        Some(Ok(value)) => value,
                        Some(Err(error)) => {
                            tracing::error!(?error, "error reading from actor");
                            return;
                        }
                        None => return,
                    };

                    if let Err(error)= self.handle_message(msg, false).await {
                        tracing::error!(?error, "failed to handle message");
                        break;
                    }
                }
            }
        }
    }

    async fn handle_message(
        &mut self,
        message: GameProtocolMessage,
        _game_manager: bool,
    ) -> anyhow::Result<()> {
        match message {
            GameProtocolMessage::Join(message) => {
                match self
                    .state
                    .try_accept_actor(
                        self.connection.remote_id(),
                        self.actor_ref.clone(),
                        message.user,
                    )
                    .await
                {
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
                // Message received
                let player_index = match self.player_index {
                    Some(value) => value,
                    None => {
                        tracing::warn!(
                            "got a game protocol send message from a player who hasn't joined"
                        );
                        return Ok(());
                    }
                };

                if let Err(error) = self.state.pool.send(player_index, message.message) {
                    tracing::error!(?error, "failed to send message through pool")
                }
            }

            GameProtocolMessage::GameManagerEvent(event) => {
                if let Err(error) = self.state.forward_game_manager_event(event).await {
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
