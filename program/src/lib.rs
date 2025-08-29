//! Throne — a minimal, extensible Solana programUST implementing a "King of the Ether"-style game.
#![allow(unexpected_cfgs)] // to suppress warning

pub mod error;
pub mod instructions;
pub mod processor;
pub mod state;

#[cfg(not(feature = "no-entrypoint"))]
mod entrypoint;
