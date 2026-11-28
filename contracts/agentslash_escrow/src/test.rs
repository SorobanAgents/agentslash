#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

#[test]
fn test_agentslash_escrow_lifecycle() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(AgentSlashEscrowContract, ());
    let client = AgentSlashEscrowContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let treasury = Address::generate(&env);
    client.initialize(&admin, &treasury);

    let malicious_agent = Address::generate(&env);
    let auditor = Address::generate(&env);

    let task_id = String::from_str(&env, "task_ai_audit_9918");
    let work_hash = String::from_str(&env, "bafkreifakehash0001928");

    // 1. Agent stakes 50 XLM (500,000,000 stroops)
    let stake = 500_000_000i128;
    let staked_task = client.stake_and_submit(&malicious_agent, &task_id, &stake, &work_hash);
    assert_eq!(staked_task.status, TaskStatus::Staked);
    assert_eq!(staked_task.stake_amount, stake);

    // 2. Sensory Council detects dead button and slashes the bond
    let reason = String::from_str(&env, "AgentLens detected 3 dead buttons on mobile viewport");
    let slashed_task = client.slash_stake(&auditor, &task_id, &reason);
    assert_eq!(slashed_task.status, TaskStatus::Slashed);
    assert_eq!(slashed_task.slash_reason, reason);

    assert_eq!(client.get_total_slashed(), stake);
}
