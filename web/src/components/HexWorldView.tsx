import { useMemo, useRef, useState } from "react";
import type { PointerEvent, WheelEvent } from "react";
import type { EnvironmentPatchView, EnvironmentViewModel, PatchCoordinate } from "../simulation/environmentView";

interface HexWorldViewProps {
  environment?: EnvironmentViewModel;
}

type EnvironmentOverlay = "none" | "temperature" | "ph" | "pressure";

const PREVIEW_RADIUS = 4;
const CENTER_DISTANCE = 48;
const HEX_RADIUS = CENTER_DISTANCE / Math.sqrt(3);

function previewCoordinates(radius: number): PatchCoordinate[] {
  const result: PatchCoordinate[] = [];
  for (let q = -radius; q <= radius; q += 1) {
    for (let r = Math.max(-radius, -q - radius); r <= Math.min(radius, -q + radius); r += 1) {
      result.push({ q, r });
    }
  }
  return result;
}

function center({ q, r }: PatchCoordinate): [number, number] {
  return [
    CENTER_DISTANCE * (q + r / 2),
    -CENTER_DISTANCE * (Math.sqrt(3) / 2) * r,
  ];
}

function polygonPoints(): string {
  return Array.from({ length: 6 }, (_, index) => {
    const angle = ((index * 60 - 90) * Math.PI) / 180;
    return `${HEX_RADIUS * Math.cos(angle)},${HEX_RADIUS * Math.sin(angle)}`;
  }).join(" ");
}

function displayValue(value: number | null, unit: string): string {
  return value === null ? "Not supplied" : `${value.toLocaleString(undefined, { maximumFractionDigits: 4 })} ${unit}`;
}

function PatchInspector({ patch }: { patch: EnvironmentPatchView | undefined }) {
  if (!patch) {
    return <p className="hex-empty-inspector">No authoritative patch data is available for this coordinate.</p>;
  }
  return (
    <div className="patch-inspector">
      <div className="patch-inspector-grid">
        <div><span>PATCH ID</span><strong>{patch.patchId}</strong></div>
        <div><span>TEMPERATURE</span><strong>{displayValue(patch.conditions.temperatureK, "K")}</strong></div>
        <div><span>pH</span><strong>{patch.conditions.ph === null ? "Not supplied" : patch.conditions.ph.toLocaleString(undefined, { maximumFractionDigits: 4 })}</strong></div>
        <div><span>PRESSURE</span><strong>{displayValue(patch.conditions.pressurePa, "Pa")}</strong></div>
        <div><span>PHASE VOLUME</span><strong>{displayValue(patch.phaseVolumeM3, "m³")}</strong></div>
      </div>
      <div className="patch-inventory">
        <span className="selection-label">MATERIAL INVENTORY</span>
        {patch.materials.length === 0
          ? <p>No material entries supplied.</p>
          : <ul>{patch.materials.map((item) => <li key={item.materialId}><span>{item.label}{item.phase ? ` · ${item.phase}` : ""}</span><strong>{item.amount.toLocaleString(undefined, { maximumFractionDigits: 5 })} {item.unit}</strong></li>)}</ul>}
      </div>
      <div className="patch-inventory">
        <span className="selection-label">PHASE-RESOLVED MATERIALS</span>
        {patch.phaseMaterials === null
          ? <p>Phase-resolved inventory not supplied.</p>
          : patch.phaseMaterials.length === 0
            ? <p>No phase-resolved material entries supplied.</p>
            : <ul>{patch.phaseMaterials.map((item) => <li key={item.materialId}><span>{item.label}{item.phase ? ` · ${item.phase}` : ""}</span><strong>{item.amount.toLocaleString(undefined, { maximumFractionDigits: 5 })} {item.unit}</strong></li>)}</ul>}
      </div>
      <p className="hex-disclaimer">Missing values are displayed as “Not supplied”; they are not interpreted as zero or inferred from other fields.</p>
    </div>
  );
}

export default function HexWorldView({ environment }: HexWorldViewProps) {
  const preview = useMemo(() => previewCoordinates(PREVIEW_RADIUS), []);
  const coordinates = environment ? environment.patches.map((patch) => patch.coordinate) : preview;
  const patchByCoordinate = useMemo(() => new Map(
    environment?.patches.map((patch) => [`${patch.coordinate.q},${patch.coordinate.r}`, patch] as const) ?? [],
  ), [environment]);
  const [selected, setSelected] = useState<PatchCoordinate>({ q: 0, r: 0 });
  const [overlay, setOverlay] = useState<EnvironmentOverlay>("none");
  const [zoom, setZoom] = useState(1);
  const [offset, setOffset] = useState({ x: 0, y: 0 });
  const drag = useRef<{ x: number; y: number; offsetX: number; offsetY: number } | null>(null);
  const [dragging, setDragging] = useState(false);
  const selectedPatch = patchByCoordinate.get(`${selected.q},${selected.r}`);
  const overlayDefinition = {
    temperature: { label: "Temperature", unit: "K", value: (patch: EnvironmentPatchView) => patch.conditions.temperatureK },
    ph: { label: "pH", unit: "", value: (patch: EnvironmentPatchView) => patch.conditions.ph },
    pressure: { label: "Pressure", unit: "Pa", value: (patch: EnvironmentPatchView) => patch.conditions.pressurePa },
  } as const;
  const overlayValues = overlay === "none" ? [] : environment?.patches
    .map(overlayDefinition[overlay].value)
    .filter((value): value is number => value !== null) ?? [];
  const overlayMin = overlayValues.length ? Math.min(...overlayValues) : null;
  const overlayMax = overlayValues.length ? Math.max(...overlayValues) : null;

  function overlayColor(patch: EnvironmentPatchView | undefined): string | undefined {
    if (overlay === "none") return undefined;
    if (!patch) return "#24313a";
    const value = overlayDefinition[overlay].value(patch);
    if (value === null || overlayMin === null || overlayMax === null) return "#34404a";
    const t = overlayMax === overlayMin ? 0.5 : (value - overlayMin) / (overlayMax - overlayMin);
    return `hsl(${215 - 195 * t} 52% 43%)`;
  }

  const fit = useMemo(() => {
    if (coordinates.length === 0) return { scale: 1, x: 0, y: 0 };
    const centers = coordinates.map(center);
    const xs = centers.map(([x]) => x);
    const ys = centers.map(([, y]) => y);
    const minX = Math.min(...xs) - HEX_RADIUS;
    const maxX = Math.max(...xs) + HEX_RADIUS;
    const minY = Math.min(...ys) - HEX_RADIUS;
    const maxY = Math.max(...ys) + HEX_RADIUS;
    const scale = Math.min(1, 680 / Math.max(1, maxX - minX), 430 / Math.max(1, maxY - minY));
    return { scale, x: -(minX + maxX) / 2, y: -(minY + maxY) / 2 };
  }, [coordinates]);

  function resetView() {
    setZoom(1);
    setOffset({ x: 0, y: 0 });
  }

  function onPointerDown(event: PointerEvent<SVGSVGElement>) {
    if (event.button !== 0) return;
    drag.current = { x: event.clientX, y: event.clientY, offsetX: offset.x, offsetY: offset.y };
    setDragging(true);
    event.currentTarget.setPointerCapture(event.pointerId);
  }

  function onPointerMove(event: PointerEvent<SVGSVGElement>) {
    if (!drag.current) return;
    setOffset({
      x: drag.current.offsetX + event.clientX - drag.current.x,
      y: drag.current.offsetY + event.clientY - drag.current.y,
    });
  }

  function onPointerUp() {
    drag.current = null;
    setDragging(false);
  }

  function onWheel(event: WheelEvent<SVGSVGElement>) {
    event.preventDefault();
    setZoom((current) => Math.max(0.35, Math.min(3, current * (event.deltaY < 0 ? 1.1 : 0.9))));
  }

  const hasWorld = environment !== undefined;
  const polygon = useMemo(polygonPoints, []);

  return (
    <section className="hex-view" aria-label="Interactive hexagonal environment view">
      <div className="hex-toolbar">
        <div className="hex-legend">
          <span className="legend-swatch" />
          {hasWorld ? "Authoritative patch geometry" : "Coordinate lattice"}
          <span className="legend-note">{coordinates.length} {hasWorld ? "patches supplied" : "preview cells"}</span>
        </div>
        <div className="hex-overlay-control">
          <label htmlFor="environment-overlay">COLOR BY</label>
          <select id="environment-overlay" value={overlay} onChange={(event) => setOverlay(event.target.value as EnvironmentOverlay)} disabled={!hasWorld}>
            <option value="none">No overlay</option>
            <option value="temperature">Temperature (K)</option>
            <option value="ph">pH</option>
            <option value="pressure">Pressure (Pa)</option>
          </select>
        </div>
        <div className="hex-controls">
          <button className="secondary icon-button" onClick={() => setZoom((value) => Math.max(0.35, value / 1.15))} aria-label="Zoom out">−</button>
          <span className="zoom-value">{Math.round(zoom * 100)}%</span>
          <button className="secondary icon-button" onClick={() => setZoom((value) => Math.min(3, value * 1.15))} aria-label="Zoom in">+</button>
          <button className="secondary reset-button" onClick={resetView}>Fit / reset</button>
        </div>
      </div>
      <div className={`hex-canvas${dragging ? " is-dragging" : ""}`}>
        {coordinates.length === 0 ? (
          <div className="hex-no-patches">The supplied environment contains no patch coordinates.</div>
        ) : (
          <svg
            viewBox="0 0 760 510"
            role="img"
            aria-label="Pointy-top axial hex map. Select a patch to inspect supplied environmental conditions and material inventory."
            onPointerDown={onPointerDown}
            onPointerMove={onPointerMove}
            onPointerUp={onPointerUp}
            onPointerCancel={onPointerUp}
            onWheel={onWheel}
          >
            <g transform={`translate(${380 + offset.x} ${255 + offset.y}) scale(${fit.scale * zoom}) translate(${fit.x} ${fit.y})`}>
              {coordinates.map((coordinate) => {
                const [x, y] = center(coordinate);
                const key = `${coordinate.q},${coordinate.r}`;
                const isSelected = selected.q === coordinate.q && selected.r === coordinate.r;
                return (
                  <g
                    key={hasWorld ? patchByCoordinate.get(key)?.patchId ?? key : key}
                    className={`hex-cell${isSelected ? " selected" : ""}`}
                    transform={`translate(${x} ${y})`}
                    onClick={() => setSelected(coordinate)}
                    role="button"
                    tabIndex={0}
                    aria-label={`Patch coordinate q ${coordinate.q}, r ${coordinate.r}`}
                    aria-pressed={isSelected}
                    onKeyDown={(event) => {
                      if (event.key === "Enter" || event.key === " ") {
                        event.preventDefault();
                        setSelected(coordinate);
                      }
                    }}
                  >
                    <polygon points={polygon} style={overlay === "none" ? undefined : { fill: overlayColor(patchByCoordinate.get(key)) }} />
                    <text x="0" y="-3">{coordinate.q},{coordinate.r}</text>
                  </g>
                );
              })}
            </g>
          </svg>
        )}
        <div className="canvas-hint">Drag to pan · Scroll to zoom · Select a patch</div>
      </div>
      {overlay !== "none" && hasWorld && (
        <div className="hex-overlay-legend">
          <span>{overlayDefinition[overlay].label}</span>
          <strong>{overlayMin === null ? "No values supplied" : `${overlayMin.toLocaleString(undefined, { maximumFractionDigits: 4 })} ${overlayDefinition[overlay].unit}`}</strong>
          <div className="overlay-gradient" />
          <strong>{overlayMax === null ? "—" : `${overlayMax.toLocaleString(undefined, { maximumFractionDigits: 4 })} ${overlayDefinition[overlay].unit}`}</strong>
          <small>Grey cells have no value for this field.</small>
        </div>
      )}
      <div className="hex-selection">
        <div><span className="selection-label">SELECTED COORDINATE</span><strong>({selected.q}, {selected.r})</strong></div>
        <div><span className="selection-label">TOPOLOGY</span><strong>Axial · pointy-top</strong></div>
        <div><span className="selection-label">PATCH STATE</span><strong className={hasWorld && selectedPatch ? "patch-loaded" : "not-loaded"}>{hasWorld ? selectedPatch ? "Loaded" : "Not in snapshot" : "Preview only"}</strong></div>
      </div>
      {hasWorld ? (
        <PatchInspector patch={selectedPatch} />
      ) : (
        <p className="hex-disclaimer">Geometry preview only. This lattice is not an initialized simulation world and contains no environmental or material data.</p>
      )}
    </section>
  );
}
