use rand::prelude::*;
use solana_sdk::{
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    sysvar::clock::Clock,
};

mod common;

#[test]
fn fuzz_claims_with_time_passing() {
    let (mut svm, deployer, program_id) = common::deploy_program();
    let throne_treasury_pubkey = Keypair::new().pubkey();

    let (tx, throne_pda) = common::init_throne(
        &mut svm,
        &program_id,
        &deployer,
        &throne_treasury_pubkey,
        0,
    );
    assert_tx_success!(svm, tx);
    let throne_state = common::get_throne_state(&svm, &throne_pda);

    let mut rng = rand::rng();
    let claimants: Vec<Keypair> = (0..10).map(|_| Keypair::new()).collect();
    for c in &claimants {
        svm.airdrop(&c.pubkey(),
            throne_state.starting_price_lamports * (throne_state.price_adjust_percent * 10)).unwrap();
    }

    let mut prev_owner = Pubkey::default();
    let max_time_travel = throne_state.curse_duration_secs * 130 / 100;

    // Each round: random claimant tries to claim
    for round in 0..10 {
        // Randomly advance time 
        let mut clock = svm.get_sysvar::<Clock>();
        clock.unix_timestamp += rng.random_range(0..=max_time_travel);
        svm.set_sysvar::<Clock>(&clock);

        let claimant = &claimants[round];
        let name = format!("user_{}", round);

        let tx = common::try_claim_throne(&mut svm, &program_id, &claimant, &throne_pda, &prev_owner, &throne_treasury_pubkey, &name);
        assert_tx_success!(svm, tx);

        let state = common::get_throne_state(&svm, &throne_pda);
        assert_eq!(state.monarch, claimant.pubkey());

        prev_owner = claimant.pubkey();
    }
}
