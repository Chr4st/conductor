import { Component, createSignal, createEffect, onMount, For, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";

interface SkillInfo {
  id: string;
  name: string;
  description: string;
  kind: string;
}

interface Props {
  contextFiles?: () => string[];
  repoPath?: () => string | null;
}

const TaskInput: Component<Props> = (props) => {
  const [prompt, setPrompt] = createSignal("");
  const [selectedModel, setSelectedModel] = createSignal<string | null>(null);
  const [lastRouting, setLastRouting] = createSignal<string | null>(null);
  const [error, setError] = createSignal<string | null>(null);
  const [skills, setSkills] = createSignal<SkillInfo[]>([]);
  const [filteredSkills, setFilteredSkills] = createSignal<SkillInfo[]>([]);
  const [showAutocomplete, setShowAutocomplete] = createSignal(false);

  onMount(async () => {
    try {
      const result = await invoke<SkillInfo[]>("list_skills");
      setSkills(result);
    } catch {
      // skills unavailable — not critical
    }
  });

  createEffect(() => {
    const text = prompt();
    if (text.startsWith("/") && text.length > 1) {
      const query = text.slice(1).toLowerCase();
      const matches = skills().filter(
        (s) =>
          s.name.toLowerCase().includes(query) ||
          s.id.toLowerCase().includes(query)
      );
      setFilteredSkills(matches.slice(0, 8));
      setShowAutocomplete(matches.length > 0);
    } else {
      setShowAutocomplete(false);
    }
  });

  const selectSkill = (skill: SkillInfo) => {
    setPrompt(`/${skill.name} `);
    setShowAutocomplete(false);
  };

  const handleSubmit = async () => {
    const text = prompt().trim();
    if (!text) return;
    setError(null);
    setShowAutocomplete(false);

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
          context_files: props.contextFiles?.() ?? [],
          repo_path: props.repoPath?.() ?? null,
        },
      });

      setLastRouting(`→ ${result.routed_to} (${result.reason})`);
      setPrompt("");
    } catch (e) {
      setError(String(e));
    }
  };

  const handleKeyDown = (e: KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      handleSubmit();
    }
    if (e.key === "Escape") {
      setShowAutocomplete(false);
    }
  };

  return (
    <div style={{
      display: "flex",
      "flex-direction": "column",
      background: "var(--bg-secondary)",
      "border-top": "1px solid var(--border)",
      position: "relative",
    }}>
      <Show when={error()}>
        <div style={{
          padding: "4px 16px",
          "font-size": "10px",
          color: "#f55555",
          background: "#f5555511",
        }}>
          {error()}
        </div>
      </Show>

      <Show when={lastRouting()}>
        <div style={{
          padding: "4px 16px",
          "font-size": "10px",
          color: "var(--text-secondary)",
          background: "var(--bg-tertiary)",
        }}>
          {lastRouting()}
        </div>
      </Show>

      <Show when={showAutocomplete()}>
        <div style={{
          position: "absolute",
          bottom: "100%",
          left: "60px",
          right: "80px",
          background: "var(--bg-tertiary)",
          border: "1px solid var(--border)",
          "border-radius": "6px",
          "max-height": "200px",
          "overflow-y": "auto",
          "z-index": "10",
          "box-shadow": "0 -4px 12px rgba(0,0,0,0.3)",
        }}>
          <For each={filteredSkills()}>
            {(skill) => (
              <div
                onClick={() => selectSkill(skill)}
                style={{
                  padding: "6px 12px",
                  cursor: "pointer",
                  "font-size": "12px",
                  "border-bottom": "1px solid var(--border)",
                }}
                onMouseEnter={(e) =>
                  (e.currentTarget.style.background = "var(--bg-secondary)")
                }
                onMouseLeave={(e) =>
                  (e.currentTarget.style.background = "transparent")
                }
              >
                <div style={{ "font-weight": "500" }}>
                  /{skill.name}
                  <span style={{
                    "margin-left": "8px",
                    "font-size": "9px",
                    color: "var(--text-secondary)",
                    "text-transform": "uppercase",
                  }}>
                    {skill.kind}
                  </span>
                </div>
                <Show when={skill.description}>
                  <div style={{
                    "font-size": "10px",
                    color: "var(--text-secondary)",
                    "margin-top": "2px",
                  }}>
                    {skill.description}
                  </div>
                </Show>
              </div>
            )}
          </For>
        </div>
      </Show>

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
          placeholder="Describe a task... (type / for skills)"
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
