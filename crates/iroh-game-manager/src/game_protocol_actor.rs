use futures::{SinkExt, StreamExt};
use iroh::endpoint::SendStream;
use tokio::sync::mpsc;
use tokio_stream::wrappers::UnboundedReceiverStream;
use tokio_util::codec::FramedWrite;

use crate::game_protocol_codec::{GameProtocolCodec, GameProtocolMessage};

/// Handle to write messages to a game protocol actor
#[derive(Debug, Clone)]
pub struct GameProtocolActorWriteRef {
    tx: mpsc::UnboundedSender<GameProtocolMessage>,
}

impl GameProtocolActorWriteRef {
    /// Send a message to the writer
    #[inline]
    pub fn send(
        &self,
        msg: GameProtocolMessage,
    ) -> Result<(), mpsc::error::SendError<GameProtocolMessage>> {
        self.tx.send(msg)
    }
}

pub fn create_game_protocol_actor_writer(
    write: FramedWrite<SendStream, GameProtocolCodec>,
) -> GameProtocolActorWriteRef {
    let (tx, rx) = mpsc::unbounded_channel();

    tokio::spawn(async move {
        let mut write = write;
        let mut rx = UnboundedReceiverStream::new(rx).map(Ok);
        if let Err(error) = write.send_all(&mut rx).await {
            tracing::error!(?error, "error while sending game protocol messages")
        };
    });

    GameProtocolActorWriteRef { tx }
}
