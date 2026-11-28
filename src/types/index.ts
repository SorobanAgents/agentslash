export interface TaskStake {
  taskId: string;
  agentPublicKey: string;
  stakeStroops: number;
  workPayloadHash: string;
  status: 'STAKED' | 'APPROVED' | 'SLASHED';
  slashReason?: string;
  timestamp: number;
}

export interface SwarmVote {
  validatorId: string;
  verdict: 'VALID' | 'FRAUD_DETECTED';
  evidenceCid?: string;
  confidence: number;
}

export interface ConsensusOutcome {
  taskId: string;
  totalVotes: number;
  validVotes: number;
  fraudVotes: number;
  verdict: 'RELEASE_BOND' | 'SLASH_BOND';
  slashedStroops?: number;
  treasurySplitStroops?: number;
  reporterBountyStroops?: number;
}
