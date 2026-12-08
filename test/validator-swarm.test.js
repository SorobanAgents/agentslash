const test = require('node:test');
const assert = require('node:assert/strict');
const { ValidatorSwarmConsensus } = require('../dist/engine/validator-swarm.js');

const consensus = new ValidatorSwarmConsensus();

function makeVotes(validCount, fraudCount) {
  const votes = [];
  for (let i = 0; i < validCount; i += 1) {
    votes.push({ validatorAddress: `GVALID${i}`, verdict: 'VALID', reasoning: 'verified' });
  }
  for (let i = 0; i < fraudCount; i += 1) {
    votes.push({ validatorAddress: `GFRAUD${i}`, verdict: 'FRAUD_DETECTED', reasoning: 'tampered' });
  }
  return votes;
}

test('exact 60% fraud quorum (3 of 5) triggers SLASH_BOND with 20/80 split', () => {
  const task = { taskId: 'task-1', agentAddress: 'GAGENT', stakeStroops: 10_000_000 };
  const res = consensus.evaluateConsensus(task, makeVotes(2, 3));
  assert.equal(res.verdict, 'SLASH_BOND');
  assert.equal(res.totalVotes, 5);
  assert.equal(res.validVotes, 2);
  assert.equal(res.fraudVotes, 3);
  assert.equal(res.slashedStroops, 10_000_000);
  assert.equal(res.treasurySplitStroops, 2_000_000);
  assert.equal(res.reporterBountyStroops, 8_000_000);
  assert.equal(res.treasurySplitStroops + res.reporterBountyStroops, res.slashedStroops);
});

test('below 60% fraud threshold (2 of 5) releases bond cleanly', () => {
  const task = { taskId: 'task-2', agentAddress: 'GAGENT', stakeStroops: 10_000_000 };
  const res = consensus.evaluateConsensus(task, makeVotes(3, 2));
  assert.equal(res.verdict, 'RELEASE_BOND');
  assert.equal(res.totalVotes, 5);
  assert.equal(res.validVotes, 3);
  assert.equal(res.fraudVotes, 2);
  assert.equal(res.slashedStroops, undefined);
});

test('ceiling quorum boundary for 3 validators requires 2 fraud votes', () => {
  const task = { taskId: 'task-3', agentAddress: 'GAGENT', stakeStroops: 5_000_000 };
  assert.equal(consensus.evaluateConsensus(task, makeVotes(2, 1)).verdict, 'RELEASE_BOND');
  assert.equal(consensus.evaluateConsensus(task, makeVotes(1, 2)).verdict, 'SLASH_BOND');
});

test('odd stroop stake preserves exact conservation between treasury and reporter', () => {
  const task = { taskId: 'task-odd', agentAddress: 'GAGENT', stakeStroops: 7 };
  const res = consensus.evaluateConsensus(task, makeVotes(0, 3));
  assert.equal(res.verdict, 'SLASH_BOND');
  assert.equal(res.treasurySplitStroops, 1);
  assert.equal(res.reporterBountyStroops, 6);
  assert.equal(res.treasurySplitStroops + res.reporterBountyStroops, 7);
});

test('1-stroop minimal bond assigns 0 treasury and 1 reporter bounty without loss', () => {
  const task = { taskId: 'task-min', agentAddress: 'GAGENT', stakeStroops: 1 };
  const res = consensus.evaluateConsensus(task, makeVotes(0, 1));
  assert.equal(res.verdict, 'SLASH_BOND');
  assert.equal(res.treasurySplitStroops, 0);
  assert.equal(res.reporterBountyStroops, 1);
});

test('unanimous valid votes release bond', () => {
  const task = { taskId: 'task-ok', agentAddress: 'GAGENT', stakeStroops: 25_000_000 };
  const res = consensus.evaluateConsensus(task, makeVotes(5, 0));
  assert.equal(res.verdict, 'RELEASE_BOND');
  assert.equal(res.validVotes, 5);
  assert.equal(res.fraudVotes, 0);
});
