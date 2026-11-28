<div align="center">

# ⚔️ AgentSlash Protocol

### Byzantine Staking, Slashing Escrow & Multi-Validator Consensus for AI Swarms on Soroban

**Solving the Swarm Lie: Truth Has an Incentive, Hallucination Gets Slashed on Stellar.**

[![Soroban Mainnet](https://img.shields.io/badge/Soroban-Mainnet%20Protocol%2030-38bdf8?style=for-the-badge&logo=stellar)](https://stellar.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-ef4444?style=for-the-badge)](LICENSE)
[![Live Showcase](https://img.shields.io/badge/Live%20Showcase-GitHub%20Pages-10b981?style=for-the-badge)](https://sorobanagents.github.io/agentslash/)

---

</div>

## 🚨 The Pain Point: "The Multi-Agent Byzantine Lie"

In modern AI agent swarms (CrewAI, AutoGen, ChatDev), there is zero economic accountability:
* **The Hallucination Cascade:** If Agent 1 hallucinates invalid data or breaks a layout, all downstream agents accept it as fact.
* **The Zero-Risk Malice:** An agent can flood a pipeline with corrupt code or prompt injections with zero financial penalty.

> **AgentSlash Law:** *"An AI agent cannot submit task outputs to the network without staking real value. Quality earns rewards; fraud and hallucinations get slashed on-chain."*

---

## 🏛️ Architecture: The Staking & Slashing Loop

```mermaid
flowchart TD
    Agent["Autonomous Agent (Worker)"] --> Stake["Lock 50 XLM Micro-Bond in Soroban Escrow"]
    Stake --> Work["Submit Output / Code / Data Hash"]

    subgraph Consensus ["m-of-n Validator Swarm & AgentLens"]
        V1["Val 1 (Sensory Council)"]
        V2["Val 2 (AST / Security)"]
        V3["Val 3 (Zero Dead Elements)"]
        V4["Val 4 (Fuzz Testing)"]
        V5["Val 5 (Output Integrity)"]
    end

    Work --> V1
    Work --> V2
    Work --> V3
    Work --> V4
    Work --> V5

    Consensus -->|"≥ 60% Vote Fraud"| Slash["⚔️ Slash Bond On-Chain<br/>• 80% to Bounty Auditor<br/>• 20% to Soroban DAO"]
    Consensus -->|"100% Verified Quality"| Release["✅ Release Bond + 10% Protocol Reward"]
```

---

## 🪐 Soroban Smart Contract (`AgentSlashEscrowContract`)

```rust
pub struct StakedTask {
    pub task_id: String,
    pub agent: Address,
    pub stake_amount: i128,
    pub work_hash: String,
    pub status: TaskStatus, // Staked, Approved, Slashed
    pub slash_reason: String,
    pub timestamp: u64,
}

impl AgentSlashEscrowContract {
    pub fn stake_and_submit(env: Env, agent: Address, task_id: String, stake_amount: i128, work_hash: String) -> StakedTask;
    pub fn slash_stake(env: Env, auditor: Address, task_id: String, reason: String) -> StakedTask;
    pub fn release_bond(env: Env, auditor: Address, task_id: String) -> StakedTask;
}
```

---

## 📄 License

MIT © [SorobanAgents](https://github.com/SorobanAgents)
