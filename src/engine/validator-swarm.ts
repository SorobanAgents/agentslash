import { TaskStake, SwarmVote, ConsensusOutcome } from '../types/index.js';

export class ValidatorSwarmConsensus {
  public static readonly DEFAULT_CONTRACT_ID = 'CSLASHESCROWAGENTRAILSOROBANMAINNET99102';

  /**
   * Evaluates work submitted by an agent across an m-of-n validator swarm.
   */
  public evaluateConsensus(task: TaskStake, votes: SwarmVote[]): ConsensusOutcome {
    const totalVotes = votes.length;
    const validVotes = votes.filter(v => v.verdict === 'VALID').length;
    const fraudVotes = votes.filter(v => v.verdict === 'FRAUD_DETECTED').length;

    // Strict 60% threshold for fraud detection
    const isSlashed = fraudVotes >= Math.ceil(totalVotes * 0.6);

    if (isSlashed) {
      const slashedStroops = task.stakeStroops;
      const treasurySplitStroops = Math.floor(slashedStroops * 0.2); // 20% to Soroban DAO
      const reporterBountyStroops = slashedStroops - treasurySplitStroops; // 80% to auditor

      return {
        taskId: task.taskId,
        totalVotes,
        validVotes,
        fraudVotes,
        verdict: 'SLASH_BOND',
        slashedStroops,
        treasurySplitStroops,
        reporterBountyStroops,
      };
    } else {
      return {
        taskId: task.taskId,
        totalVotes,
        validVotes,
        fraudVotes,
        verdict: 'RELEASE_BOND',
      };
    }
  }
}
