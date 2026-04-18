import { Component, createSignal } from "solid-js";
import SplitLayout from "./components/SplitLayout";
import TaskInput from "./components/TaskInput";
import RepoPanel from "./components/RepoPanel";
import GitStatus from "./components/GitStatus";

const App: Component = () => {
  const [repoPath, setRepoPath] = createSignal<string | null>(null);
  const [sidebarOpen, setSidebarOpen] = createSignal(false);
  const [contextFiles, setContextFiles] = createSignal<string[]>([]);

  const handleFileSelect = (path: string) => {
    setContextFiles((prev) => {
      if (prev.includes(path)) return prev.filter((p) => p !== path);
      return [...prev, path];
    });
  };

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
          <button
            onClick={() => setSidebarOpen(!sidebarOpen())}
            style={{
              background: "none",
              border: "none",
              color: "var(--text-secondary)",
              cursor: "pointer",
              "font-size": "14px",
              padding: "2px 4px",
            }}
          >
            {sidebarOpen() ? "<<" : ">>"}
          </button>
          <span style={{ "font-weight": "700", "font-size": "14px" }}>
            Concerto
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

      <div style={{ display: "flex", flex: 1, overflow: "hidden" }}>
        {sidebarOpen() && (
          <div style={{
            width: "260px",
            "min-width": "260px",
            display: "flex",
            "flex-direction": "column",
            overflow: "hidden",
          }}>
            <RepoPanel
              onFileSelect={handleFileSelect}
              repoPath={repoPath}
              setRepoPath={setRepoPath}
            />
            <GitStatus repoPath={repoPath} />
          </div>
        )}
        <main style={{ flex: 1, overflow: "hidden" }}>
          <SplitLayout />
        </main>
      </div>

      <TaskInput contextFiles={contextFiles} repoPath={repoPath} />
    </div>
  );
};

export default App;
