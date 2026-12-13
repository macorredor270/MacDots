import { defineConfig, type Plugin } from "vite";
import solidPlugin from "vite-plugin-solid";
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import path from "node:path";

/**
 * Plugin Vite opcional: en desarrollo local (`npm run dev`), si existe
 * `../target/release/shell-core`, transmite el JSON real de Rust por SSE
 * en `/api/shell-stream` para ver CPU, Temp, RAM, Vol, Red y Workspaces reales.
 */
function shellCoreBridge(): Plugin {
  return {
    name: "typetest-shell-core-bridge",
    configureServer(server) {
      server.middlewares.use("/api/shell-stream", (_req, res) => {
        const bin = path.resolve(process.cwd(), "../target/release/shell-core");
        if (!existsSync(bin)) {
          res.statusCode = 404;
          res.end("shell-core not built");
          return;
        }
        res.writeHead(200, {
          "Content-Type": "text/event-stream",
          "Cache-Control": "no-cache",
          Connection: "keep-alive",
        });

        const child = spawn(bin, [], { stdio: ["ignore", "pipe", "ignore"] });
        let buf = "";
        child.stdout.on("data", (chunk: Buffer) => {
          buf += chunk.toString("utf8");
          let nl = buf.indexOf("\n");
          while (nl !== -1) {
            const line = buf.slice(0, nl).trim();
            buf = buf.slice(nl + 1);
            if (line) res.write(`data: ${line}\n\n`);
            nl = buf.indexOf("\n");
          }
        });

        const cleanup = () => {
          try {
            child.kill();
          } catch {
            // ignore
          }
        };
        res.on("close", cleanup);
        child.on("exit", () => res.end());
      });
    },
  };
}

export default defineConfig({
  plugins: [solidPlugin(), shellCoreBridge()],
  css: {
    preprocessorOptions: {
      scss: {
        api: "modern-compiler",
      },
    },
  },
  build: {
    target: "esnext",
    cssMinify: true,
    minify: "esbuild",
  },
});
