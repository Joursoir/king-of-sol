use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    pubkey::Pubkey,
};

/// Program version for migrations.
pub const VERSION: u8 = 1;

pub const THRONE_DEFAULT_STARTING_PRICE: u64 = 5_000_000;
pub const THRONE_MAXIMUM_CLAIM_PRICE: u64 = 10_915_233_179_000_000_000;

pub const THRONE_DEFAULT_COMMISSION_BPS: u16 = 20; // 2%
pub const THRONE_BPS_DENOMINATOR: u16 = 1000;

pub const THRONE_MINIMUM_CURSE_DURATION: i64 = 1 * 24 * 60 * 60; // 1 days
pub const THRONE_DEFAULT_CURSE_DURATION: i64 = 14 * 24 * 60 * 60; // 14 days
pub const THRONE_MAXIMUM_CURSE_DURATION: i64 = 90 * 24 * 60 * 60; // 90 days

pub const THRONE_MINIMUM_PRICE_ADJUST_PERCENT: u64 = 1;
pub const THRONE_DEFAULT_PRICE_ADJUST_PERCENT: u64 = 30; // 30% = 1.3x
pub const THRONE_MAXIMUM_PRICE_ADJUST_PERCENT: u64 = 99;

/// Fee (in lamports) to create a new throne instance
pub const THRONE_CREATION_FEE_LAMPORTS: u64 = 100_000_000; // 0.10 SOL

/// PDA seed prefix to derive the Throne account.
pub const THRONE_STATE_SEED: &[u8] = b"throne";

#[derive(BorshSerialize, BorshDeserialize, PartialEq, Debug)]
pub struct ThroneState {
    /// Version tag
    pub version: u8,
    /// PDA bump for integrity checks
    pub bump: u8,

    /// Starting price in lamports (e.g. 5_000_000)
    pub starting_price_lamports: u64,
    /// Current claim price in lamports
    pub current_price_lamports: u64,
    /// Commission basis points (e.g. 20 = 2%)
    pub commission_bps: u16,
    /// Duration of the curse in seconds
    pub curse_duration_secs: i64,
    /// Price adjustment percentage
    pub price_adjust_percent: u64,

    /// Original authority for throne
    pub creator: Pubkey,
    /// Extention value to have multi-throne design
    pub seed_id: u8,
    /// Treasury that receives commission (and full empty-claim funds)
    pub treasury: Pubkey,

    /// Indicates if a monarch is currently present
    pub monarch_present: bool,
    /// Current monarch (valid only if `monarch_present` is true)
    pub monarch: Pubkey,
    /// Unix timestamp when current reign started (0 if empty)
    pub reign_started_ts: i64,
}

impl Default for ThroneState {
    fn default() -> Self {
        Self {
            version: VERSION,
            bump: 0,
            starting_price_lamports: THRONE_DEFAULT_STARTING_PRICE,
            current_price_lamports: THRONE_DEFAULT_STARTING_PRICE,
            commission_bps: THRONE_DEFAULT_COMMISSION_BPS,
            curse_duration_secs: THRONE_DEFAULT_CURSE_DURATION,
            price_adjust_percent: THRONE_DEFAULT_PRICE_ADJUST_PERCENT,
            creator: Pubkey::default(),
            seed_id: 0,
            treasury: Pubkey::default(),
            monarch_present: false,
            monarch: Pubkey::default(),
            reign_started_ts: 0,
        }
    }
}

impl ThroneState {
    pub fn new(
            bump: u8,
            starting_price_lamports: u64,
            commission_bps: u16,
            curse_duration_secs: i64,
            price_adjust_percent: u64,
            creator: Pubkey,
            seed_id: u8,
            treasury: Pubkey
        ) -> Self {
            Self {
                bump,
                starting_price_lamports,
                current_price_lamports: starting_price_lamports,
                commission_bps,
                curse_duration_secs,
                price_adjust_percent,
                creator,
                seed_id,
                treasury,
                ..Self::default()
            }
    }
}
