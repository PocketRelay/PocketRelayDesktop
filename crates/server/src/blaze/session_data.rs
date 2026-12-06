use std::{task::Context, time::Duration};

use parking_lot::RwLock;
use tokio::time::{Instant, Interval, MissedTickBehavior, interval_at};

/// Delay between each keep-alive check
pub const KEEP_ALIVE_DELAY: Duration = Duration::from_secs(15);

/// When this duration elapses between keep-alive checks for a connection
/// the connection is considered to be dead (4 missed keep-alive check intervals)
pub const KEEP_ALIVE_TIMEOUT: Duration = Duration::from_secs(KEEP_ALIVE_DELAY.as_secs() * 4);

#[derive(Debug, Default)]
pub struct SessionData {
    /// Extended session data, writable data
    ext: RwLock<SessionDataExt>,
}

#[derive(Debug)]
struct SessionDataExt {
    /// Keep-alive data for the session
    keep_alive: SessionDataKeepAlive,
}

impl SessionDataExt {
    fn new() -> Self {
        Self {
            keep_alive: SessionDataKeepAlive::new(),
        }
    }
}

impl Default for SessionDataExt {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
pub struct SessionDataKeepAlive {
    /// Last time a keep-alive message was received through the tunnel
    pub last_keep_alive: Instant,

    /// Time that has been granted as a grace period to allow the
    /// session to go without a keep-alive message for
    pub extended_grace: Duration,

    /// Interval for polling connection alive checks
    pub keep_alive_interval: Interval,
}

impl SessionDataKeepAlive {
    fn new() -> Self {
        let now = Instant::now();

        // Create the interval to track keep alive checking
        let keep_alive_start = now + KEEP_ALIVE_DELAY;
        let mut keep_alive_interval = interval_at(keep_alive_start, KEEP_ALIVE_DELAY);

        keep_alive_interval.set_missed_tick_behavior(MissedTickBehavior::Delay);

        Self {
            last_keep_alive: Instant::now(),
            extended_grace: Duration::from_secs(0),
            keep_alive_interval,
        }
    }
}

impl SessionData {
    /// Creates new session data
    pub fn new() -> Self {
        Self {
            ext: RwLock::new(SessionDataExt::new()),
        }
    }

    /// Polls the keep alive check to see if its ready and if the connection is dead
    pub fn poll_keep_alive_dead(&self, cx: &mut Context<'_>) -> bool {
        let keep_alive = &mut self.ext.write().keep_alive;

        // Not ready to perform a keep-alive check
        if !keep_alive.keep_alive_interval.poll_tick(cx).is_ready() {
            return false;
        }

        // Check the keep alive state
        let now = Instant::now();
        let last_alive = keep_alive
            .last_keep_alive
            // Get time since last keep alive message
            .duration_since(now)
            // Remove current grace period from the elapsed time
            .saturating_sub(keep_alive.extended_grace);

        // Connection to the client has timed out as no keep alive messages were
        // given by the client
        last_alive > KEEP_ALIVE_TIMEOUT
    }

    /// Sets the connection as alive
    pub fn set_alive(&self) {
        let keep_alive = &mut self.ext.write().keep_alive;

        // Clear existing grace period
        keep_alive.extended_grace = Duration::from_secs(0);

        // Mark current alive period
        keep_alive.last_keep_alive = Instant::now();
    }

    /// Grants a grace period duration where the client is allowed to not send any keep-alive
    /// messages and won't be timed-out for doing so
    pub fn set_keep_alive_grace(&self, grace: Duration) {
        let keep_alive = &mut self.ext.write().keep_alive;
        let now = Instant::now()
            .checked_add(grace)
            .expect("reached limit of time");

        // Delay next keep alive check
        keep_alive.keep_alive_interval.reset_at(now);

        // Apply grace period to next check
        keep_alive.extended_grace = grace;
    }
}
