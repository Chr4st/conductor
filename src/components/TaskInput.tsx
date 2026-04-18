import { Component, createSignal } from "solid-js";
import { invoke } from "@tauri-apps/api/core";

const TaskInput: Component = () => {
  const [prompt, setPrompt] = createSignal("");
  const [selectedModel, setSelectedModel] = createSignal<string | null>(null);
  const [lastRouting, setLastRouting] = createSignal<string | null>(null);

  const handleSubmit = async () => {
    const text = prompt().trim();
    if (!text) return;

    try {
      const result = await invoke<{
        task_id: string;
        routed_to: string;
        reason: string;
        complexity: number;
      }>("submit_task", {
        input: {
          prompt: text,
          force_provider: selectedModel(),
        },
      });

      setLastRouting(`→ ${result.routed_to} (${result.reason})`);
      setPrompt("");
    } catch (e) {
      console.error("Submit failed:", e);
    }
  };

  const handleKeyDown = (e: KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      handleSubmit();
    }
  };

  return (
    <div style={{
      display: "flex",
      "flex-direction": "column",
      background: "var(--bg-secondary)",
      "border-top": "1px solid var(--border)",
    }}>
      {lastRouting() && (
        <div style={{
          padding: "4px 16px",
          "font-size": "10px",
          color: "var(--text-secondary)",
          background: "var(--bg-tertiary)",
        }}>
          {lastRouting()}
        </div>
      )}
      <div style={{
        display: "flex",
        "align-items": "center",
        gap: "8px",
        padding: "8px 12px",
      }}>
        <select
          value={selectedModel() ?? "auto"}
          onInput={(e) => {
            const val = e.currentTarget.value;
            setSelectedModel(val === "auto" ? null : val);
          }}
          style={{
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-primary)",
            "border-radius": "var(--radius)",
            padding: "6px 8px",
            "font-size": "12px",
            cursor: "pointer",
          }}
        >
          <option value="auto">Auto-route</option>
          <option value="claude">Claude</option>
          <option value="gemma">Gemma</option>
          <option value="codex">Codex</option>
        </select>

        <input
          type="text"
          placeholder="Describe a task..."
          value={prompt()}
          onInput={(e) => setPrompt(e.currentTarget.value)}
          onKeyDown={handleKeyDown}
          style={{
            flex: 1,
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-primary)",
            "border-radius": "var(--radius)",
            padding: "8px 12px",
            "font-size": "13px",
            outline: "none",
          }}
        />

        <button
          onClick={handleSubmit}
          style={{
            background: "var(--accent-claude)",
            color: "white",
            border: "none",
            "border-radius": "var(--radius)",
            padding: "8px 16px",
            "font-size": "12px",
            "font-weight": "600",
            cursor: "pointer",
          }}
        >
          Send
        </button>
      </div>
    </div>
  );
};

export default TaskInput;
