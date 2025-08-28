use borsh::{BorshDeserialize, BorshSerialize};

/// Instructions supported by the King of Solana program.
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub enum ThroneIx {
    /// Create and initialize the throne PDA.
    /// Accounts (5): [signer] owner, [writable] throne_pda, [writable] global treasury, [writable] throne treasury, system_program
    InitializeThrone {
        seed_id: u8,
        starting_price_lamports: u64,
        commission_bps: u16,
        curse_duration_secs: i64,
        price_adjust_percent: u64,
    },
    /// Claim the throne, name only printed in logs.
    /// Accounts (4): [signer] claimant, [writable] throne_pda, [writable] prev_monarch, [writable] treasury
    ClaimThrone {
        name: String,
    },
}
