import { Component, createSignal, onMount, For } from "solid-js";
import { invoke } from "@tauri-apps/api/core";

interface ModelEntry {
  id: string;
  name: string;
  provider: string;
  role: string;
  available: boolean;
  cost_per_1k_input: number;
}

const Dashboard: Component = () => {
  const [models, setModels] = createSignal<ModelEntry[]>([]);
  const [tokensUsed, setTokensUsed] = createSignal({ input: 0, output: 0, cost: 0 });

  onMount(async () => {
    try {
      const result = await invoke<ModelEntry[]>("list_models");
      setModels(result);
    } catch (e) {
      console.error("Failed to list models:", e);
    }
  });

  const costLabel = (m: ModelEntry) =>
    m.cost_per_1k_input === 0 ? "CLI ($0)" : `$${m.cost_per_1k_input}/1k`;

  return (
    <div style={{
      display: "flex",
      "flex-direction": "column",
      background: "var(--bg-secondary)",
      "border-left": "1px solid var(--border)",
      overflow: "hidden",
    }}>
      <div style={{
        padding: "12px",
        "border-bottom": "1px solid var(--border)",
      }}>
        <h3 style={{ "font-size": "12px", "font-weight": "600", "margin-bottom": "8px" }}>
          Models
        </h3>
        <For each={models()}>
          {(m) => (
            <div style={{
              display: "flex",
              "justify-content": "space-between",
              "align-items": "center",
              padding: "6px 0",
              "font-size": "11px",
              "border-bottom": "1px solid var(--bg-tertiary)",
            }}>
              <div style={{ display: "flex", "align-items": "center", gap: "6px" }}>
                <span style={{
                  width: "6px",
                  height: "6px",
                  "border-radius": "50%",
                  background: m.available ? "#50fa7b" : "#ff5555",
                  display: "inline-block",
                }} />
                <div>
                  <div style={{ "font-weight": "500" }}>{m.name}</div>
                  <div style={{ color: "var(--text-secondary)", "font-size": "10px" }}>
                    {m.role}
                  </div>
                </div>
              </div>
              <span style={{
                color: "var(--text-secondary)",
                "font-size": "10px",
              }}>
                {costLabel(m)}
              </span>
            </div>
          )}
        </For>
      </div>

      <div style={{ padding: "12px", "border-bottom": "1px solid var(--border)" }}>
        <h3 style={{ "font-size": "12px", "font-weight": "600", "margin-bottom": "8px" }}>
          Token Usage
        </h3>
        <div style={{ "font-size": "11px", color: "var(--text-secondary)" }}>
          <div style={{ display: "flex", "justify-content": "space-between", padding: "4px 0" }}>
            <span>Input tokens</span>
            <span>{tokensUsed().input.toLocaleString()}</span>
          </div>
          <div style={{ display: "flex", "justify-content": "space-between", padding: "4px 0" }}>
            <span>Output tokens</span>
            <span>{tokensUsed().output.toLocaleString()}</span>
          </div>
          <div style={{
            display: "flex",
            "justify-content": "space-between",
            padding: "4px 0",
            "font-weight": "600",
            color: "var(--text-primary)",
          }}>
            <span>Est. cost</span>
            <span>${tokensUsed().cost.toFixed(4)}</span>
          </div>
        </div>
      </div>

      <div style={{ padding: "12px", flex: 1, overflow: "auto" }}>
        <h3 style={{ "font-size": "12px", "font-weight": "600", "margin-bottom": "8px" }}>
          Session History
        </h3>
        <div style={{
          "font-size": "11px",
          color: "var(--text-secondary)",
          "font-style": "italic",
        }}>
          No sessions yet
        </div>
      </div>
    </div>
  );
};

export default Dashboard;
