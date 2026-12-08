const assert = require('assert');
const { Keypair, xdr } = require('@stellar/stellar-sdk');
const {
  fetchTaskStatus,
  buildStakeOperation,
  buildReleaseBondOperation,
  runAgentSlashCli
} = require('../dist/cli/agentslash-cli.js');
const { SorobanModuleClient, SOROBAN_TESTNET_DEPLOYMENT } = require('../dist/soroban-adapter.js');

async function runTests() {
  console.log('--- Testing AgentSlash CLI SorobanModuleClient Integration ---');
  const agentPub = Keypair.random().publicKey();
  const auditorPub = Keypair.random().publicKey();
  const workHash = 'ab'.repeat(32);

  // Test 1: fetchTaskStatus calls simulateRead('get_task', string(taskId))
  let calls = 0;
  const mockClient = {
    async simulateRead(caller, method, ...args) {
      calls++;
      assert.strictEqual(caller, auditorPub);
      assert.strictEqual(method, 'get_task');
      assert.strictEqual(args.length, 1);
      return { task_id: 'task-42', status: 'Staked', stake_amount: '20000000' };
    },
    buildCallOperation(method, ...args) {
      return new SorobanModuleClient().buildCallOperation(method, ...args);
    }
  };
  const task = await fetchTaskStatus('task-42', auditorPub, mockClient);
  assert.strictEqual(calls, 1);
  assert.strictEqual(task.status, 'Staked');
  console.log('  ✓ Test 1 Passed: fetchTaskStatus queries get_task via SorobanModuleClient');

  // Test 2: buildStakeOperation builds valid XDR for stake_and_submit
  const stakeOp = buildStakeOperation(agentPub, 'task-42', 20_000_000, workHash, new SorobanModuleClient());
  assert.strictEqual(stakeOp.method, 'stake_and_submit');
  assert.strictEqual(stakeOp.contractId, SOROBAN_TESTNET_DEPLOYMENT.contractId);
  const parsedStake = xdr.Operation.fromXDR(stakeOp.operationXdr, 'base64');
  assert.strictEqual(parsedStake.body().switch().name, 'invokeHostFunction');
  console.log('  ✓ Test 2 Passed: buildStakeOperation produces valid stake_and_submit XDR');

  // Test 3: buildReleaseBondOperation builds valid XDR for release_bond
  const releaseOp = buildReleaseBondOperation(auditorPub, 'task-42', new SorobanModuleClient());
  assert.strictEqual(releaseOp.method, 'release_bond');
  const parsedRelease = xdr.Operation.fromXDR(releaseOp.operationXdr, 'base64');
  assert.strictEqual(parsedRelease.body().switch().name, 'invokeHostFunction');
  console.log('  ✓ Test 3 Passed: buildReleaseBondOperation produces valid release_bond XDR');

  // Test 4: Invalid workHashHex rejected
  assert.throws(() => buildStakeOperation(agentPub, 'task-42', 1000, 'not-hex'), /64-character hex/);
  console.log('  ✓ Test 4 Passed: Malformed workHashHex rejected cleanly');

  // Test 5: CLI subcommands run end-to-end
  await runAgentSlashCli(['status', 'task-42', auditorPub], mockClient);
  await runAgentSlashCli(['build-stake', agentPub, 'task-42', '20000000', workHash], new SorobanModuleClient());
  await runAgentSlashCli(['build-release', auditorPub, 'task-42'], new SorobanModuleClient());
  assert.strictEqual(calls, 2);
  console.log('  ✓ Test 5 Passed: CLI status, build-stake, and build-release run cleanly');

  console.log('\n🎉 ALL 5 AGENTSLASH CLI SOROBAN TESTS PASSED!\n');
}

runTests().catch(err => {
  console.error('Test Failed:', err);
  process.exit(1);
});
