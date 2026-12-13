import { createSignal, onCleanup, onMount } from "solid-js";

export interface BootIntroProps {
  onDone: () => void;
}

/** Portado 1:1 desde crates/instalador/src/main.rs::in_mac */
function inMac(x: number, y: number): boolean {
  if (Math.abs(y) > 0.52) return false;

  // M : x ∈ [-1.50, -0.58]
  if (x >= -1.5 && x <= -0.58) {
    const lx = x + 1.04;
    if (Math.abs(lx) >= 0.28 && Math.abs(lx) <= 0.46) return true;
    const vy = -0.52 + Math.max(0, 0.42 - Math.abs(lx)) * 1.95;
    if (Math.abs(y - vy) <= 0.13 && Math.abs(lx) <= 0.38 && y <= 0.22) return true;
    return false;
  }

  // A : x ∈ [-0.38, 0.38]
  if (x >= -0.38 && x <= 0.38) {
    const lx = Math.abs(x);
    const t = (y + 0.52) / 1.04;
    const outer = 0.09 + t * 0.3;
    const inner = Math.max(0, outer - 0.16);
    if (lx <= outer && (lx >= inner || t < 0.16)) return true;
    if (y >= 0.04 && y <= 0.2 && lx <= outer - 0.04) return true;
    return false;
  }

  // C : x ∈ [0.58, 1.48]
  if (x >= 0.58 && x <= 1.48) {
    const cx = x - 1.05;
    const r = Math.hypot(cx * Math.sqrt(1.15), y);
    if (r >= 0.34 && r <= 0.52 && !(cx > 0.12 && Math.abs(y) < 0.23)) return true;
  }

  return false;
}

const W = 44;
const H = 16;
const BUF = new Uint8Array(W * H);

/** Portado 1:1 desde crates/instalador/src/main.rs::sample_mac_3d */
function sampleMac3d(angleY: number, tiltX: number, shimmer: number) {
  BUF.fill(0);
  const cosY = Math.cos(angleY);
  const sinY = Math.sin(angleY);
  const cosX = Math.cos(tiltX);
  const sinX = Math.sin(tiltX);

  const lx = -0.32;
  const ly = -0.42;
  const lz = 0.85;
  const halfDepth = 0.18;
  const camZ = 5.2;

  for (let py = 0; py < H; py++) {
    const ny = ((py + 0.5) / H) * 2 - 1;
    for (let px = 0; px < W; px++) {
      const nx = ((px + 0.5) / W) * 2 - 1;

      const rdX = nx * 1.78;
      const rdY = ny * 0.72;
      const rdZ = -camZ;
      const rlen = Math.hypot(rdX, rdY, rdZ);
      const rdx = rdX / rlen;
      const rdy = rdY / rlen;
      const rdz = rdZ / rlen;

      // Inversa X (-tiltX) luego Y (-angleY) para origen (0, 0, camZ)
      const oy1 = camZ * sinX;
      const oz1 = camZ * cosX;
      const ox2 = -oz1 * sinY;
      const oz2 = oz1 * cosY;

      const dy1 = rdy * cosX + rdz * sinX;
      const dz1 = -rdy * sinX + rdz * cosX;
      const dx2 = rdx * cosY - dz1 * sinY;
      const dz2 = rdx * sinY + dz1 * cosY;

      let tMin = 0;
      let tMax = 10;
      if (Math.abs(dz2) > 1e-6) {
        const t1 = (-halfDepth - oz2) / dz2;
        const t2 = (halfDepth - oz2) / dz2;
        tMin = Math.min(t1, t2);
        tMax = Math.max(t1, t2);
      } else if (Math.abs(oz2) > halfDepth) {
        continue;
      }
      if (tMax < 0) continue;
      const tStart = Math.max(0, tMin);

      const steps = 28;
      const dt = (tMax - tStart) / steps;
      let hitX = 0;
      let hitY = 0;
      let hitZ = 0;
      let isFace = false;
      let found = false;

      for (let s = 0; s <= steps; s++) {
        const t = tStart + dt * s;
        const hx = ox2 + dx2 * t;
        const hy = oy1 + dy1 * t;
        const hz = oz2 + dz2 * t;
        if (inMac(hx, hy)) {
          hitX = hx;
          hitY = hy;
          hitZ = hz;
          isFace = s === 0 && Math.abs(Math.abs(hz) - halfDepth) < 0.03;
          found = true;
          break;
        }
      }
      if (!found) continue;

      let nlx = 0;
      let nly = 0;
      let nlz = 1;
      if (isFace) {
        nlz = hitZ >= 0 ? 1 : -1;
      } else {
        const eps = 0.025;
        const gx = (inMac(hitX - eps, hitY) ? 1 : 0) - (inMac(hitX + eps, hitY) ? 1 : 0);
        const gy = (inMac(hitX, hitY - eps) ? 1 : 0) - (inMac(hitX, hitY + eps) ? 1 : 0);
        const gl = Math.hypot(gx, gy);
        if (gl > 1e-4) {
          nlx = gx / gl;
          nly = gy / gl;
          nlz = 0;
        }
      }

      const nx1 = nlx * cosY + nlz * sinY;
      const nz1 = -nlx * sinY + nlz * cosY;
      const ny2 = nly * cosX - nz1 * sinX;
      const nz2 = nly * sinX + nz1 * cosX;

      const diff = Math.max(0, nx1 * lx + ny2 * ly + nz2 * lz);
      const spec = Math.pow(diff, 5) * 0.35;
      let sweep = 0;
      if (shimmer > 0) {
        const dBand = Math.abs(hitX + hitY * 0.5 - (shimmer * 4.2 - 2.1));
        sweep = (1 - Math.min(1, dBand * 2.2)) * 0.25;
      }

      const base = isFace ? 0.38 + diff * 0.54 + spec + sweep : 0.16 + diff * 0.38 + spec * 0.5;
      const v = Math.round(Math.min(1, Math.max(0.14, base)) * 242);
      BUF[py * W + px] = Math.max(24, v);
    }
  }
}

export function BootIntro(props: BootIntroProps) {
  let canvasRef: HTMLCanvasElement | undefined;
  const [fading, setFading] = createSignal(false);

  const finish = () => {
    if (fading()) return;
    setFading(true);
    setTimeout(() => props.onDone(), 260);
  };

  onMount(() => {
    const canvas = canvasRef;
    if (!canvas) {
      props.onDone();
      return;
    }
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      props.onDone();
      return;
    }

    const cellW = 10;
    const cellH = 10;
    canvas.width = W * cellW;
    canvas.height = H * cellH;

    const spinMs = 920;
    const shimmerMs = 260;
    const holdMs = 140;
    const totalMs = spinMs + shimmerMs + holdMs;
    const start = performance.now();
    let raf = 0;

    const draw = (now: number) => {
      const elapsed = now - start;
      if (elapsed <= spinMs) {
        const t = Math.min(1, elapsed / spinMs);
        const eased = 1 - Math.pow(1 - t, 4);
        const angle = eased * Math.PI * 2;
        const tilt = Math.sin(t * Math.PI) * 0.16;
        sampleMac3d(angle, tilt, 0);
      } else if (elapsed <= spinMs + shimmerMs) {
        const s = (elapsed - spinMs) / shimmerMs;
        sampleMac3d(0, 0, s);
      } else {
        sampleMac3d(0, 0, 0);
      }

      ctx.clearRect(0, 0, canvas.width, canvas.height);
      for (let py = 0; py < H; py++) {
        for (let px = 0; px < W; px++) {
          const v = BUF[py * W + px];
          if (v === 0) continue;
          ctx.fillStyle = `rgb(${v},${v},${v})`;
          ctx.fillRect(px * cellW, py * cellH, cellW - 1, cellH - 1);
        }
      }

      if (elapsed < totalMs) {
        raf = requestAnimationFrame(draw);
      } else {
        finish();
      }
    };

    raf = requestAnimationFrame(draw);

    const onSkip = () => finish();
    window.addEventListener("keydown", onSkip, { once: true });
    onCleanup(() => {
      cancelAnimationFrame(raf);
      window.removeEventListener("keydown", onSkip);
    });
  });

  return (
    <div
      class="boot-intro"
      classList={{ fading: fading() }}
      onClick={finish}
      role="presentation"
    >
      <div class="boot-center">
        <canvas ref={canvasRef} class="boot-canvas" />
        <div class="boot-sub">macdots · Arch / CachyOS + Hyprland</div>
      </div>
    </div>
  );
}
