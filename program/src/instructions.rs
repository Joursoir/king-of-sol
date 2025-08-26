use borsh::{BorshDeserialize, BorshSerialize};

/// Instructions supported by the King of Solana program.
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub enum ThroneIx {
    /// Create and initialize the throne PDA.
    /// Accounts (5): [signer] owner, [writable] throne_pda, [writable] global treasury, throne treasury, system_program
    InitializeThrone {
        seed_id: u8,
        starting_price_lamports: u64,
        commission_bps: u16,
    },
    ClaimThrone {
        name: String,
    },
}
