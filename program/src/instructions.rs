use borsh::{BorshDeserialize, BorshSerialize};

/// Instructions supported by the King of Solana program.
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub enum ThroneIx {
    InitializeThrone {
        starting_price_lamports: u64,
        commission_bps: u16,
    },
    ClaimThrone {
        name: String,
    },
}
