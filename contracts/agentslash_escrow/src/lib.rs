#![no_std]
use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, BytesN,
    Env, String,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum SlashError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InvalidAmount = 3,
    ZeroWorkHash = 4,
    TaskNotFound = 5,
    TaskAlreadySettled = 6,
    TaskAlreadyExists = 7,
    UnauthorizedAuditor = 8,
}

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
    pub work_hash: BytesN<32>,
    pub status: TaskStatus,
    pub slash_reason: String,
    pub timestamp: u64,
}

#[contracttype]
pub enum DataKey {
    Admin,
    Token,
    Treasury,
    Task(String),
    TotalSlashed,
    TotalStaked,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskBondEvent {
    pub task_id: String,
    pub agent: Address,
    pub stake_amount: i128,
    pub action: u32, // 1=staked, 2=released, 3=slashed
}

#[contract]
pub struct AgentSlashEscrowContract;

#[contractimpl]
impl AgentSlashEscrowContract {
    pub fn initialize(
        env: Env,
        admin: Address,
        token: Address,
        treasury: Address,
    ) -> Result<(), SlashError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(SlashError::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::Treasury, &treasury);
        env.storage().instance().set(&DataKey::TotalSlashed, &0i128);
        env.storage().instance().set(&DataKey::TotalStaked, &0i128);
        Ok(())
    }

    /// Locks real SAC agent stake into escrow alongside the SHA-256 work output commitment.
    pub fn stake_and_submit(
        env: Env,
        agent: Address,
        task_id: String,
        stake_amount: i128,
        work_hash: BytesN<32>,
    ) -> Result<StakedTask, SlashError> {
        agent.require_auth();
        let token_addr: Address = env
            .storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(SlashError::NotInitialized)?;
        if stake_amount <= 0 {
            return Err(SlashError::InvalidAmount);
        }
        if work_hash == BytesN::from_array(&env, &[0u8; 32]) {
            return Err(SlashError::ZeroWorkHash);
        }
        if env.storage().persistent().has(&DataKey::Task(task_id.clone())) {
            return Err(SlashError::TaskAlreadyExists);
        }

        token::Client::new(&env, &token_addr).transfer(
            &agent,
            &env.current_contract_address(),
            &stake_amount,
        );

        let task = StakedTask {
            task_id: task_id.clone(),
            agent: agent.clone(),
            stake_amount,
            work_hash,
            status: TaskStatus::Staked,
            slash_reason: String::from_str(&env, "None"),
            timestamp: env.ledger().timestamp(),
        };

        env.storage()
            .persistent()
            .set(&DataKey::Task(task_id.clone()), &task);

        let total_staked: i128 = env.storage().instance().get(&DataKey::TotalStaked).unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::TotalStaked, &(total_staked + stake_amount));

        TaskBondEvent {
            task_id,
            agent,
            stake_amount,
            action: 1,
        }
        .publish(&env);

        Ok(task)
    }

    /// Admin/Auditor slashes fraudulent or failed agent task bond directly to Treasury via SAC transfer.
    pub fn slash_stake(
        env: Env,
        auditor: Address,
        task_id: String,
        reason: String,
    ) -> Result<StakedTask, SlashError> {
        auditor.require_auth();
        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(SlashError::NotInitialized)?;
        if auditor != stored_admin {
            return Err(SlashError::UnauthorizedAuditor);
        }

        let token_addr: Address = env
            .storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(SlashError::NotInitialized)?;
        let treasury: Address = env
            .storage()
            .instance()
            .get(&DataKey::Treasury)
            .ok_or(SlashError::NotInitialized)?;

        let mut task: StakedTask = env
            .storage()
            .persistent()
            .get(&DataKey::Task(task_id.clone()))
            .ok_or(SlashError::TaskNotFound)?;

        if task.status != TaskStatus::Staked {
            return Err(SlashError::TaskAlreadySettled);
        }

        task.status = TaskStatus::Slashed;
        task.slash_reason = reason;
        env.storage()
            .persistent()
            .set(&DataKey::Task(task_id.clone()), &task);

        let total_slashed: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalSlashed)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::TotalSlashed, &(total_slashed + task.stake_amount));

        token::Client::new(&env, &token_addr).transfer(
            &env.current_contract_address(),
            &treasury,
            &task.stake_amount,
        );

        TaskBondEvent {
            task_id,
            agent: task.agent.clone(),
            stake_amount: task.stake_amount,
            action: 3,
        }
        .publish(&env);

        Ok(task)
    }

    /// Releases staked SAC bond back to the agent after audit verification passes.
    pub fn release_bond(
        env: Env,
        auditor: Address,
        task_id: String,
    ) -> Result<StakedTask, SlashError> {
        auditor.require_auth();
        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(SlashError::NotInitialized)?;
        if auditor != stored_admin {
            return Err(SlashError::UnauthorizedAuditor);
        }

        let token_addr: Address = env
            .storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(SlashError::NotInitialized)?;

        let mut task: StakedTask = env
            .storage()
            .persistent()
            .get(&DataKey::Task(task_id.clone()))
            .ok_or(SlashError::TaskNotFound)?;

        if task.status != TaskStatus::Staked {
            return Err(SlashError::TaskAlreadySettled);
        }

        task.status = TaskStatus::Approved;
        env.storage()
            .persistent()
            .set(&DataKey::Task(task_id.clone()), &task);

        token::Client::new(&env, &token_addr).transfer(
            &env.current_contract_address(),
            &task.agent,
            &task.stake_amount,
        );

        TaskBondEvent {
            task_id,
            agent: task.agent.clone(),
            stake_amount: task.stake_amount,
            action: 2,
        }
        .publish(&env);

        Ok(task)
    }

    pub fn get_task(env: Env, task_id: String) -> Option<StakedTask> {
        env.storage().persistent().get(&DataKey::Task(task_id))
    }

    pub fn get_total_slashed(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::TotalSlashed)
            .unwrap_or(0)
    }
}

mod test;
