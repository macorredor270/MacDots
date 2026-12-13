const cache = new Map<string, string>();

/**
 * Pre-difumina el fondo UNA sola vez en un canvas offscreen (tarda ~6 ms una vez)
 * para replicar el Liquid Glass blur de Hyprland sin usar backdrop-filter por frame.
 */
export function getBlurredWallpaper(src: string): Promise<string> {
  const hit = cache.get(src);
  if (hit) return Promise.resolve(hit);

  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = "anonymous";
    img.onload = () => {
      try {
        // Resolución media (960px ancho): blur idéntico al ojo, 4× menos VRAM y más rápido
        const w = 960;
        const h = Math.round((img.naturalHeight / img.naturalWidth) * w) || 540;
        const canvas = document.createElement("canvas");
        canvas.width = w;
        canvas.height = h;
        const ctx = canvas.getContext("2d");
        if (!ctx) {
          resolve(src);
          return;
        }
        ctx.filter = "blur(18px) saturate(135%) contrast(104%) brightness(92%)";
        // Overscan de 28px para evitar bordes oscuros por el kernel del blur
        ctx.drawImage(img, -28, -28, w + 56, h + 56);
        const url = canvas.toDataURL("image/jpeg", 0.88);
        cache.set(src, url);
        resolve(url);
      } catch {
        resolve(src);
      }
    };
    img.onerror = () => resolve(src);
    img.src = src;
  });
}
