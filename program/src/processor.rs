use crate::{
    error::ThroneError,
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
    sysvar::{rent::Rent, clock::Clock, Sysvar},
    system_instruction,
    system_program,
};

pub fn process_initialize_throne(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    seed_id: u8,
    starting_price_lamports: u64,
    commission_bps: u16,
    curse_duration_secs: i64,
    price_adjust_percent: u64,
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

    if *creator.owner != system_program::id() || *global_treasury.owner != system_program::id() || *treasury.owner != system_program::id(){
        return Err(ProgramError::InvalidAccountOwner);
    }

    if !throne_pda.data_is_empty() {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    if creator.lamports() < state::THRONE_CREATION_FEE_LAMPORTS {
        return Err(ProgramError::InsufficientFunds);
    }

    // Validate parameters
    if starting_price_lamports > state::THRONE_MAXIMUM_CLAIM_PRICE {
        return Err(ThroneError::InvalidStartingPrice.into());
    }

    if commission_bps > state::THRONE_BPS_DENOMINATOR {
        return Err(ThroneError::InvalidCommission.into());
    }

    if curse_duration_secs < state::THRONE_MINIMUM_CURSE_DURATION || curse_duration_secs > state::THRONE_MAXIMUM_CURSE_DURATION {
        return Err(ThroneError::InvalidCurseDuration.into());
    }

    if price_adjust_percent < state::THRONE_MINIMUM_PRICE_ADJUST_PERCENT || price_adjust_percent > state::THRONE_MAXIMUM_PRICE_ADJUST_PERCENT {
        return Err(ThroneError::InvalidPriceAdjustPercent.into());
    }

    // Transfer creation fee from creator -> global treasury
    invoke(
        &system_instruction::transfer(creator.key, global_treasury.key, state::THRONE_CREATION_FEE_LAMPORTS),
        &[creator.clone(), global_treasury.clone()],
    )?;

    // Transfer claim price -> throne treasury
    invoke(
        &system_instruction::transfer(creator.key, treasury.key, starting_price_lamports),
        &[creator.clone(), treasury.clone()],
    )?;

    // Allocate throne PDA
    let throne = ThroneState::new(
        bump,
        starting_price_lamports,
        commission_bps,
        curse_duration_secs,
        price_adjust_percent,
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
    throne
        .serialize(&mut &mut throne_pda.data.borrow_mut()[..])
        .map_err(|_| ProgramError::AccountDataTooSmall)?;

    Ok(())
}

pub fn process_claim_throne(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    name: String,
) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();
    let claimant = next_account_info(accounts_iter)?;
    let throne_pda = next_account_info(accounts_iter)?;
    let prev_monarch = next_account_info(accounts_iter)?;
    let throne_treasury = next_account_info(accounts_iter)?;
    let _ = next_account_info(accounts_iter)?;

    if !claimant.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let mut throne = ThroneState::try_from_slice(&throne_pda.data.borrow()).map_err(|_| ProgramError::InvalidAccountData)?;

    let expected_pda = Pubkey::create_program_address(
        &[state::THRONE_STATE_SEED, throne.creator.as_ref(), &throne.seed_id.to_le_bytes(), &[throne.bump]],
        program_id,
    )?;
    if expected_pda != *throne_pda.key {
        return Err(ProgramError::InvalidSeeds);
    }

    if *claimant.owner != system_program::id() {
        return Err(ProgramError::InvalidAccountOwner);
    }

    if throne.creator == *claimant.key {
        return Err(ThroneError::CreatorCannotClaim.into());
    }

    if throne.treasury != *throne_treasury.key {
        return Err(ProgramError::InvalidAccountData);
    }

    if throne.monarch_present {
        if throne.monarch != *prev_monarch.key {
            return Err(ProgramError::InvalidAccountData);
        }
        if throne.monarch == *claimant.key {
            return Err(ThroneError::ClaimerAlreadyMonarch.into());
        }
    }

    let now = Clock::get()?.unix_timestamp;
    let claim_price = get_current_claim_price(&throne, now);

    if claimant.lamports() < claim_price {
        return Err(ProgramError::InsufficientFunds);
    }

    let mut commission: u64 = claim_price;
    let mut compensation: u64 = 0;
    if is_monarch_living(&throne, now) {
        commission = (claim_price * throne.commission_bps as u64) / state::THRONE_BPS_DENOMINATOR as u64;
        compensation = claim_price - commission;
    }

    // Update state
    throne.current_price_lamports = claim_price;
    throne.monarch_present = true;
    throne.monarch = *claimant.key;
    throne.reign_started_ts = now;
    throne
        .serialize(&mut &mut throne_pda.data.borrow_mut()[..])
        .map_err(|_| ProgramError::AccountDataTooSmall)?;

    if commission != 0 {
        invoke(
            &system_instruction::transfer(claimant.key, throne_treasury.key, commission),
            &[claimant.clone(), throne_treasury.clone()],
        )?;
    }

    if compensation != 0 {
        invoke(
            // FIXME: or use `&throne.monarch` key?
            &system_instruction::transfer(claimant.key, prev_monarch.key, compensation),
            &[claimant.clone(), prev_monarch.clone()],
        )?;
    }

    msg!("New monarch: {} with name {}", claimant.key, name);
    Ok(())
}

pub fn find_throne_pda(program_id: &Pubkey, creator: &Pubkey, seed_id: u8) -> (Pubkey, u8) {
    let seeds = &[state::THRONE_STATE_SEED, creator.as_ref(), &seed_id.to_le_bytes()];
    Pubkey::find_program_address(seeds, program_id)
}

fn is_monarch_living(
    throne: &ThroneState,
    now: i64,
) -> bool {
    if !throne.monarch_present {
        return false;
    }

    if now < throne.reign_started_ts {
        // Should not be possible, but who knows...
        return true;
    }

    let elapsed_reign_duration_ts = now - throne.reign_started_ts;
    elapsed_reign_duration_ts <= throne.curse_duration_secs
}

fn get_current_claim_price(
    throne: &ThroneState,
    now: i64,
) -> u64 {
    if !is_monarch_living(throne, now) {
        return throne.starting_price_lamports
    }

    // TODO: should be careful about overflow there
    (throne.current_price_lamports * (100 + throne.price_adjust_percent)) / 100
}

pub fn process(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    data: &[u8],
) -> ProgramResult {
    let ix = ThroneIx::try_from_slice(data).map_err(|_| ProgramError::InvalidInstructionData)?;
    match ix {
        ThroneIx::InitializeThrone { seed_id, starting_price_lamports, commission_bps, curse_duration_secs, price_adjust_percent} => {
            msg!("Instruction: InitializeThrone");
            process_initialize_throne(program_id, accounts, seed_id, starting_price_lamports, commission_bps, curse_duration_secs, price_adjust_percent)
        }
        ThroneIx::ClaimThrone { name } => {
            msg!("Instruction: ClaimThrone");
            process_claim_throne(program_id, accounts, name)
        }
    }
}
