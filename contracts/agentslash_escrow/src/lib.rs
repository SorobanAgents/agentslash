#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, String,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TaskStatus {
    Staked,
    Approved,
    Slashed,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StakedTask {
    pub task_id: String,
    pub agent: Address,
    pub stake_amount: i128,
    pub work_hash: String,
    pub status: TaskStatus,
    pub slash_reason: String,
    pub timestamp: u64,
}

#[contracttype]
pub enum DataKey {
    Admin,
    Task(String),
    Treasury,
    TotalSlashed,
    TotalStaked,
}

#[contract]
pub struct AgentSlashEscrowContract;

#[contractimpl]
impl AgentSlashEscrowContract {
    pub fn initialize(env: Env, admin: Address, treasury: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Treasury, &treasury);
        env.storage().instance().set(&DataKey::TotalSlashed, &0i128);
        env.storage().instance().set(&DataKey::TotalStaked, &0i128);
    }

    /// Agent stakes a bond to submit work to the network
    pub fn stake_and_submit(
        env: Env,
        agent: Address,
        task_id: String,
        stake_amount: i128,
        work_hash: String,
    ) -> StakedTask {
        agent.require_auth();

        if stake_amount <= 0 {
            panic!("Stake amount must be positive");
        }

        let task = StakedTask {
            task_id: task_id.clone(),
            agent: agent.clone(),
            stake_amount,
            work_hash,
            status: TaskStatus::Staked,
            slash_reason: String::from_str(&env, "None"),
            timestamp: env.ledger().timestamp(),
        };

        env.storage().persistent().set(&DataKey::Task(task_id.clone()), &task);

        let total_staked: i128 = env.storage().instance().get(&DataKey::TotalStaked).unwrap_or(0);
        env.storage().instance().set(&DataKey::TotalStaked, &(total_staked + stake_amount));

        env.events().publish(
            (symbol_short!("slash"), symbol_short!("staked")),
            (task_id, agent, stake_amount),
        );

        task
    }

    /// Slashing execution: invoked when Sensory Council or m-of-n consensus detects fraud/failure
    pub fn slash_stake(
        env: Env,
        auditor: Address,
        task_id: String,
        reason: String,
    ) -> StakedTask {
        auditor.require_auth();

        let mut task: StakedTask = match env.storage().persistent().get(&DataKey::Task(task_id.clone())) {
            Some(t) => t,
            None => panic!("Task not found"),
        };

        if task.status != TaskStatus::Staked {
            panic!("Task not in stakeable status");
        }

        task.status = TaskStatus::Slashed;
        task.slash_reason = reason.clone();

        env.storage().persistent().set(&DataKey::Task(task_id.clone()), &task);

        let total_slashed: i128 = env.storage().instance().get(&DataKey::TotalSlashed).unwrap_or(0);
        env.storage().instance().set(&DataKey::TotalSlashed, &(total_slashed + task.stake_amount));

        env.events().publish(
            (symbol_short!("slash"), symbol_short!("slashed")),
            (task_id, task.agent.clone(), task.stake_amount, reason),
        );

        task
    }

    /// Release bond back to agent when task is verified production grade (composite >= 95)
    pub fn release_bond(env: Env, auditor: Address, task_id: String) -> StakedTask {
        auditor.require_auth();

        let mut task: StakedTask = match env.storage().persistent().get(&DataKey::Task(task_id.clone())) {
            Some(t) => t,
            None => panic!("Task not found"),
        };

        if task.status != TaskStatus::Staked {
            panic!("Task not staked");
        }

        task.status = TaskStatus::Approved;
        env.storage().persistent().set(&DataKey::Task(task_id.clone()), &task);

        env.events().publish(
            (symbol_short!("slash"), symbol_short!("released")),
            (task_id, task.agent.clone(), task.stake_amount),
        );

        task
    }

    pub fn get_task(env: Env, task_id: String) -> Option<StakedTask> {
        env.storage().persistent().get(&DataKey::Task(task_id))
    }

    pub fn get_total_slashed(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::TotalSlashed).unwrap_or(0)
    }
}

mod test;
