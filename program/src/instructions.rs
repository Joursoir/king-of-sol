use borsh::{BorshDeserialize, BorshSerialize};
#[allow(deprecated)]
use solana_program::{
    instruction::{AccountMeta, Instruction},
    system_program,
    program_error::ProgramError,
    pubkey::Pubkey,
};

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
    /// Accounts (5): [signer] claimant, [writable] throne_pda, [writable] prev_monarch, [writable] treasury, system_program
    ClaimThrone {
        name: String,
    },
}

pub fn initialize_throne(
    throne_program_id: &Pubkey,
    deployer: &Pubkey,
    throne_pda: &Pubkey,
    global_treasury: &Pubkey,
    throne_treasury: &Pubkey,
    seed_id: u8,
    starting_price_lamports: u64,
    commission_bps: u16,
    curse_duration_secs: i64,
    price_adjust_percent: u64,
) -> Result<Instruction, ProgramError> {
    Ok(Instruction::new_with_bytes(
        *throne_program_id,
        &borsh::to_vec(&ThroneIx::InitializeThrone {
            seed_id, starting_price_lamports, commission_bps, curse_duration_secs, price_adjust_percent
        }).unwrap(),
        vec![
            // Account 1: Creator account (signer, writable)
            AccountMeta::new(*deployer, true),
            // Account 2: Throne PDA (not signer, writable)
            AccountMeta::new(*throne_pda, false),
            // Account 3: Global Treasury (not signer, writable)
            AccountMeta::new(*global_treasury, false),
            // Account 4: Throne Treasury (not signer, writable)
            AccountMeta::new(*throne_treasury, false),
            // Account 5: System Program (not signer, not writable)
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    ))
}

pub fn claim_throne(
    throne_program_id: &Pubkey,
    claimant: &Pubkey,
    throne_pda: &Pubkey,
    prev_owner: &Pubkey,
    throne_treasury: &Pubkey,
    name: String,
) -> Result<Instruction, ProgramError> {
    Ok(Instruction::new_with_bytes(
        *throne_program_id,
        &borsh::to_vec(&ThroneIx::ClaimThrone {
            name
        }).unwrap(),
        vec![
            // Account 1: Creator account (signer, writable)
            AccountMeta::new(*claimant, true),
            // Account 2: Throne PDA (not signer, writable)
            AccountMeta::new(*throne_pda, false),
            // Account 3: Prev owner (not signer, writable)
            AccountMeta::new(*prev_owner, false),
            // Account 4: Throne Treasury (not signer, writable)
            AccountMeta::new(*throne_treasury, false),
            // Account 5: System Program (not signer, not writable)
            AccountMeta::new_readonly(system_program::id(), false),
        ],
    ))
}
