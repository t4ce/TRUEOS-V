//! Core lifecycle recovery policy types (runtime-agnostic, `#![no_std]`).

use core::{net::{IpAddr, SocketAddr}, time::Duration};

pub const DEFAULT_INCREMENT_ATTEMPTS: u16 = 32;
pub const DEFAULT_RETRY_DELAY: Duration = Duration::from_millis(250);
pub const DEFAULT_LEASE_PROBE_INTERVAL: Duration = Duration::from_millis(500);

/// How a resumed or replicated server reacquires its listening port.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortPolicy {
    /// Keep retrying one externally stable address.
    Fixed(SocketAddr),
    /// Prefer one address and step upward when another instance owns it.
    Increment {
        preferred: SocketAddr,
        attempts: u16,
    },
    /// Ask TRUEOS for any unused port on the selected interface.
    Ephemeral(IpAddr),
}

impl PortPolicy {
    #[must_use]
    pub const fn fixed(address: SocketAddr) -> Self {
        Self::Fixed(address)
    }

    #[must_use]
    pub const fn incrementing(preferred: SocketAddr) -> Self {
        Self::Increment {
            preferred,
            attempts: DEFAULT_INCREMENT_ATTEMPTS,
        }
    }

    #[must_use]
    pub const fn incrementing_with(preferred: SocketAddr, attempts: u16) -> Self {
        Self::Increment {
            preferred,
            attempts,
        }
    }

    #[must_use]
    pub const fn ephemeral(interface: IpAddr) -> Self {
        Self::Ephemeral(interface)
    }

    #[must_use]
    pub fn preferred(self) -> SocketAddr {
        match self {
            Self::Fixed(address)
            | Self::Increment {
                preferred: address, ..
            } => address,
            Self::Ephemeral(interface) => SocketAddr::new(interface, 0),
        }
    }
}

/// Tuning for a rebindable server boundary.
#[derive(Clone, Copy, Debug)]
pub struct ServerConfig {
    pub service: &'static str,
    pub ports: PortPolicy,
    pub retry_delay: Duration,
    pub lease_probe_interval: Duration,
}

impl ServerConfig {
    /// The default Blueprint server policy: prefer the declared port, then try
    /// the next 31 ports so a second instance can start without special code.
    #[must_use]
    pub const fn new(service: &'static str, preferred: SocketAddr) -> Self {
        Self {
            service,
            ports: PortPolicy::incrementing(preferred),
            retry_delay: DEFAULT_RETRY_DELAY,
            lease_probe_interval: DEFAULT_LEASE_PROBE_INTERVAL,
        }
    }

    #[must_use]
    pub const fn with_ports(mut self, ports: PortPolicy) -> Self {
        self.ports = ports;
        self
    }

    #[must_use]
    pub const fn with_retry_delay(mut self, retry_delay: Duration) -> Self {
        self.retry_delay = retry_delay;
        self
    }

    #[must_use]
    pub const fn with_lease_probe_interval(mut self, lease_probe_interval: Duration) -> Self {
        self.lease_probe_interval = lease_probe_interval;
        self
    }
}
