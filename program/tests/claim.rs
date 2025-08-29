use king_of_the_sol::error::ThroneError;
#[allow(deprecated)]
use solana_sdk::{
    signature::{Keypair, Signer},
    pubkey::Pubkey,
    transaction::TransactionError,
    instruction::InstructionError,
};

mod common;

#[test]
fn fail_claim_with_insufficient_funds() {
    let (mut svm, deployer, program_id) = common::deploy_program();
    let throne_treasury = Keypair::new();

    let (tx, throne_pda) = common::init_throne(
        &mut svm,
        &program_id,
        &deployer,
        &throne_treasury.pubkey(),
        0,
    );
    assert_tx_success!(svm, tx);
    let state_before_claim = common::get_throne_state(&svm, &throne_pda);

    let alice = Keypair::new();
    svm.airdrop(&alice.pubkey(), state_before_claim.current_price_lamports - 1).unwrap();
    let tx = common::try_claim_throne(&mut svm, &program_id, &alice, &throne_pda, &Pubkey::default(), &throne_treasury.pubkey(), "Alice");
    assert_tx_failure!(svm, tx, TransactionError::InstructionError(0, InstructionError::InsufficientFunds));

    let state_after_claim = common::get_throne_state(&svm, &throne_pda);
    assert_eq!(state_before_claim, state_after_claim);
}

#[test]
fn fail_creator_claim_throne() {
    let (mut svm, deployer, program_id) = common::deploy_program();
    let throne_treasury = Keypair::new();

    let (tx, throne_pda) = common::init_throne(
        &mut svm,
        &program_id,
        &deployer,
        &throne_treasury.pubkey(),
        0,
    );
    assert_tx_success!(svm, tx);

    svm.airdrop(&deployer.pubkey(), 10_000_000).unwrap();
    let tx = common::try_claim_throne(&mut svm, &program_id, &deployer, &throne_pda, &Pubkey::default(), &throne_treasury.pubkey(), "Deployer");
    assert_tx_failure!(svm, tx, TransactionError::InstructionError(0, ThroneError::CreatorCannotClaim.into()));
}

#[test]
fn fail_claim_throne_twice() {
    // The same person cannot claim throne
    let (mut svm, deployer, program_id) = common::deploy_program();
    let throne_treasury = Keypair::new();

    let (tx, throne_pda) = common::init_throne(
        &mut svm,
        &program_id,
        &deployer,
        &throne_treasury.pubkey(),
        0,
    );
    assert_tx_success!(svm, tx);

    let alice = Keypair::new();
    svm.airdrop(&alice.pubkey(), 50_000_000).unwrap();
    let tx = common::try_claim_throne(&mut svm, &program_id, &alice, &throne_pda, &Pubkey::default(), &throne_treasury.pubkey(), "Alice");
    assert_tx_success!(svm, tx);

    let tx = common::try_claim_throne(&mut svm, &program_id, &alice, &throne_pda, &alice.pubkey(), &throne_treasury.pubkey(), "Alice2");
    assert_tx_failure!(svm, tx, TransactionError::InstructionError(0, ThroneError::ClaimerAlreadyMonarch.into()));
}
