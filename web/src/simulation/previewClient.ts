import type { SimulationClient, SimulationSnapshot } from "./types";

/**
 * Temporary UI preview adapter. This is not a second simulation engine and
 * contains no biological logic. Replace with the Rust/WASM bridge when added.
 */
export class PreviewClient implements SimulationClient {
  private state: SimulationSnapshot = {
    schemaVersion: 1,
    engineVersion: "preview-adapter",
    runId: "preview",
    seed: 1,
    tick: 0,
  };

  async initialize(seed: number, runId: string): Promise<SimulationSnapshot> {
    this.state = { ...this.state, seed, runId, tick: 0 };
    return this.snapshot();
  }

  async step(): Promise<SimulationSnapshot> {
    this.state = { ...this.state, tick: this.state.tick + 1 };
    return this.snapshot();
  }

  async snapshot(): Promise<SimulationSnapshot> {
    return { ...this.state };
  }

  async restore(snapshot: SimulationSnapshot): Promise<SimulationSnapshot> {
    this.state = { ...snapshot };
    return this.snapshot();
  }
}
