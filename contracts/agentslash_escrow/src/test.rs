#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::Address as _,
    token::StellarAssetClient,
    Env, String,
};

#[test]
fn test_agentslash_sac_release_and_slash_flows() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let treasury = Address::generate(&env);
    let good_agent = Address::generate(&env);
    let bad_agent = Address::generate(&env);

    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let sac_admin = StellarAssetClient::new(&env, &sac.address());
    let token_client = token::Client::new(&env, &sac.address());
    sac_admin.mint(&good_agent, &50_000_000);
    sac_admin.mint(&bad_agent, &50_000_000);

    let contract_id = env.register(AgentSlashEscrowContract, ());
    let client = AgentSlashEscrowContractClient::new(&env, &contract_id);
    client.initialize(&admin, &sac.address(), &treasury);

    let t1 = String::from_str(&env, "task-clean-01");
    client.stake_and_submit(&good_agent, &t1, &20_000_000, &BytesN::from_array(&env, &[1u8; 32]));
    assert_eq!(token_client.balance(&good_agent), 30_000_000);
    assert_eq!(token_client.balance(&contract_id), 20_000_000);

    let released = client.release_bond(&admin, &t1);
    assert_eq!(released.status, TaskStatus::Approved);
    assert_eq!(token_client.balance(&good_agent), 50_000_000);

    let t2 = String::from_str(&env, "task-fraud-02");
    client.stake_and_submit(&bad_agent, &t2, &25_000_000, &BytesN::from_array(&env, &[2u8; 32]));
    let slashed = client.slash_stake(
        &admin,
        &t2,
        &String::from_str(&env, "hallucinated-receipt"),
    );
    assert_eq!(slashed.status, TaskStatus::Slashed);
    assert_eq!(token_client.balance(&treasury), 25_000_000);
    assert_eq!(client.get_total_slashed(), 25_000_000);
}
