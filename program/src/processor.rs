use crate::{
    instructions::ThroneIx,
    state,
    state::ThroneState,
};
use borsh::{BorshSerialize, BorshDeserialize};
#[allow(deprecated)]
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    msg,
    program::{invoke, invoke_signed},
    program_error::ProgramError,
    pubkey::Pubkey,
    sysvar::{rent::Rent, Sysvar},
    system_instruction,
};

pub fn process_initialize_throne(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    seed_id: u8,
    starting_price_lamports: u64,
    commission_bps: u16,
) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();
    let creator = next_account_info(accounts_iter)?;
    let throne_pda = next_account_info(accounts_iter)?;
    let global_treasury = next_account_info(accounts_iter)?;
    let treasury = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;

    let (pda_key, bump) = find_throne_pda(program_id, creator.key, seed_id);
    if throne_pda.key != &pda_key {
        return Err(ProgramError::InvalidSeeds);
    }

    if throne_pda.lamports() > 0 {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    if creator.lamports() < state::THRONE_CREATION_FEE_LAMPORTS {
        return Err(ProgramError::InsufficientFunds);
    }

    // Transfer creation fee from creator -> global treasury
    invoke(
        &system_instruction::transfer(creator.key, global_treasury.key, state::THRONE_CREATION_FEE_LAMPORTS),
        &[creator.clone(), global_treasury.clone()],
    )?;

    // Allocate throne PDA
    let throne = ThroneState::new(
        bump,
        starting_price_lamports,
        commission_bps,
        *creator.key,
        seed_id,
        *treasury.key
    );
    let rent = Rent::get()?; // load the sysvar directly from the runtime.
    let throne_data_len = borsh::to_vec(&throne)?.len();
    let lamports_required = rent.minimum_balance(throne_data_len);
    invoke_signed(
        &system_instruction::create_account(
            creator.key,
            throne_pda.key,
            lamports_required,
            throne_data_len.try_into().unwrap(),
            program_id,
        ),
        &[creator.clone(), throne_pda.clone(), system_program.clone()],
        &[&[state::THRONE_STATE_SEED, creator.key.as_ref(), &seed_id.to_le_bytes(), &[bump]]],
    )?;

    // Write to PDA account data
    throne.serialize(&mut &mut throne_pda.data.borrow_mut()[..])?;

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

pub fn find_throne_pda(program_id: &Pubkey, creator: &Pubkey, seed_id: u8) -> (Pubkey, u8) {
    let seeds = &[state::THRONE_STATE_SEED, creator.as_ref(), &seed_id.to_le_bytes()];
    Pubkey::find_program_address(seeds, program_id)
}

pub fn process(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    data: &[u8],
) -> ProgramResult {
    // FIXME: if decode fails, the runtime will see a generic Borsh error?
    let ix = ThroneIx::try_from_slice(data)?;
    match ix {
        ThroneIx::InitializeThrone { seed_id, starting_price_lamports, commission_bps } => {
            msg!("Instruction: InitializeThrone");
            process_initialize_throne(program_id, accounts, seed_id, starting_price_lamports, commission_bps)
        }
        ThroneIx::ClaimThrone { name } => {
            msg!("Instruction: ClaimThrone");
            process_claim_throne(program_id, accounts, name)
        }
    }
}
