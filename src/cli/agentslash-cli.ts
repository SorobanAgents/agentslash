#!/usr/bin/env node

import { nativeToScVal } from '@stellar/stellar-sdk';
import { ValidatorSwarmConsensus } from '../engine/validator-swarm';
import { SorobanModuleClient, SOROBAN_TESTNET_DEPLOYMENT } from '../soroban-adapter';

export interface SlashSorobanClientLike {
  simulateRead<T = unknown>(callerPublicKey: string, method: string, ...args: any[]): Promise<T>;
  buildCallOperation(method: string, ...args: any[]): { toXDR(format: 'base64'): string };
}

export async function fetchTaskStatus(
  taskId: string,
  callerPubkey: string,
  client: SlashSorobanClientLike = new SorobanModuleClient()
): Promise<unknown> {
  return client.simulateRead(
    callerPubkey,
    'get_task',
    nativeToScVal(taskId, { type: 'string' })
  );
}

export function buildStakeOperation(
  agentPubkey: string,
  taskId: string,
  stakeStroops: bigint | number | string,
  workHashHex: string,
  client: SlashSorobanClientLike = new SorobanModuleClient()
): { method: string; contractId: string; taskId: string; operationXdr: string } {
  const cleanHex = workHashHex.replace(/^0x/i, '');
  if (!/^[0-9a-fA-F]{64}$/.test(cleanHex)) {
    throw new Error('workHashHex must be a 64-character hex string (32 bytes)');
  }
  const op = client.buildCallOperation(
    'stake_and_submit',
    SorobanModuleClient.address(agentPubkey),
    nativeToScVal(taskId, { type: 'string' }),
    nativeToScVal(BigInt(stakeStroops), { type: 'i128' }),
    nativeToScVal(Buffer.from(cleanHex, 'hex'), { type: 'bytes' })
  );
  return {
    method: 'stake_and_submit',
    contractId: SOROBAN_TESTNET_DEPLOYMENT.contractId,
    taskId,
    operationXdr: op.toXDR('base64'),
  };
}

export function buildReleaseBondOperation(
  auditorPubkey: string,
  taskId: string,
  client: SlashSorobanClientLike = new SorobanModuleClient()
): { method: string; contractId: string; taskId: string; operationXdr: string } {
  const op = client.buildCallOperation(
    'release_bond',
    SorobanModuleClient.address(auditorPubkey),
    nativeToScVal(taskId, { type: 'string' })
  );
  return {
    method: 'release_bond',
    contractId: SOROBAN_TESTNET_DEPLOYMENT.contractId,
    taskId,
    operationXdr: op.toXDR('base64'),
  };
}

export async function runAgentSlashCli(
  args: string[],
  client: SlashSorobanClientLike = new SorobanModuleClient()
): Promise<void> {
  const command = args[0] || 'audit';

  if (command === 'status') {
    const taskId = args[1];
    const callerPubkey = args[2];
    if (!taskId || !callerPubkey) {
      throw new Error('Usage: agentslash status <taskId> <callerPubkey>');
    }
    const task = await fetchTaskStatus(taskId, callerPubkey, client);
    console.log(JSON.stringify(task ?? { taskId, status: 'NOT_FOUND' }, (_k, v) => (typeof v === 'bigint' ? v.toString() : v), 2));
    return;
  }

  if (command === 'build-stake') {
    const [agentPubkey, taskId, stakeStroops, workHashHex] = args.slice(1);
    if (!agentPubkey || !taskId || !stakeStroops || !workHashHex) {
      throw new Error('Usage: agentslash build-stake <agentPubkey> <taskId> <stakeStroops> <workHashHex>');
    }
    const built = buildStakeOperation(agentPubkey, taskId, stakeStroops, workHashHex, client);
    console.log(JSON.stringify(built, null, 2));
    return;
  }

  if (command === 'build-release') {
    const [auditorPubkey, taskId] = args.slice(1);
    if (!auditorPubkey || !taskId) {
      throw new Error('Usage: agentslash build-release <auditorPubkey> <taskId>');
    }
    const built = buildReleaseBondOperation(auditorPubkey, taskId, client);
    console.log(JSON.stringify(built, null, 2));
    return;
  }

  const taskId = args[1] || 'task_demo_00192';
  const consensus = new ValidatorSwarmConsensus();
  console.log(`\n⚔️  AGENTSLASH: EVALUATING BYZANTINE SWARM STAKING & SLASHING ESCROW`);
  console.log(`Task ID: ${taskId}\n`);

  const mockTask = {
    taskId,
    agentPublicKey: 'GAgent_Claude35_Prod_99182_Stellar_Soroban',
    stakeStroops: 500_000_000,
    workPayloadHash: 'bafkreicheckpayloadhash0012',
    status: 'STAKED' as const,
    timestamp: Math.floor(Date.now() / 1000),
  };

  const votes = [
    { validatorId: 'Val_1_Sensory', verdict: 'VALID' as const, confidence: 0.99 },
    { validatorId: 'Val_2_AST', verdict: 'VALID' as const, confidence: 0.98 },
    { validatorId: 'Val_3_Lighthouse', verdict: 'VALID' as const, confidence: 0.95 },
    { validatorId: 'Val_4_Fuzz', verdict: 'VALID' as const, confidence: 0.99 },
    { validatorId: 'Val_5_Audit', verdict: 'VALID' as const, confidence: 0.97 },
  ];

  const outcome = consensus.evaluateConsensus(mockTask, votes);
  console.log(`Validator Votes:  ${outcome.validVotes}/${outcome.totalVotes} Valid`);
  console.log(`Verdict:          ${outcome.verdict === 'RELEASE_BOND' ? '✅ 100% PASS - RELEASE BOND & REWARDS' : '🚨 SLASH BOND'}`);
  console.log(`Contract Escrow:  ${SOROBAN_TESTNET_DEPLOYMENT.contractId}`);
}

if (require.main === module) {
  runAgentSlashCli(process.argv.slice(2)).catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
