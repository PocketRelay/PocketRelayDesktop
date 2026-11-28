use std::sync::Arc;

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
        let actor = GameProtocolActor {
            connection,
            state: self.state.clone(),
        };

        tokio::spawn(actor.run());

        Ok(())
    }
}

pub enum GameProtocolMessage {
    Join,
}

pub struct GameProtocolActor {
    connection: iroh::endpoint::Connection,
    state: Arc<IrohGameManagerState>,
}

impl GameProtocolActor {
    async fn run(self) {
        let (tx, rx) = mpsc::unbounded_channel();
        let actor_ref: GameProtocolActorRef = GameProtocolActorRef { tx };

        let (send, recv) = self.connection.accept_bi().await.unwrap();

        // TODO: select between reading game protocol messages in and sending them out when they come from rx
        let message = GameProtocolMessage::Join;
        match message {
            GameProtocolMessage::Join => {
                //
                match self
                    .state
                    .try_accept_actor(self.connection.remote_id(), actor_ref)
                    .await
                {
                    Ok(result) => {
                        //TODO: Report result
                    }
                    Err(error) => {
                        //TODO: Report error
                    }
                }
            }
        }

        // TODO: Handle messages and whatnot
    }
}

#[derive(Debug)]
pub struct GameProtocolActorRef {
    tx: mpsc::UnboundedSender<GameProtocolMessage>,
}
