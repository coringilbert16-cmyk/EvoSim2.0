import { useEffect, useMemo, useState } from "react";
import { RustWasmClient } from "./simulation/rustWasmClient";
import type { RendererProjection } from "./simulation/types";

function materialAmount(projection: RendererProjection, patchId: string, materialId: string): number {
  const patch = projection.patches.find((entry) => entry.id === patchId);
  const material = patch?.material_inventory.find((entry) => entry.material_id === materialId);
  return material ? Number(material.quantity_value) : 0;
}

function aspartateAmount(projection: RendererProjection, patchId: string): number {
  return materialAmount(projection, patchId, "material:chebi-29991-l-aspartate");
}

function glucoseAmount(projection: RendererProjection, patchId: string): number {
  return materialAmount(projection, patchId, "material:glucose");
}

export default function App() {
  const [client, setClient] = useState<RustWasmClient | null>(null);
  const [projection, setProjection] = useState<RendererProjection | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [running, setRunning] = useState(false);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;
    void RustWasmClient.create()
      .then(async (rustClient) => {
        const initial = await rustClient.initialize();
        if (cancelled) return;
        setClient(rustClient);
        setProjection(initial);
        setLoading(false);
      })
      .catch((reason: unknown) => {
        if (cancelled) return;
        setError(reason instanceof Error ? reason.message : String(reason));
        setLoading(false);
      });
    return () => { cancelled = true; };
  }, []);

  useEffect(() => {
    if (!running || !client) return;
    const timer = window.setInterval(() => {
      void client.step()
        .then(setProjection)
        .catch((reason: unknown) => {
          setRunning(false);
          setError(reason instanceof Error ? reason.message : String(reason));
        });
    }, 500);
    return () => window.clearInterval(timer);
  }, [client, running]);

  async function resetEnvironment() {
    if (!client) return;
    setRunning(false);
    setError(null);
    try {
      setProjection(await client.initialize());
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  async function step() {
    if (!client) return;
    setError(null);
    try {
      setProjection(await client.step());
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  const glucoseStock = useMemo(() => {
    if (!projection) return { total: 0, perPatch: 0 };
    const amounts = projection.patches.map((patch) => glucoseAmount(projection, patch.id));
    return {
      total: amounts.reduce((sum, amount) => sum + amount, 0),
      perPatch: amounts.length ? amounts[0] : 0,
    };
  }, [projection]);

  const stockRange = useMemo(() => {
    if (!projection) return { minimum: 0, maximum: 0 };
    const values = projection.patches.map((patch) => {
      const entry = patch.material_inventory.find((material) => material.material_id === "material:chebi-29991-l-aspartate");
      return entry ? Number(entry.quantity_value) : 0;
    });
    return { minimum: Math.min(...values), maximum: Math.max(...values) };
  }, [projection]);

  const patches = useMemo(() => {
    if (!projection) return [];
    return projection.patches.map((patch) => {
      const amount = aspartateAmount(projection, patch.id);
      const relative = stockRange.maximum > stockRange.minimum
        ? (amount - stockRange.minimum) / (stockRange.maximum - stockRange.minimum)
        : 0;
      return {
        ...patch,
        x: Math.sqrt(3) * (patch.q + patch.r / 2),
        y: 1.5 * patch.r,
        opacity: amount > 0 ? 0.25 + relative * 0.75 : 0.08,
        glucoseOpacity: glucoseAmount(projection, patch.id) > 0 ? 0.42 : 0.05,
      };
    });
  }, [projection, stockRange]);

  return (
    <main className="shell">
      <header className="topbar">
        <div><p className="eyebrow">ARTIFICIAL LIFE RESEARCH ENVIRONMENT</p><h1>EvoSim<span>2.0</span></h1></div>
        <div className="status"><i /> {projection ? "RUST ENGINE / WASM" : "ENGINE CONNECTING"}</div>
      </header>

      <section className="hero">
        <div>
          <p className="eyebrow">M1 REFERENCE ENVIRONMENT</p>
          <h2>Finite world overview</h2>
          <p className="muted">This view is projected from the authoritative Rust simulation state. No preview simulation is used.</p>
        </div>
        <div className="actions">
          <button onClick={resetEnvironment} disabled={!client || loading}>Reset environment</button>
          <button className="secondary" onClick={step} disabled={!client || loading}>Step forward</button>
          <button className="secondary" onClick={() => setRunning(!running)} disabled={!client || loading}>{running ? "Pause" : "Run clock"}</button>
        </div>
      </section>

      {error && <section className="error-panel"><strong>Engine connection error</strong><p>{error}</p><small>Run the web build or dev command after installing Rust and the WebAssembly target.</small></section>}

      <section className="metrics">
        <article><label>SIMULATION TICK</label><strong>{projection?.tick.toLocaleString() ?? (loading ? "Loading…" : "—")}</strong><small>Advanced by Rust engine</small></article>
        <article><label>WORLD PATCHES</label><strong>{projection?.patches.length.toLocaleString() ?? "—"}</strong><small>Finite spatial environment</small></article>
        <article><label>FOUNDER CELLS</label><strong>{projection?.organisms.length ?? "—"}</strong><small>{projection?.organisms.length ? "Published into world state" : "Not initialized or published"}</small></article>
      </section>

      <section className="workspace">
        <article className="panel world">
          <div className="panel-heading">
            <div><p className="eyebrow">01 / ENVIRONMENT</p><h3>Patch map</h3></div>
            <span className="tag">{projection ? "LIVE RUST PROJECTION" : "AWAITING ENGINE"}</span>
          </div>
          <div className="world-map">
            {projection ? (
              <svg viewBox="-29 -26 58 52" role="img" aria-label="Hexagonal map of the 721-patch M1 reference environment">
                {patches.map((patch) => (
                  <g key={patch.id}>
                    <circle cx={patch.x} cy={patch.y} r="0.47" fill="#4b8dc8" opacity={patch.glucoseOpacity} />
                    <circle cx={patch.x} cy={patch.y} r="0.27" fill="#69cdb8" opacity={patch.opacity}>
                      <title>{patch.id} · D-glucose {glucoseAmount(projection, patch.id)} mol · L-aspartate {aspartateAmount(projection, patch.id)} mol</title>
                    </circle>
                  </g>
                ))}
              </svg>
            ) : <div className="loading-world">{loading ? "Loading Rust engine…" : "World unavailable"}</div>}
          </div>
          <div className="map-legend">
            <span><i className="glucose-key" /> Uniform D-glucose stock</span>
            <span><i className="aspartate-key" /> Relative L-aspartate stock</span>
            <span>721 finite patches</span>
          </div>
          <p className="muted note">Patch positions and material quantities come from the Rust renderer projection. Blue outer markers show the uniform finite D-glucose stock; brighter teal centres show patches with more L-aspartate. Tooltips report both actual molar inventories.</p>
        </article>

        <article className="panel inspector">
          <div className="panel-heading"><div><p className="eyebrow">02 / INSPECTOR</p><h3>Authoritative state</h3></div></div>
          <dl>
            <div><dt>Engine</dt><dd>{projection?.engine_version ?? "—"}</dd></div>
            <div><dt>Projection schema</dt><dd>{projection?.projection_schema_version ?? "—"}</dd></div>
            <div><dt>World ID</dt><dd>{projection?.world_id ?? "—"}</dd></div>
            <div><dt>State revision</dt><dd>{projection?.state_revision ?? "—"}</dd></div>
            <div><dt>Committed transactions</dt><dd>{projection?.committed_transactions.length ?? "—"}</dd></div>
            <div><dt>Organisms</dt><dd>{projection?.organisms.length ?? "—"}</dd></div>
            <div><dt>D-glucose / patch</dt><dd>{projection ? glucoseStock.perPatch.toExponential(3) + " mol" : "—"}</dd></div>
            <div><dt>D-glucose total stock</dt><dd>{projection ? glucoseStock.total.toExponential(3) + " mol" : "—"}</dd></div>
          </dl>
          <div className="founder-status">
            <strong>Founder status</strong>
            <p>{projection?.organisms.length ? "Founder state is present in the authoritative runtime." : "No founder has been initialized or published. The environment is real; the organism is still missing."}</p>
          </div>
          <p className="muted note">Clock stepping advances the Rust engine's discrete tick. Biological and environmental process execution is not implied.</p>
        </article>
      </section>
      <footer>EVOSIM2.0 · AUTHORITATIVE RUST STATE · ENVIRONMENT ONLY — M1 NOT YET DEMONSTRATED</footer>
    </main>
  );
}
