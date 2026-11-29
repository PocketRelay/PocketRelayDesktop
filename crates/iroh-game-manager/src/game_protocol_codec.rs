use std::collections::HashMap;

use bytes::{Buf, BufMut, Bytes};
use iroh::EndpointId;
use pocket_relay_desktop_services::models::game_manager::{GameSettings, GameState};
use serde::{Deserialize, Serialize};
use tokio_util::codec::{Decoder, Encoder};

use crate::game::GameIneligibleReason;

#[derive(Debug, Serialize, Deserialize)]
pub enum GameProtocolMessage {
    /// Message for a request to join the hosts game
    Join(GameProtocolMessageJoin),

    /// Message for a completed join
    Joined(GameProtocolMessageJoined),

    /// Message for a failed join
    JoinFailed(GameProtocolMessageJoinFailed),

    /// Message notification that game settings have changed
    SetGameSettings(GameProtocolMessageSetGameSettings),

    /// Message data to be transmitted to the host
    Data(GameProtocolMessageData),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GameProtocolMessageJoin {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GameProtocolMessageSetGameSettings {
    pub settings: GameSettings,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GameProtocolMessageJoinFailed {
    pub reason: GameIneligibleReason,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GameProtocolMessageJoined {
    /// Index of self
    pub index: usize,
    /// Current game state
    pub state: GameState,
    /// Settings of the game
    pub setting: GameSettings,
    /// Attributes of the game
    pub attributes: HashMap<String, String>,
    /// Unique random seed for the game
    pub seed: u32,
    /// Players list
    pub players: Vec<GameProtocolMessagePlayerSnapshot>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GameProtocolMessagePlayerSnapshot {
    pub addr: EndpointId,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GameProtocolMessageData {
    pub message: Bytes,
}

pub const MAX_FRAME_LENGTH: usize = u16::MAX as usize * 2;

pub struct GameProtocolCodec;

impl Decoder for GameProtocolCodec {
    type Error = anyhow::Error;
    type Item = GameProtocolMessage;

    fn decode(&mut self, src: &mut bytes::BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        if src.len() < 4 {
            return Ok(None);
        }

        // Cloned to read without
        let frame_len = src.clone().get_u32() as usize;
        if frame_len > MAX_FRAME_LENGTH {
            return Err(anyhow::anyhow!(
                "frame length {frame_len} exceeds max {MAX_FRAME_LENGTH}",
            ));
        }

        let total_len = 4 + frame_len;
        if src.len() < total_len {
            src.reserve(total_len - src.len());
            return Ok(None);
        }

        src.advance(4);
        let payload = src.split_to(frame_len);
        let value: GameProtocolMessage = postcard::from_bytes(&payload)?;
        Ok(Some(value))
    }
}

impl Encoder<GameProtocolMessage> for GameProtocolCodec {
    type Error = anyhow::Error;

    fn encode(
        &mut self,
        item: GameProtocolMessage,
        dst: &mut bytes::BytesMut,
    ) -> Result<(), Self::Error> {
        let payload = postcard::to_stdvec(&item)?;
        let frame_len = payload.len();

        if frame_len > MAX_FRAME_LENGTH {
            return Err(anyhow::anyhow!(
                "frame length {frame_len} exceeds max {MAX_FRAME_LENGTH}",
            ));
        }

        dst.reserve(4 + frame_len);
        dst.put_u32(frame_len as u32);
        dst.extend_from_slice(&payload);
        Ok(())
    }
}
