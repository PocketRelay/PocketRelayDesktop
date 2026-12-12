use std::collections::HashMap;

use anyhow::Context;
use iroh::{EndpointAddr, EndpointId};
use pocket_relay_desktop_services::{
    models::{
        game_manager::{GameSettings, GameState},
        users::MinimalUserDto,
    },
    services::game_manager::{
        GameManagerEvent, GameSetupEvent, GameSetupEventContext, GameSetupEventPlayerData,
    },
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

    /// Emits an event to self and all other players
    pub fn emit_game_event(&self, event: GameManagerEvent) -> anyhow::Result<()> {
        self.emit_game_event_to_self(event.clone())?;
        self.emit_game_event_to_others(event)?;
        Ok(())
    }

    /// Emits a game event to the self player
    pub fn emit_game_event_to_self(&self, event: GameManagerEvent) -> anyhow::Result<()> {
        self.event_tx
            .send(event)
            .context("event channel is closed")?;
        Ok(())
    }

    /// Emits events to all other players in the game
    pub fn emit_game_event_to_others(&self, event: GameManagerEvent) -> anyhow::Result<()> {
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

    pub fn create_setup_event(&self, context: GameSetupEventContext) -> GameSetupEvent {
        GameSetupEvent {
            context,
            state: self.state.state,
            settings: self.state.setting,
            attributes: self.state.attributes.clone(),
            reporting_id: 1, // TODO: Proper reporting ID
            seed: self.state.seed,
            player_data: self
                .players
                .iter()
                .enumerate()
                .map(|(index, player)| {
                    GameSetupEventPlayerData {
                        // TODO: Proper slot tracking
                        slot: index + 1,
                        user: player.user.clone(),
                    }
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum IrohGameActorAcceptOutcome {
    Accepted(IrohGameActorAccepted),
    Ineligible(GameIneligibleReason),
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
    /// The user for the player
    pub user: MinimalUserDto,
}

impl IrohGamePlayer {
    /// Emits an event to the player
    pub fn emit_game_event(&self, event: GameManagerEvent) -> anyhow::Result<()> {
        if let Some(actor) = self.actor.as_ref() {
            // Handle a client has lost connection
            _ = actor
                .tx
                .send(GameProtocolMessage::GameManagerEvent(event.clone()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct IrohGamePlayerSnapshot {
    /// Address of the player
    pub addr: EndpointId,
    /// The user for the player
    pub user: MinimalUserDto,
}

#[derive(Debug, Clone, Error, Serialize, Deserialize)]
pub enum GameIneligibleReason {
    #[error("game is full")]
    Full,
    #[error("current game state is not joinable")]
    DisallowedState,
    #[error("game does not exist")]
    NoGame,
    #[error("error during join process")]
    Error,
}
