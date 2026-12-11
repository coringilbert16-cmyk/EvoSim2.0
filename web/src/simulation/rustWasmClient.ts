import type { RendererProjection } from "./types";

interface WasmExports {
  memory: WebAssembly.Memory;
  evosim_initialize: () => number;
  evosim_step: () => number;
  evosim_projection_ptr: () => number;
  evosim_projection_len: () => number;
  evosim_error_ptr: () => number;
  evosim_error_len: () => number;
}

export class RustWasmClient {
  private constructor(private readonly wasm: WasmExports) {}

  static async create(): Promise<RustWasmClient> {
    const response = await fetch("/evosim_core.wasm");
    if (!response.ok) {
      throw new Error(`Rust engine module could not be loaded (HTTP ${response.status}). Run the web build or dev command so the WASM artifact is generated.`);
    }
    const bytes = await response.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    const exports = instance.exports as unknown as WasmExports;
    if (!(exports.memory instanceof WebAssembly.Memory)
      || typeof exports.evosim_initialize !== "function"
      || typeof exports.evosim_step !== "function") {
      throw new Error("The downloaded WebAssembly module does not expose the EvoSim bridge contract.");
    }
    return new RustWasmClient(exports);
  }

  async initialize(): Promise<RendererProjection> {
    this.check(this.wasm.evosim_initialize());
    return this.readProjection();
  }

  async step(): Promise<RendererProjection> {
    this.check(this.wasm.evosim_step());
    return this.readProjection();
  }

  private check(status: number): void {
    if (status === 0) return;
    const pointer = this.wasm.evosim_error_ptr();
    const length = this.wasm.evosim_error_len();
    const message = new TextDecoder().decode(new Uint8Array(this.wasm.memory.buffer, pointer, length));
    throw new Error(message || "The Rust engine bridge reported an unspecified error.");
  }

  private readProjection(): RendererProjection {
    const pointer = this.wasm.evosim_projection_ptr();
    const length = this.wasm.evosim_projection_len();
    const bytes = new Uint8Array(this.wasm.memory.buffer, pointer, length);
    return JSON.parse(new TextDecoder().decode(bytes)) as RendererProjection;
  }
}
