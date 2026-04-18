import { Component } from "solid-js";
import TerminalPane from "./TerminalPane";
import Dashboard from "./Dashboard";

const SplitLayout: Component = () => {
  return (
    <div style={{
      display: "grid",
      "grid-template-columns": "1fr 1fr 1fr 320px",
      "grid-template-rows": "1fr",
      height: "100%",
      gap: "1px",
      background: "var(--border)",
    }}>
      <TerminalPane
        title="Claude — Reasoning"
        provider="anthropic"
        accentColor="var(--accent-claude)"
      />
      <TerminalPane
        title="Gemma — Implementation"
        provider="ollama"
        accentColor="var(--accent-gemma)"
      />
      <TerminalPane
        title="Codex — Review"
        provider="openai"
        accentColor="var(--accent-codex)"
      />
      <Dashboard />
    </div>
  );
};

export default SplitLayout;
