#[allow(deprecated)]
use solana_sdk::{
	signature::{Keypair, Signer},
    pubkey::Pubkey,
};

mod common;

#[test]
fn success_multiple_claims_flow() {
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
    let state = common::get_throne_state(&svm, &throne_pda);
    assert_eq!(state.monarch_present, false);

    let alice = Keypair::new();
    let bob = Keypair::new();
    let charlie = Keypair::new();

    svm.airdrop(&alice.pubkey(), 10_000_000).unwrap();
    svm.airdrop(&bob.pubkey(), 10_000_000).unwrap();
    svm.airdrop(&charlie.pubkey(), 10_000_000).unwrap();

    let tx = common::try_claim_throne(&mut svm, &program_id, &alice, &throne_pda, &Pubkey::default(), &throne_treasury.pubkey(), "Alice");
    assert_tx_success!(svm, tx);
    let state = common::get_throne_state(&svm, &throne_pda);
    assert_eq!(state.monarch_present, true);
    assert_eq!(state.monarch, alice.pubkey());

    let tx = common::try_claim_throne(&mut svm, &program_id, &bob, &throne_pda, &alice.pubkey(), &throne_treasury.pubkey(), "Bob");
    assert_tx_success!(svm, tx);
    let state = common::get_throne_state(&svm, &throne_pda);
    assert_eq!(state.monarch, bob.pubkey());

    let tx = common::try_claim_throne(&mut svm, &program_id, &charlie, &throne_pda, &bob.pubkey(), &throne_treasury.pubkey(), "Charlie");
    assert_tx_success!(svm, tx);
    let state = common::get_throne_state(&svm, &throne_pda);
    assert_eq!(state.monarch, charlie.pubkey());
}
