//! Motor de layout Dwindle (estilo Hyprland) + evaluador Cubic Bezier en Rust puro.
//! Compilable a `wasm32-unknown-unknown` sin dependencias externas (`npm run build:wasm`).

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

const MAX_WINDOWS: usize = 16;
static mut OUTPUT_RECTS: [Rect; MAX_WINDOWS] = [Rect {
    x: 0.0,
    y: 0.0,
    w: 0.0,
    h: 0.0,
}; MAX_WINDOWS];

/// Calcula el layout Dwindle de `count` ventanas dentro de `[0, 0, width, height]`
/// con `gaps_out` y `gaps_in`, devolviendo los rectángulos en `out`.
pub fn compute_dwindle_slice(
    count: usize,
    width: f32,
    height: f32,
    gaps_out: f32,
    gaps_in: f32,
    out: &mut [Rect],
) -> usize {
    let n = count.min(out.len());
    if n == 0 {
        return 0;
    }

    let mut cur = Rect {
        x: gaps_out,
        y: gaps_out,
        w: (width - gaps_out * 2.0).max(0.0),
        h: (height - gaps_out * 2.0).max(0.0),
    };

    for i in 0..n {
        if i == n - 1 {
            out[i] = cur;
            break;
        }
        // Dwindle: divide por el eje más largo (alternando horizontal/vertical)
        if cur.w >= cur.h {
            let half = (cur.w - gaps_in) * 0.5;
            out[i] = Rect {
                x: cur.x,
                y: cur.y,
                w: half,
                h: cur.h,
            };
            cur = Rect {
                x: cur.x + half + gaps_in,
                y: cur.y,
                w: cur.w - half - gaps_in,
                h: cur.h,
            };
        } else {
            let half = (cur.h - gaps_in) * 0.5;
            out[i] = Rect {
                x: cur.x,
                y: cur.y,
                w: cur.w,
                h: half,
            };
            cur = Rect {
                x: cur.x,
                y: cur.y + half + gaps_in,
                w: cur.w,
                h: cur.h - half - gaps_in,
            };
        }
    }

    n
}

/// Evalúa la curva cubic-bezier(x1, y1, x2, y2) en `t` mediante Newton-Raphson.
#[no_mangle]
pub extern "C" fn eval_bezier(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let mut u = t;
    for _ in 0..6 {
        let inv = 1.0 - u;
        let x = 3.0 * inv * inv * u * x1 + 3.0 * inv * u * u * x2 + u * u * u;
        let dx = 3.0 * inv * inv * x1 + 6.0 * inv * u * (x2 - x1) + 3.0 * u * u * (1.0 - x2);
        if dx.abs() < 1e-6 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0.0, 1.0);
    }
    let inv = 1.0 - u;
    3.0 * inv * inv * u * y1 + 3.0 * inv * u * u * y2 + u * u * u
}

/// Punto de entrada C/WASM: rellena el buffer estático y devuelve el puntero a los `Rect` (f32 x 4).
#[no_mangle]
pub extern "C" fn compute_dwindle(
    count: u32,
    width: f32,
    height: f32,
    gaps_out: f32,
    gaps_in: f32,
) -> *const Rect {
    unsafe {
        let buf = core::ptr::addr_of_mut!(OUTPUT_RECTS);
        compute_dwindle_slice(count as usize, width, height, gaps_out, gaps_in, &mut *buf);
        (*buf).as_ptr()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_window_fills_area() {
        let mut rects = [Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 }; 4];
        let n = compute_dwindle_slice(1, 1000.0, 600.0, 8.0, 4.0, &mut rects);
        assert_eq!(n, 1);
        assert_eq!(rects[0], Rect { x: 8.0, y: 8.0, w: 984.0, h: 584.0 });
    }

    #[test]
    fn three_windows_dwindle_split() {
        let mut rects = [Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 }; 4];
        let n = compute_dwindle_slice(3, 1000.0, 600.0, 10.0, 10.0, &mut rects);
        assert_eq!(n, 3);
        // 1ª ventana mitad izquierda
        assert!((rects[0].w - 485.0).abs() < 0.01);
        assert!((rects[0].h - 580.0).abs() < 0.01);
        // 2ª y 3ª apiladas verticalmente en la mitad derecha (485 < 580)
        assert!((rects[1].w - 485.0).abs() < 0.01);
        assert!((rects[1].h - 285.0).abs() < 0.01);
        assert!((rects[2].y - (10.0 + 285.0 + 10.0)).abs() < 0.01);
    }

    #[test]
    fn fluid_bezier_endpoints_and_midpoint() {
        assert_eq!(eval_bezier(0.0, 0.16, 1.0, 0.30, 1.0), 0.0);
        assert_eq!(eval_bezier(1.0, 0.16, 1.0, 0.30, 1.0), 1.0);
        let mid = eval_bezier(0.5, 0.16, 1.0, 0.30, 1.0);
        assert!(mid > 0.85 && mid < 0.99);
    }
}
