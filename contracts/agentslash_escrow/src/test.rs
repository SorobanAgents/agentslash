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

fn setup_slash_env(
    env: &Env,
) -> (
    Address,
    Address,
    Address,
    Address,
    AgentSlashEscrowContractClient<'_>,
) {
    env.mock_all_auths();
    let admin = Address::generate(env);
    let treasury = Address::generate(env);
    let agent = Address::generate(env);

    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    StellarAssetClient::new(env, &sac.address()).mint(&agent, &100_000_000);

    let contract_id = env.register(AgentSlashEscrowContract, ());
    let client = AgentSlashEscrowContractClient::new(env, &contract_id);
    client.initialize(&admin, &sac.address(), &treasury);

    (admin, treasury, agent, sac.address(), client)
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn test_double_initialize_panics_already_initialized() {
    let env = Env::default();
    let (admin, treasury, _agent, sac_addr, client) = setup_slash_env(&env);
    client.initialize(&admin, &sac_addr, &treasury);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_stake_before_initialize_panics_not_initialized() {
    let env = Env::default();
    env.mock_all_auths();
    let agent = Address::generate(&env);
    let contract_id = env.register(AgentSlashEscrowContract, ());
    let client = AgentSlashEscrowContractClient::new(&env, &contract_id);
    client.stake_and_submit(
        &agent,
        &String::from_str(&env, "uninit-task"),
        &10_000_000,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_zero_stake_amount_panics_invalid_amount() {
    let env = Env::default();
    let (_admin, _treasury, agent, _sac, client) = setup_slash_env(&env);
    client.stake_and_submit(
        &agent,
        &String::from_str(&env, "zero-amt"),
        &0,
        &BytesN::from_array(&env, &[1u8; 32]),
    );
}

#[test]
#[should_panic(expected = "Error(Contract, #4)")]
fn test_zero_work_hash_panics() {
    let env = Env::default();
    let (_admin, _treasury, agent, _sac, client) = setup_slash_env(&env);
    client.stake_and_submit(
        &agent,
        &String::from_str(&env, "zero-hash"),
        &10_000_000,
        &BytesN::from_array(&env, &[0u8; 32]),
    );
}

#[test]
#[should_panic(expected = "Error(Contract, #5)")]
fn test_slash_nonexistent_task_panics_task_not_found() {
    let env = Env::default();
    let (admin, _treasury, _agent, _sac, client) = setup_slash_env(&env);
    client.slash_stake(
        &admin,
        &String::from_str(&env, "missing-task"),
        &String::from_str(&env, "missing"),
    );
}

#[test]
#[should_panic(expected = "Error(Contract, #6)")]
fn test_slash_already_approved_task_panics_task_already_settled() {
    let env = Env::default();
    let (admin, _treasury, agent, _sac, client) = setup_slash_env(&env);
    let tid = String::from_str(&env, "settled-task");
    client.stake_and_submit(&agent, &tid, &10_000_000, &BytesN::from_array(&env, &[3u8; 32]));
    client.release_bond(&admin, &tid);
    client.slash_stake(&admin, &tid, &String::from_str(&env, "late-slash"));
}

#[test]
#[should_panic(expected = "Error(Contract, #6)")]
fn test_release_already_slashed_task_panics_task_already_settled() {
    let env = Env::default();
    let (admin, _treasury, agent, _sac, client) = setup_slash_env(&env);
    let tid = String::from_str(&env, "slashed-task");
    client.stake_and_submit(&agent, &tid, &10_000_000, &BytesN::from_array(&env, &[4u8; 32]));
    client.slash_stake(&admin, &tid, &String::from_str(&env, "fraud"));
    client.release_bond(&admin, &tid);
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")]
fn test_duplicate_task_id_panics_task_already_exists() {
    let env = Env::default();
    let (_admin, _treasury, agent, _sac, client) = setup_slash_env(&env);
    let tid = String::from_str(&env, "dup-task");
    client.stake_and_submit(&agent, &tid, &10_000_000, &BytesN::from_array(&env, &[5u8; 32]));
    client.stake_and_submit(&agent, &tid, &10_000_000, &BytesN::from_array(&env, &[6u8; 32]));
}

#[test]
#[should_panic(expected = "Error(Contract, #8)")]
fn test_unauthorized_auditor_slash_panics() {
    let env = Env::default();
    let (_admin, _treasury, agent, _sac, client) = setup_slash_env(&env);
    let rogue = Address::generate(&env);
    let tid = String::from_str(&env, "unauth-slash");
    client.stake_and_submit(&agent, &tid, &10_000_000, &BytesN::from_array(&env, &[7u8; 32]));
    client.slash_stake(&rogue, &tid, &String::from_str(&env, "rogue"));
}

#[test]
#[should_panic(expected = "Error(Contract, #8)")]
fn test_unauthorized_auditor_release_panics() {
    let env = Env::default();
    let (_admin, _treasury, agent, _sac, client) = setup_slash_env(&env);
    let rogue = Address::generate(&env);
    let tid = String::from_str(&env, "unauth-release");
    client.stake_and_submit(&agent, &tid, &10_000_000, &BytesN::from_array(&env, &[8u8; 32]));
    client.release_bond(&rogue, &tid);
}
