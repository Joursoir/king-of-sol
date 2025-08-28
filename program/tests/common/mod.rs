use king_of_the_sol::{
    instructions::*,
    processor::find_throne_pda,
    state,
    state::ThroneState,
};
use solana_sdk::{
    message::Message,
    signature::{Keypair, Signer},
    transaction::Transaction,
    pubkey::Pubkey,
};
use litesvm::LiteSVM;
use borsh::BorshDeserialize;

#[macro_export]
macro_rules! assert_tx_success {
    ($svm:expr, $tx:expr) => {{
        let result = $svm.send_transaction($tx);
        match result {
            Ok(_) => { /* good */ }
            Err(err) => {
                panic!("Expected success, but failed: {:#?}", err);
            }
        }
    }};
}

#[macro_export]
macro_rules! assert_tx_failure {
    ($svm:expr, $tx:expr, $expected:expr) => {{
        let result = $svm.send_transaction($tx);
        match result {
            Ok(meta) => {
                panic!("Expected failure, but succeeded: {:#?}", meta);
            }
            Err(failed_meta) => {
                assert_eq!(failed_meta.err, $expected);
            }
        }
    }};
}

pub fn deploy_program() -> (LiteSVM, Keypair, Pubkey) {
    let mut svm = LiteSVM::new();

    let deployer = Keypair::new();
    svm.airdrop(&deployer.pubkey(), 1_000_000_000).expect("Failed to airdrop");

    let program_keypair = Keypair::new();
    let program_id = program_keypair.pubkey();
    svm.add_program_from_file(program_id, "target/deploy/king_of_the_sol.so").unwrap();

    (svm, deployer, program_id)
}

pub fn init_throne(
    svm: &LiteSVM,
    program_id: &Pubkey,
    creator: &Keypair,
    throne_treasury: &Pubkey,
    seed_id: u8,
) -> (Transaction, Pubkey) {
    let (throne_pda, _) = find_throne_pda(program_id, &creator.pubkey(), seed_id);

    let ix = initialize_throne(
        program_id,
        &creator.pubkey(),
        &throne_pda,
        &Keypair::new().pubkey(), //&global_treasury.pubkey(),
        throne_treasury,
        seed_id,
        state::THRONE_DEFAULT_STARTING_PRICE,
        state::THRONE_DEFAULT_COMMISSION_BPS,
        state::THRONE_DEFAULT_CURSE_DURATION,
        state::THRONE_DEFAULT_PRICE_ADJUST_PERCENT,
    ).unwrap();

    let tx = Transaction::new(
        &[&creator],
        Message::new(&[ix], Some(&creator.pubkey())),
        svm.latest_blockhash()
    );

    (tx, throne_pda)
}

pub fn try_claim_throne(
    svm: &LiteSVM,
    program_id: &Pubkey,
    claimant: &Keypair,
    throne_pda: &Pubkey,
    prev_owner: &Pubkey,
    throne_treasury: &Pubkey,
    name: &str,
) -> Transaction {
    let ix = claim_throne(
        program_id,
        &claimant.pubkey(),
        throne_pda,
        prev_owner,
        throne_treasury,
        name.to_string()
    ).unwrap();

    let tx = Transaction::new(
        &[claimant],
        Message::new(&[ix], Some(&claimant.pubkey())),
        svm.latest_blockhash(),
    );

    tx
}

pub fn get_throne_state(svm: &LiteSVM, throne_pda: &Pubkey) -> ThroneState {
    let account = svm.get_account(throne_pda).expect("Throne PDA not found");
    ThroneState::try_from_slice(&account.data).expect("Invalid ThroneState")
}
