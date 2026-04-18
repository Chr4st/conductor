import { Component, createSignal } from "solid-js";
import SplitLayout from "./components/SplitLayout";
import TaskInput from "./components/TaskInput";

const App: Component = () => {
  const [activeSession, setActiveSession] = createSignal<string | null>(null);

  return (
    <div style={{
      display: "flex",
      "flex-direction": "column",
      height: "100vh",
      background: "var(--bg-primary)",
    }}>
      <header style={{
        display: "flex",
        "align-items": "center",
        "justify-content": "space-between",
        padding: "8px 16px",
        background: "var(--bg-secondary)",
        "border-bottom": "1px solid var(--border)",
        "min-height": "40px",
      }}>
        <div style={{ display: "flex", "align-items": "center", gap: "8px" }}>
          <span style={{ "font-weight": "700", "font-size": "14px" }}>
            Conductor
          </span>
          <span style={{
            "font-size": "11px",
            color: "var(--text-secondary)",
            padding: "2px 6px",
            background: "var(--bg-tertiary)",
            "border-radius": "4px",
          }}>
            v0.1.0
          </span>
        </div>
        <div style={{
          display: "flex",
          gap: "12px",
          "font-size": "11px",
          color: "var(--text-secondary)",
        }}>
          <span style={{ color: "var(--accent-claude)" }}>Claude</span>
          <span style={{ color: "var(--accent-gemma)" }}>Gemma</span>
          <span style={{ color: "var(--accent-codex)" }}>Codex</span>
        </div>
      </header>

      <main style={{ flex: 1, overflow: "hidden" }}>
        <SplitLayout />
      </main>

      <TaskInput />
    </div>
  );
};

export default App;
