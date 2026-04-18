import { Component, createSignal, onMount, onCleanup } from "solid-js";
import { listen } from "@tauri-apps/api/event";

interface Props {
  title: string;
  provider: string;
  accentColor: string;
}

const TerminalPane: Component<Props> = (props) => {
  let containerRef: HTMLDivElement | undefined;
  const [output, setOutput] = createSignal<string>("");
  const [status, setStatus] = createSignal<"idle" | "streaming" | "done">("idle");

  onMount(async () => {
    // Listen for streaming chunks from this provider
    const unlisten = await listen<{ text: string; done: boolean }>(
      `stream-${props.provider}`,
      (event) => {
        if (event.payload.text) {
          setOutput((prev) => prev + event.payload.text);
        }
        if (event.payload.done) {
          setStatus("done");
        } else {
          setStatus("streaming");
        }
      }
    );

    onCleanup(() => unlisten());
  });

  return (
    <div style={{
      display: "flex",
      "flex-direction": "column",
      background: "var(--bg-primary)",
      overflow: "hidden",
    }}>
      <div style={{
        display: "flex",
        "align-items": "center",
        "justify-content": "space-between",
        padding: "6px 12px",
        background: "var(--bg-secondary)",
        "border-bottom": `2px solid ${props.accentColor}`,
        "min-height": "32px",
      }}>
        <span style={{
          "font-size": "12px",
          "font-weight": "600",
          color: props.accentColor,
        }}>
          {props.title}
        </span>
        <span style={{
          "font-size": "10px",
          padding: "1px 6px",
          "border-radius": "3px",
          background: status() === "streaming"
            ? props.accentColor + "22"
            : "var(--bg-tertiary)",
          color: status() === "streaming"
            ? props.accentColor
            : "var(--text-secondary)",
        }}>
          {status()}
        </span>
      </div>

      <div
        ref={containerRef}
        style={{
          flex: 1,
          padding: "12px",
          "font-family": "'SF Mono', 'Fira Code', 'Cascadia Code', monospace",
          "font-size": "13px",
          "line-height": "1.5",
          "overflow-y": "auto",
          "white-space": "pre-wrap",
          "word-break": "break-word",
          color: "var(--text-primary)",
        }}
      >
        {output() || (
          <span style={{ color: "var(--text-secondary)", "font-style": "italic" }}>
            Waiting for task...
          </span>
        )}
      </div>
    </div>
  );
};

export default TerminalPane;
