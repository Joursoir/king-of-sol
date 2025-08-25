use crate::{
    instructions::ThroneIx,
};
use borsh::BorshDeserialize;
use solana_program::{account_info::AccountInfo, entrypoint::ProgramResult, msg, pubkey::Pubkey};

pub fn process_initialize_throne(
    _program_id: &Pubkey,
    _accounts: &[AccountInfo],
    starting_price_lamports: u64,
    commission_bps: u16,
) -> ProgramResult {
    msg!("Initialize(stub): starting_price={} lamports, commission_bps={}",
        starting_price_lamports,
        commission_bps
    );
    Ok(())
}

pub fn process_claim_throne(
    _program_id: &Pubkey,
    _accounts: &[AccountInfo],
     name: String,
) -> ProgramResult {
    msg!("InitializeThrone(stub): name={}", name);
    Ok(())
}

pub fn process(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    data: &[u8],
) -> ProgramResult {
    // FIXME: if decode fails, the runtime will see a generic Borsh error?
    let ix = ThroneIx::try_from_slice(data)?;
    match ix {
        ThroneIx::InitializeThrone { starting_price_lamports, commission_bps } => {
            msg!("Instruction: InitializeThrone");
            process_initialize_throne(program_id, accounts, starting_price_lamports, commission_bps)
        }
        ThroneIx::ClaimThrone { name } => {
            msg!("Instruction: ClaimThrone");
            process_claim_throne(program_id, accounts, name)
        }
    }
}
