import { useMemo, useRef, useState } from "react";
import type { PointerEvent, WheelEvent } from "react";

type Coordinate = { q: number; r: number };

const PREVIEW_RADIUS = 4;
const CENTER_DISTANCE = 48;
const HEX_RADIUS = CENTER_DISTANCE / Math.sqrt(3);

function coordinates(radius: number): Coordinate[] {
  const result: Coordinate[] = [];
  for (let q = -radius; q <= radius; q += 1) {
    for (let r = Math.max(-radius, -q - radius); r <= Math.min(radius, -q + radius); r += 1) {
      result.push({ q, r });
    }
  }
  return result;
}

function center({ q, r }: Coordinate): [number, number] {
  return [
    CENTER_DISTANCE * (q + r / 2),
    -CENTER_DISTANCE * (Math.sqrt(3) / 2) * r,
  ];
}

function points(x: number, y: number): string {
  return Array.from({ length: 6 }, (_, index) => {
    const angle = ((index * 60 - 90) * Math.PI) / 180;
    return `${x + HEX_RADIUS * Math.cos(angle)},${y + HEX_RADIUS * Math.sin(angle)}`;
  }).join(" ");
}

export default function HexWorldView() {
  const patches = useMemo(() => coordinates(PREVIEW_RADIUS), []);
  const [selected, setSelected] = useState<Coordinate>({ q: 0, r: 0 });
  const [zoom, setZoom] = useState(1);
  const [offset, setOffset] = useState({ x: 0, y: 0 });
  const drag = useRef<{ x: number; y: number; offsetX: number; offsetY: number } | null>(null);
  const [dragging, setDragging] = useState(false);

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

  function onPointerMove(event: React.PointerEvent<SVGSVGElement>) {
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
    setZoom((current) => Math.max(0.55, Math.min(2.2, current * (event.deltaY < 0 ? 1.1 : 0.9))));
  }

  return (
    <section className="hex-view" aria-label="Interactive hexagonal geometry preview">
      <div className="hex-toolbar">
        <div className="hex-legend"><span className="legend-swatch" /> Coordinate lattice <span className="legend-note">61 geometry cells</span></div>
        <div className="hex-controls">
          <button className="secondary icon-button" onClick={() => setZoom((value) => Math.max(0.55, value / 1.15))} aria-label="Zoom out">−</button>
          <span className="zoom-value">{Math.round(zoom * 100)}%</span>
          <button className="secondary icon-button" onClick={() => setZoom((value) => Math.min(2.2, value * 1.15))} aria-label="Zoom in">+</button>
          <button className="secondary reset-button" onClick={resetView}>Reset view</button>
        </div>
      </div>
      <div className={`hex-canvas${dragging ? " is-dragging" : ""}`}>
        <svg
          viewBox="0 0 760 510"
          role="img"
          aria-label="Finite pointy-top axial hex coordinate lattice. Select a cell to inspect its q and r coordinates; drag to pan and use the wheel to zoom."
          onPointerDown={onPointerDown}
          onPointerMove={onPointerMove}
          onPointerUp={onPointerUp}
          onPointerCancel={onPointerUp}
          onWheel={onWheel}
        >
          <g transform={`translate(${380 + offset.x} ${255 + offset.y}) scale(${zoom})`}>
            {patches.map((coordinate) => {
              const [x, y] = center(coordinate);
              const isSelected = selected.q === coordinate.q && selected.r === coordinate.r;
              return (
                <g
                  key={`${coordinate.q},${coordinate.r}`}
                  className={`hex-cell${isSelected ? " selected" : ""}`}
                  transform={`translate(${x} ${y})`}
                  onClick={() => setSelected(coordinate)}
                  role="button"
                  tabIndex={0}
                  aria-label={`Coordinate q ${coordinate.q}, r ${coordinate.r}`}
                  aria-pressed={isSelected}
                  onKeyDown={(event) => {
                    if (event.key === "Enter" || event.key === " ") {
                      event.preventDefault();
                      setSelected(coordinate);
                    }
                  }}
                >
                  <polygon points={points(0, 0)} />
                  <text x="0" y="-3">{coordinate.q},{coordinate.r}</text>
                </g>
              );
            })}
          </g>
        </svg>
        <div className="canvas-hint">Drag to pan · Scroll to zoom · Select a patch</div>
      </div>
      <div className="hex-selection">
        <div><span className="selection-label">SELECTED COORDINATE</span><strong>({selected.q}, {selected.r})</strong></div>
        <div><span className="selection-label">TOPOLOGY</span><strong>Axial · pointy-top</strong></div>
        <div><span className="selection-label">PATCH STATE</span><strong className="not-loaded">Not loaded</strong></div>
      </div>
      <p className="hex-disclaimer">Geometry preview only. These cells validate the spatial presentation and coordinate mapping; they are not initialized simulation patches and contain no environmental or material data.</p>
    </section>
  );
}
