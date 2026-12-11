use std::collections::HashMap;

use anyhow::Context;
use iroh::{EndpointAddr, EndpointId};
use pocket_relay_desktop_services::{
    models::game_manager::{GameSettings, GameState},
    services::game_manager::GameManagerEvent,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::mpsc;

use crate::{game_protocol::GameProtocolActorRef, game_protocol_codec::GameProtocolMessage};

pub const MAX_PLAYERS: usize = 4;

#[derive(Debug)]
pub struct IrohGame {
    /// Whether the current player is the host
    pub host: bool,

    /// Address to reach the host
    pub host_addr: EndpointAddr,

    /// The players currently in the game
    pub players: Vec<IrohGamePlayer>,

    /// Event sender to send events back to the session
    pub event_tx: mpsc::UnboundedSender<GameManagerEvent>,

    /// State of the game
    pub state: IrohGameState,
}

impl IrohGame {
    pub fn ensure_is_host(&self) -> anyhow::Result<()> {
        if !self.host {
            anyhow::bail!("only the host can alter the game");
        }

        Ok(())
    }

    pub fn check_joinable(&self) -> Result<(), GameIneligibleReason> {
        let full = self.players.len() == MAX_PLAYERS;
        if full {
            return Err(GameIneligibleReason::Full);
        }

        // TODO: Check game state allows joining
        let game_state_allows_joining = true;
        if !game_state_allows_joining {
            return Err(GameIneligibleReason::DisallowedState);
        }

        Ok(())
    }

    pub fn emit_game_event(&self, event: GameManagerEvent) -> anyhow::Result<()> {
        self.event_tx
            .send(event.clone())
            .context("event channel is closed")?;

        for player in self.players.iter().skip(1) {
            if let Some(actor) = player.actor.as_ref() {
                // Handle a client has lost connection
                _ = actor
                    .tx
                    .send(GameProtocolMessage::GameManagerEvent(event.clone()));
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct IrohGameActorAccepted {
    pub index: usize,
    pub state: IrohGameState,
    pub players: Vec<IrohGamePlayerSnapshot>,
}

#[derive(Debug, Clone)]
pub struct IrohGameState {
    /// Current game state
    pub state: GameState,
    /// Settings of the game
    pub setting: GameSettings,
    /// Attributes of the game
    pub attributes: HashMap<String, String>,
    /// Unique random seed for the game
    pub seed: u32,
}

impl IrohGameState {
    pub fn new(setting: GameSettings, attributes: HashMap<String, String>, seed: u32) -> Self {
        Self {
            state: Default::default(),
            setting,
            attributes,
            seed,
        }
    }
}

#[derive(Debug)]
pub struct IrohGamePlayer {
    /// Address of the player
    pub addr: EndpointId,
    /// Reference to the actor
    pub actor: Option<GameProtocolActorRef>,
    /// Name of the player
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct IrohGamePlayerSnapshot {
    /// Address of the player
    pub addr: EndpointId,
    /// Name of the player
    pub name: String,
}

#[derive(Debug, Error, Serialize, Deserialize)]
pub enum GameIneligibleReason {
    #[error("game is full")]
    Full,
    #[error("current game state is not joinable")]
    DisallowedState,
    #[error("game does not exist")]
    NoGame,
}
