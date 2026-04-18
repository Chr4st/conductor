import { Component, createSignal, createEffect, onMount, onCleanup } from "solid-js";
import { listen } from "@tauri-apps/api/event";

interface Props {
  title: string;
  provider: string;
  accentColor: string;
}

interface StreamPayload {
  task_id: string;
  text: string;
  done: boolean;
  model?: string;
  error?: string;
}

const TerminalPane: Component<Props> = (props) => {
  let containerRef: HTMLDivElement | undefined;
  const [output, setOutput] = createSignal<string>("");
  const [status, setStatus] = createSignal<"idle" | "streaming" | "done" | "error">("idle");
  const [errorMsg, setErrorMsg] = createSignal<string | null>(null);

  createEffect(() => {
    output();
    if (containerRef) {
      containerRef.scrollTop = containerRef.scrollHeight;
    }
  });

  onMount(async () => {
    const unlisten = await listen<StreamPayload>(
      `stream-${props.provider}`,
      (event) => {
        const { text, done, error } = event.payload;

        if (error) {
          setErrorMsg(error);
          setStatus("error");
          return;
        }

        if (text) {
          setOutput((prev) => prev + text);
          setStatus("streaming");
        }

        if (done) {
          setStatus("done");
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
            : status() === "error"
              ? "#f5555522"
              : "var(--bg-tertiary)",
          color: status() === "streaming"
            ? props.accentColor
            : status() === "error"
              ? "#f55555"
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
        {errorMsg() ? (
          <span style={{ color: "#f55555" }}>Error: {errorMsg()}</span>
        ) : output() ? (
          output()
        ) : (
          <span style={{ color: "var(--text-secondary)", "font-style": "italic" }}>
            Waiting for task...
          </span>
        )}
      </div>
    </div>
  );
};

export default TerminalPane;
