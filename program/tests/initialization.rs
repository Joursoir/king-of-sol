#[allow(deprecated)]
use solana_sdk::{
    signature::{Keypair, Signer},
    transaction::TransactionError,
    instruction::InstructionError,
};

#[allow(dead_code)]
mod common;

#[test]
fn fail_second_initialization() {
    let (mut svm, deployer, program_id) = common::deploy_program();
    let throne_treasury = Keypair::new();

    let seed_id: u8 = 100;

    let (tx, _) = common::init_throne(
        &mut svm,
        &program_id,
        &deployer,
        &throne_treasury.pubkey(),
        seed_id,
    );
    assert_tx_success!(svm, tx);

    let (tx, _) = common::init_throne(
        &mut svm,
        &program_id,
        &deployer,
        &throne_treasury.pubkey(),
        seed_id,
    );
    assert_tx_failure!(svm, tx, TransactionError::InstructionError(0, InstructionError::AccountAlreadyInitialized));
}

// TODO: write tests to check params
