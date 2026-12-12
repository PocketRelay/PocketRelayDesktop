use std::net::Ipv4Addr;

use pocket_relay_desktop_services::models::{
    game_manager::{GameId, GameSettings, GameState},
    users::UserId,
};
use tdf::{TdfMap, TdfSerialize, TdfType, TdfTyped, types::tagged_union::TAGGED_UNSET_KEY};

use crate::blaze::{
    game_version::{GAME_PROTOCOL_VERSION, GAME_PROTOCOL_VERSION_HASH, MAX_PLAYERS},
    models::{
        game_manager::GamePlayerData,
        util::{BlazeSocketAddrV4, NetworkAddress, PING_SITE_ALIAS, QosNetworkData},
    },
};

#[derive(TdfSerialize, TdfTyped)]
pub enum GameSetupContext {
    /// Context without additional data
    #[tdf(key = 0x0, tag = "VALU")]
    Dataless {
        #[tdf(tag = "DCTX")]
        context: DatalessContext,
    },
    /// Context added from matchmaking
    #[tdf(key = 0x3, tag = "VALU")]
    Matchmaking {
        #[tdf(tag = "FIT")]
        fit_score: u16,
        #[tdf(tag = "MAXF")]
        max_fit_score: u16,
        #[tdf(tag = "MSID")]
        session_id: UserId,
        #[tdf(tag = "RSLT")]
        result: MatchmakingResult,
        #[tdf(tag = "USID")]
        player_id: UserId,
    },
}

#[derive(Debug, Copy, Clone, TdfSerialize, TdfTyped)]
#[repr(u8)]
pub enum MatchmakingResult {
    // CreatedGame = 0x0,
    // JoinedNewGame = 0x1,
    JoinedExistingGame = 0x2,
    // TimedOut = 0x3,
    // Canceled = 0x4,
    // Terminated = 0x5,
    // GameSetupFailed = 0x6,
}

#[derive(Debug, Copy, Clone, TdfSerialize, TdfTyped)]
#[repr(u8)]
pub enum DatalessContext {
    /// Session created the game
    CreateGameSetup = 0x0,
    /// Session joined by ID
    JoinGameSetup = 0x1,
    // IndirectJoinGameFromQueueSetup = 0x2,
    // IndirectJoinGameFromReservationContext = 0x3,
    // HostInjectionSetupContext = 0x4,
}

#[allow(unused)]
#[derive(Debug, Copy, Clone, TdfSerialize, TdfTyped)]
#[repr(u8)]
pub enum PresenceMode {
    // No presence management. E.g. For games that should never be advertised in shell UX and cannot be used for 1st party invites.
    None = 0x0,
    // Full presence as defined by the platform.
    Standard = 0x1,
    // Private presence as defined by the platform. For private games which are closed to uninvited/outside users.
    Private = 0x2,
}

#[allow(unused)]
#[derive(Debug, Copy, Clone, TdfSerialize, TdfTyped)]
#[repr(u8)]
pub enum VoipTopology {
    /// VOIP is disabled (for a game)
    Disabled = 0x0,
    // /// VOIP uses a star topology; typically some form of 3rd party server dedicated to mixing/broadcasting voip streams.
    // DedicatedServer = 0x1
    /// VOIP uses a full mesh topology; each player makes peer connections to the other players/members for voip traffic.
    PeerToPeer = 0x2,
}

#[allow(unused)]
#[derive(Debug, Copy, Clone, TdfSerialize, TdfTyped)]
#[repr(u8)]
pub enum GameNetworkTopology {
    /// client server peer hosted network topology
    PeerHosted = 0x0,
    /// client server dedicated server topology
    Dedicated = 0x1,
    /// Peer to peer full mesh network topology
    FullMesh = 0x82,
    /// Networking is disabled??
    Disabled = 0xFF,
}

#[allow(unused)]
#[derive(Debug, Copy, Clone, TdfSerialize, TdfTyped)]
#[repr(u8)]
pub enum SlotType {
    // Public participant slot, usable by any participant
    PublicParticipant = 0x0,
    // Private participant slot, reserved for invited participant
    PrivateParticipant = 0x1,
}

pub struct GameSetupResponse {
    /// Context of how the game was set
    pub context: GameSetupContext,

    pub id: GameId,
    /// Current game state
    pub state: GameState,
    /// Settings of the game
    pub setting: GameSettings,
    /// Attributes of the game
    pub attributes: TdfMap<String, String>,
    /// Game reporting ID
    pub reporting_id: u64,
    /// Unique random seed for the game
    pub seed: u32,
    /// Data for the players
    pub player_data: Vec<GamePlayerData>,
}

impl TdfSerialize for GameSetupResponse {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        let host = self
            .player_data
            .first()
            .expect("Missing game host for setup");

        w.group(b"GAME", |w| {
            // Admin player list
            w.tag_list_iter_owned(
                b"ADMN",
                self.player_data.iter().map(|player| player.user.id),
            );
            // Game attributes
            w.tag_ref(b"ATTR", &self.attributes);
            // Slot Capacities
            w.tag_list_slice::<usize>(
                b"CAP",
                &[
                    MAX_PLAYERS, /* Public slots */
                    0,           /* Private slots */
                ],
            );
            // Game ID
            w.tag_owned(b"GID", self.id);
            // Game Name
            w.tag_str(b"GNAM", &host.user.username);
            // Game Protocol Version Hash
            w.tag_u64(b"GPVH", GAME_PROTOCOL_VERSION_HASH);
            // Game settings
            w.tag_owned(b"GSET", self.setting.bits());
            // Game Reporting ID
            w.tag_u64(b"GSID", self.reporting_id);
            // Game state
            w.tag_owned(b"GSTA", self.state as u8);
            // Game Type used for game reporting as passed up in the request.
            w.tag_str_empty(b"GTYP");

            let host_address = host.network_address.clone();
            let host_addr_v4 = match host_address {
                NetworkAddress::AddressPair(pair) => Some(pair.internal),
                _ => None,
            };

            {
                // Topology host network list (The heat bug is present so this encoded as a group even though its a union)
                w.tag_list_start(b"HNET", TdfType::Group, 1);

                if let Some(host_addr_v4) = host_addr_v4 {
                    // Override for tunneling forced local host for dedicated server
                    w.write_byte(3);
                    TdfSerialize::serialize(&host_addr_v4, w);
                } else {
                    // Uh oh.. host networking is missing...?
                    w.write_byte(TAGGED_UNSET_KEY);
                    w.write_byte(0);
                }
            }

            // Host session ID
            w.tag_owned(b"HSES", host.user.id);
            w.tag_zero(b"IGNO");

            // Max player capacity
            w.tag_usize(b"MCAP", MAX_PLAYERS);

            // Host network qos data
            // w.tag_ref(b"NQOS", &host_net.qos);

            // TODO: Hardcoded default, determine if we actually need to fake a favorable
            // qos state for direct connection or not
            w.tag_ref(b"NQOS", &QosNetworkData::default());

            // Flag to indicate that this game is not resettable. This applies only to the CLIENT_SERVER_DEDICATED topology.
            // The game will be prevented from ever going into the RESETTABlE state.
            w.tag_bool(b"NRES", false);

            // Game network topology
            w.tag_alt(b"NTOP", GameNetworkTopology::Dedicated);

            // Persisted Game id for the game, used only when game setting's enablePersistedGameIds is true.
            w.tag_str_empty(b"PGID");
            // Persisted Game id secret for the game, used only when game setting's enablePersistedGameIds is true.
            w.tag_blob_empty(b"PGSR");

            // Platform host info
            w.group(b"PHST", |w| {
                w.tag_owned(b"HPID", host.user.id);
                w.tag_zero(b"HSLT");
            });

            // Presence mode
            w.tag_alt(b"PRES", PresenceMode::Standard);
            // Ping site alias
            w.tag_str(b"PSAS", PING_SITE_ALIAS);
            // Queue capacity
            w.tag_zero(b"QCAP");
            // Shared game randomness seed? (a 32 bit number shared between clients)
            w.tag_u32(b"SEED", self.seed);
            // Team capacity
            w.tag_zero(b"TCAP");

            // The topology host for the game (everyone connects to this person).
            w.group(b"THST", |w| {
                // Player ID
                w.tag_owned(b"HPID", host.user.id);
                // Slot ID
                w.tag_zero(b"HSLT");
            });

            w.tag_str(b"UUID", "286a2373-3e6e-46b9-8294-3ef05e479503");
            // VOIP type
            w.tag_alt(b"VOIP", VoipTopology::PeerToPeer);

            // Game Protocol Version
            w.tag_str(b"VSTR", GAME_PROTOCOL_VERSION);

            w.tag_blob_empty(b"XNNC");
            w.tag_blob_empty(b"XSES");
        });

        // Player list
        w.tag_list_slice(b"PROS", &self.player_data);

        w.tag_ref(b"REAS", &self.context);
    }
}
