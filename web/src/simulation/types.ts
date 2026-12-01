export interface SimulationSnapshot {
  schemaVersion: number;
  engineVersion: string;
  runId: string;
  seed: number;
  tick: number;
}

export interface SimulationClient {
  initialize(seed: number, runId: string): Promise<SimulationSnapshot>;
  step(): Promise<SimulationSnapshot>;
  snapshot(): Promise<SimulationSnapshot>;
  restore(snapshot: SimulationSnapshot): Promise<SimulationSnapshot>;
}
