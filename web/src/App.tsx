import { useEffect, useMemo, useState } from "react";
import { PreviewClient } from "./simulation/previewClient";
import type { SimulationSnapshot } from "./simulation/types";
import { EnvironmentHexMap } from "./environment/EnvironmentHexMap";
import { rendererFixture } from "./environment/rendererFixture";

const STORAGE_KEY = "evosim2-preview-snapshot";

export default function App() {
  const client = useMemo(() => new PreviewClient(), []);
  const [state, setState] = useState<SimulationSnapshot>({
    schemaVersion: 1, engineVersion: "preview-adapter", runId: "preview", seed: 1, tick: 0,
  });
  const [running, setRunning] = useState(false);

  useEffect(() => {
    if (!running) return;
    const timer = window.setInterval(() => {
      void client.step().then(setState);
    }, 250);
    return () => window.clearInterval(timer);
  }, [client, running]);

  async function initialize() {
    setRunning(false);
    setState(await client.initialize(state.seed, crypto.randomUUID()));
  }
  async function step() {
    setState(await client.step());
  }
  async function save() {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(await client.snapshot()));
  }
  async function load() {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return;
    setRunning(false);
    setState(await client.restore(JSON.parse(raw) as SimulationSnapshot));
  }

  return (
    <main className="shell">
      <header className="topbar">
        <div><p className="eyebrow">ARTIFICIAL LIFE RESEARCH ENVIRONMENT</p><h1>EvoSim<span>2.0</span></h1></div>
        <div className="status"><i /> ENGINE SKELETON</div>
      </header>
      <section className="hero">
        <div><p className="eyebrow">SIMULATION WORKSPACE</p><h2>Environment</h2>
          <p className="muted">Finite patch world · axial hex coordinates · patch-local material inventories</p></div>
        <div className="actions">
          <button onClick={initialize}>New run</button>
          <button className="secondary" onClick={step}>Step forward</button>
          <button className="secondary" onClick={() => setRunning(!running)}>{running ? "Pause" : "Run"}</button>
        </div>
      </section>
      <section className="metrics">
        <article><label>SIMULATION TICK</label><strong>{state.tick.toLocaleString()}</strong><small>Discrete time index</small></article>
        <article><label>RANDOM SEED</label><strong>{state.seed}</strong><small>Reproducibility key</small></article>
        <article><label>RUN IDENTIFIER</label><strong className="compact">{state.runId}</strong><small>Current experiment</small></article>
      </section>
      <section className="environment-workspace">
        <article className="panel world">
          <div className="panel-heading"><div><p className="eyebrow">01 / ENVIRONMENT</p><h3>Patch map</h3></div><span className="tag">HEX WORLD · FIXTURE</span></div>
          <EnvironmentHexMap environment={rendererFixture} />
        </article>
        <article className="panel inspector runtime-inspector">
          <div className="panel-heading"><div><p className="eyebrow">02 / RUN CONTROL</p><h3>Simulation state</h3></div></div>
          <dl>
            <div><dt>Engine adapter</dt><dd>{state.engineVersion}</dd></div>
            <div><dt>Schema version</dt><dd>{state.schemaVersion}</dd></div>
            <div><dt>Run ID</dt><dd>{state.runId}</dd></div>
            <div><dt>Tick</dt><dd>{state.tick}</dd></div>
          </dl>
          <div className="actions bottom"><button className="secondary" onClick={save}>Save snapshot</button><button className="secondary" onClick={load}>Load snapshot</button></div>
          <p className="muted note">The displayed patch values are a synthetic renderer fixture, not engine state. The Rust engine remains authoritative; live snapshot transport is a separate integration task.</p>
        </article>
      </section>
      <footer>EVOSIM2.0 · ENVIRONMENT RENDERER · FIXTURE DATA IS NOT SIMULATION OUTPUT</footer>
    </main>
  );
}
