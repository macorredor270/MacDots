import { createMemo, createSignal, Show } from "solid-js";
import hljs from "highlight.js/lib/core";
import lua from "highlight.js/lib/languages/lua";
import css from "highlight.js/lib/languages/css";
import bash from "highlight.js/lib/languages/bash";
import ini from "highlight.js/lib/languages/ini";
import { Check, Copy } from "./Icons";

hljs.registerLanguage("lua", lua);
hljs.registerLanguage("css", css);
hljs.registerLanguage("bash", bash);
hljs.registerLanguage("ini", ini);

export interface CodeBlockProps {
  title?: string;
  lang: "lua" | "css" | "bash" | "ini";
  langLabel?: string;
  code: string;
}

export function CodeBlock(props: CodeBlockProps) {
  const [copied, setCopied] = createSignal(false);

  const html = createMemo(() => {
    try {
      return hljs.highlight(props.code, { language: props.lang }).value;
    } catch {
      return props.code;
    }
  });

  const copy = () => {
    navigator.clipboard?.writeText(props.code).catch(() => {});
    setCopied(true);
    setTimeout(() => setCopied(false), 1600);
  };

  return (
    <div class="hljs-panel">
      <Show when={props.title}>
        <div class="hljs-bar">
          <span class="hljs-title">{props.title}</span>
          <div class="hljs-bar-right">
            <Show when={props.langLabel}>
              <span class="hljs-lang">{props.langLabel}</span>
            </Show>
            <button class="hljs-copy" onClick={copy} aria-label="Copiar código">
              <Show when={copied()} fallback={<><Copy size={13} /><span>Copiar</span></>}>
                <Check size={13} /><span>Copiado</span>
              </Show>
            </button>
          </div>
        </div>
      </Show>
      <pre class="hljs-pre">
        {/* eslint-disable-next-line solid/no-innerhtml */}
        <code class="hljs" innerHTML={html()} />
      </pre>
    </div>
  );
}
