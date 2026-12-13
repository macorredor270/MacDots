export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

interface WasmExports {
  memory: WebAssembly.Memory;
  compute_dwindle: (
    count: number,
    width: number,
    height: number,
    gapsOut: number,
    gapsIn: number,
  ) => number;
  eval_bezier: (t: number, x1: number, y1: number, x2: number, y2: number) => number;
}

let wasmInstance: WasmExports | null = null;
let wasmStatus: "wasm" | "ts" = "ts";

export function getEngineBackend(): "wasm" | "ts" {
  return wasmStatus;
}

/** Intenta cargar el binario Rust/WASM si está compilado en /dwindle_engine.wasm */
export async function initDwindleEngine(): Promise<"wasm" | "ts"> {
  try {
    const res = await fetch("/dwindle_engine.wasm");
    if (!res.ok) return "ts";
    const ct = res.headers.get("content-type") ?? "";
    if (ct.includes("text/html")) return "ts";
    const bytes = await res.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes);
    wasmInstance = instance.exports as unknown as WasmExports;
    wasmStatus = "wasm";
    return "wasm";
  } catch {
    return "ts";
  }
}

export function computeDwindle(
  count: number,
  width: number,
  height: number,
  gapsOut: number,
  gapsIn: number,
): Rect[] {
  const n = Math.min(Math.max(0, count), 16);
  if (n === 0) return [];

  if (wasmInstance) {
    const ptr = wasmInstance.compute_dwindle(n, width, height, gapsOut, gapsIn);
    const f32 = new Float32Array(wasmInstance.memory.buffer, ptr, n * 4);
    const rects: Rect[] = [];
    for (let i = 0; i < n; i++) {
      rects.push({
        x: f32[i * 4],
        y: f32[i * 4 + 1],
        w: f32[i * 4 + 2],
        h: f32[i * 4 + 3],
      });
    }
    return rects;
  }

  // Fallback 1:1 con rust-engine/src/lib.rs
  const out: Rect[] = [];
  let cur: Rect = {
    x: gapsOut,
    y: gapsOut,
    w: Math.max(0, width - gapsOut * 2),
    h: Math.max(0, height - gapsOut * 2),
  };

  for (let i = 0; i < n; i++) {
    if (i === n - 1) {
      out.push(cur);
      break;
    }
    if (cur.w >= cur.h) {
      const half = (cur.w - gapsIn) * 0.5;
      out.push({ x: cur.x, y: cur.y, w: half, h: cur.h });
      cur = { x: cur.x + half + gapsIn, y: cur.y, w: cur.w - half - gapsIn, h: cur.h };
    } else {
      const half = (cur.h - gapsIn) * 0.5;
      out.push({ x: cur.x, y: cur.y, w: cur.w, h: half });
      cur = { x: cur.x, y: cur.y + half + gapsIn, w: cur.w, h: cur.h - half - gapsIn };
    }
  }
  return out;
}

export function evalBezier(t: number, x1: number, y1: number, x2: number, y2: number): number {
  if (wasmInstance) {
    return wasmInstance.eval_bezier(t, x1, y1, x2, y2);
  }
  if (t <= 0) return 0;
  if (t >= 1) return 1;
  let u = t;
  for (let i = 0; i < 6; i++) {
    const inv = 1 - u;
    const x = 3 * inv * inv * u * x1 + 3 * inv * u * u * x2 + u * u * u;
    const dx = 3 * inv * inv * x1 + 6 * inv * u * (x2 - x1) + 3 * u * u * (1 - x2);
    if (Math.abs(dx) < 1e-6) break;
    u = Math.min(1, Math.max(0, u - (x - t) / dx));
  }
  const inv = 1 - u;
  return 3 * inv * inv * u * y1 + 3 * inv * u * u * y2 + u * u * u;
}
