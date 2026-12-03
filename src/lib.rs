//! The network around an emulated chip, for the SoC and board emulators on rax: a router
//! ([`nat::Router`]) that takes the chip's Ethernet frames and gives it DHCP, DNS and NAT to the
//! host's sockets, with what it shares with other clients of the chip ([`tcp`]) and the Ethernet
//! frames themselves ([`ethernet`]).
//!
//! Time is counted in ticks of [`TICK_HZ`].

pub mod ethernet;
pub mod nat;
pub mod tcp;

/// The router's ticks a second: 2.4 GHz.
pub const TICK_HZ: u64 = 2_400_000_000;
