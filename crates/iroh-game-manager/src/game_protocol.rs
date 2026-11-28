use std::sync::Arc;

use bytes::Bytes;
use iroh::protocol::ProtocolHandler;
use tokio::sync::mpsc;

use crate::state::IrohGameManagerState;

pub const ALPN: &[u8] = b"/pocket-relay/1";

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
        let actor = GameProtocolActor::new(connection, self.state.clone());
        tokio::spawn(actor.run());
        Ok(())
    }
}

pub enum GameProtocolMessage {
    Join(GameProtocolMessageJoin),
    Data(GameProtocolMessageData),
}

pub struct GameProtocolMessageJoin {}

pub struct GameProtocolMessageData {
    message: Bytes,
}

pub struct GameProtocolActor {
    /// Network connection
    connection: iroh::endpoint::Connection,
    /// Game manager state
    state: Arc<IrohGameManagerState>,
    /// Index of the player (Only present if join has completed)
    player_index: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct GameProtocolActorRef {
    tx: mpsc::UnboundedSender<GameProtocolMessage>,
}

impl GameProtocolActor {
    pub fn new(connection: iroh::endpoint::Connection, state: Arc<IrohGameManagerState>) -> Self {
        Self {
            connection,
            state,
            player_index: None,
        }
    }

    async fn run(mut self) {
        let (tx, rx) = mpsc::unbounded_channel();
        let actor_ref: GameProtocolActorRef = GameProtocolActorRef { tx };

        let (send, recv) = self.connection.accept_bi().await.unwrap();

        // TODO: read protocol messages
        loop {
            let message = GameProtocolMessage::Join(GameProtocolMessageJoin {});
            self.handle_message(message, &actor_ref);
        }
    }

    async fn handle_message(
        &mut self,
        message: GameProtocolMessage,
        actor_ref: &GameProtocolActorRef,
    ) {
        match message {
            GameProtocolMessage::Join(_message) => {
                //
                match self
                    .state
                    .try_accept_actor(self.connection.remote_id(), actor_ref.clone())
                    .await
                {
                    Ok(result) => {
                        //TODO: Report result and set index
                        self.player_index = Some(1);
                    }
                    Err(error) => {
                        tracing::error!(?error, "failed to accept actor");
                        //TODO: Report error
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
                        return;
                    }
                };

                if let Err(error) = self.state.pool.send(player_index, message.message) {
                    tracing::error!(?error, "failed to send message through pool")
                }
            }
        }
    }
}
