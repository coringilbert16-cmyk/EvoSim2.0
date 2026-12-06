import { useMemo, useState } from "react";
import type { EnvironmentPatchState, EnvironmentViewModel, EnvironmentValue } from "./types";
import { validateEnvironmentViewModel } from "./validation";

type Layer = "temperature" | "pH" | "pressure" | "materials";
const SIZE = 34;
const SQRT3 = Math.sqrt(3);
const PHASE_LABELS: Record<string, string> = {
  aqueous: "Aqueous", "mineral-solid": "Mineral solid",
  "organic-particles": "Organic particles", other: "Other",
};

function center(q: number, r: number) {
  return { x: SIZE * SQRT3 * (q + r / 2), y: SIZE * 1.5 * r };
}
function polygonPoints(x: number, y: number) {
  return Array.from({ length: 6 }, (_, i) => {
    const angle = (Math.PI / 180) * (60 * i - 30);
    return `${x + SIZE * Math.cos(angle)},${y + SIZE * Math.sin(angle)}`;
  }).join(" ");
}
function materialKey(material: { materialId: string; materialVersion: number }) {
  return JSON.stringify([material.materialId, material.materialVersion]);
}
function valueFor(patch: EnvironmentPatchState, layer: Layer, selectedMaterialKey: string) {
  if (layer === "materials") {
    const entry = patch.materials.find((item) => materialKey(item) === selectedMaterialKey);
    return entry ? { value: entry.quantity, unit: entry.unit, status: "known" as const } : null;
  }
  return patch.conditions[layer] ?? null;
}
function formatValue(value: EnvironmentValue | null | undefined) {
  if (!value || value.status === "unresolved") return "Unresolved";
  if (value.status === "explicitly-absent") return "Absent";
  return value.unit ? `${value.value ?? "—"} ${value.unit}` : `${value.value ?? "—"}`;
}

export function EnvironmentHexMap({ environment }: { environment: EnvironmentViewModel }) {
  const [selectedId, setSelectedId] = useState(environment.patches[0]?.patchId ?? "");
  const [layer, setLayer] = useState<Layer>("temperature");
  const [material, setMaterial] = useState(() => {
    const first = environment.patches.flatMap((p) => p.materials)[0];
    return first ? materialKey(first) : "";
  });
  const [scale, setScale] = useState(1);
  const validationErrors = useMemo(() => validateEnvironmentViewModel(environment), [environment]);

  const positioned = useMemo(() => environment.patches.map((patch) => ({
    patch, ...center(patch.q, patch.r),
  })), [environment.patches]);
  const bounds = useMemo(() => {
    if (!positioned.length) return { minX: -100, minY: -100, width: 200, height: 200 };
    const xs = positioned.map((p) => p.x), ys = positioned.map((p) => p.y);
    const pad = SIZE + 12;
    const minX = Math.min(...xs) - pad, minY = Math.min(...ys) - pad;
    return { minX, minY, width: Math.max(...xs) - minX + pad, height: Math.max(...ys) - minY + pad };
  }, [positioned]);
  const values = positioned.map(({ patch }) => valueFor(patch, layer, material))
    .filter((v): v is EnvironmentValue => !!v && v.status === "known" && v.value !== null)
    .map((v) => v.value as number);
  const min = values.length ? Math.min(...values) : 0;
  const max = values.length ? Math.max(...values) : 0;
  const selected = environment.patches.find((p) => p.patchId === selectedId) ?? environment.patches[0];
  const neighborCoordinates = useMemo(() => {
    if (!selected) return new Set<string>();
    return new Set([
      [1, 0], [1, -1], [0, -1], [-1, 0], [-1, 1], [0, 1],
    ].map(([dq, dr]) => `${selected.q + dq},${selected.r + dr}`));
  }, [selected?.q, selected?.r]);
  const materials = [...new Map(environment.patches.flatMap((p) => p.materials)
    .map((m) => [materialKey(m), m])).values()];

  function fillFor(patch: EnvironmentPatchState) {
    const value = valueFor(patch, layer, material);
    if (!value || value.status !== "known" || value.value === null) return "#263740";
    const ratio = max === min ? 0.5 : (value.value - min) / (max - min);
    return `hsl(${190 - ratio * 145} 58% ${30 + ratio * 16}%)`;
  }

  return (
    <div className="environment-view">
      {validationErrors.length > 0 && <div className="environment-warning" role="alert"><strong>Environment data validation issues</strong><ul>{validationErrors.map((error) => <li key={error}>{error}</li>)}</ul></div>}
      <div className="environment-toolbar">
        <div className="layer-control">
          <label htmlFor="environment-layer">COLOUR BY</label>
          <select id="environment-layer" value={layer} onChange={(event) => setLayer(event.target.value as Layer)}>
            <option value="temperature">Temperature</option>
            <option value="pH">pH</option>
            <option value="pressure">Pressure</option>
            <option value="materials">Material quantity</option>
          </select>
          {layer === "materials" && <select aria-label="Material" value={material} onChange={(event) => setMaterial(event.target.value)}>
            {materials.map((item) => <option key={materialKey(item)} value={materialKey(item)}>{item.name ?? item.materialId} · {item.materialId} v{item.materialVersion}</option>)}
          </select>}
        </div>
        <div className="map-controls">
          <button className="secondary compact-button" onClick={() => setScale((v) => Math.max(0.6, v - 0.15))} aria-label="Zoom out">−</button>
          <span>{Math.round(scale * 100)}%</span>
          <button className="secondary compact-button" onClick={() => setScale((v) => Math.min(1.8, v + 0.15))} aria-label="Zoom in">+</button>
          <button className="secondary compact-button" onClick={() => setScale(1)}>Fit</button>
        </div>
      </div>
      <div className="hex-map-wrap">
        {positioned.length ? <svg className="hex-map" viewBox={`${bounds.minX + (bounds.width - bounds.width / scale) / 2} ${bounds.minY + (bounds.height - bounds.height / scale) / 2} ${bounds.width / scale} ${bounds.height / scale}`} role="group" aria-label="Hexagonal environment map">
          {positioned.map(({ patch, x, y }) => {
            const value = valueFor(patch, layer, material);
            const active = selected?.patchId === patch.patchId;
            const adjacent = neighborCoordinates.has(`${patch.q},${patch.r}`);
            return <g key={patch.patchId} className={`hex-patch ${active ? "selected" : ""} ${adjacent ? "adjacent" : ""}`}
              onClick={() => setSelectedId(patch.patchId)} role="button" tabIndex={0}
              aria-label={`Patch ${patch.q}, ${patch.r}; ${formatValue(value)}`}
              onKeyDown={(event) => { if (event.key === "Enter" || event.key === " ") setSelectedId(patch.patchId); }}>
              <polygon points={polygonPoints(x, y)} fill={fillFor(patch)} />
              <text x={x} y={y - 4} className="hex-coordinate">{patch.q}, {patch.r}</text>
              <text x={x} y={y + 11} className="hex-value">
                {value?.status === "known" && value.value !== null ? Number(value.value.toPrecision(3)) : value?.status === "explicitly-absent" ? "absent" : "—"}
              </text>
            </g>;
          })}
        </svg> : <div className="empty-environment">No patches are present in this environment snapshot.</div>}
      </div>
      <div className="map-legend">
        <span><i className="legend-known" /> Known value</span>
        <span><i className="legend-unknown" /> Unresolved / unavailable</span>
        <span>{environment.patches.length} patches</span>
      </div>
      {selected && <section className="patch-inspector">
        <div className="panel-heading"><div><p className="eyebrow">SELECTED PATCH</p><h4>{selected.patchId} <small>({selected.q}, {selected.r})</small></h4><p className="muted">{environment.patches.filter((patch) => neighborCoordinates.has(`${patch.q},${patch.r}`)).length} extant neighboring patches of 6 possible</p></div></div>
        <div className="condition-grid">
          {(["temperature", "pH", "pressure"] as const).map((key) => <div key={key}><label>{key === "pH" ? "PH" : key.toUpperCase()}</label><strong>{formatValue(selected.conditions[key])}</strong></div>)}
        </div>
        {selected.phaseVolumes && <section className="phase-volume-inspector">
          <div className="inventory-heading"><h4>Patch phase volumes</h4><span>Explicit geometry accounting</span></div>
          <div className="phase-volume-grid">
            <div><span>Aqueous</span><strong>{selected.phaseVolumes.aqueousM3} m³</strong></div>
            <div><span>Mineral solid</span><strong>{selected.phaseVolumes.mineralSolidM3} m³</strong></div>
            <div><span>Organic particles</span><strong>{selected.phaseVolumes.organicParticlesM3} m³</strong></div>
            <div><span>Other occupied</span><strong>{selected.phaseVolumes.otherOccupiedM3} m³</strong></div>
            {selected.phaseVolumes.unoccupiedNonLiquidM3 !== null && <div><span>Unoccupied non-liquid</span><strong>{selected.phaseVolumes.unoccupiedNonLiquidM3} m³</strong></div>}
          </div>
        </section>}
        <div className="inventory-heading"><h4>Material inventory</h4><span>{selected.materials.length} entries</span></div>
        {selected.materials.length ? <div className="material-table">
          {selected.materials.map((entry) => <article key={entry.materialId}>
            <div className="material-main"><strong>{entry.name ?? entry.materialId}</strong><span>{entry.materialId} · v{entry.materialVersion}</span></div>
            <strong className="material-quantity">{entry.quantity} {entry.unit}</strong>
            <small>Basis: {entry.quantityBasis}</small>
            {entry.allocations === null
              ? <p className="muted">Phase partition not provided by the environment model.</p>
              : <div className="phase-list">{entry.allocations.map((allocation) => <span key={allocation.phase}>{PHASE_LABELS[allocation.phase]}: {allocation.quantity} {entry.unit}</span>)}</div>}
          </article>)}
        </div> : <p className="muted">No material allocations recorded for this patch.</p>}
      </section>}
      <p className="data-provenance">{environment.provenance.description} · World {environment.worldId} · Revision {environment.revision}</p>
    </div>
  );
}
