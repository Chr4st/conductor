import { Component, createSignal, For, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";

interface FileEntry {
  path: string;
  is_dir: boolean;
}

interface Props {
  onFileSelect: (path: string) => void;
  repoPath: () => string | null;
  setRepoPath: (p: string) => void;
}

const RepoPanel: Component<Props> = (props) => {
  const [cloneUrl, setCloneUrl] = createSignal("");
  const [cloneDest, setCloneDest] = createSignal("");
  const [files, setFiles] = createSignal<FileEntry[]>([]);
  const [loading, setLoading] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);

  const handleClone = async () => {
    const url = cloneUrl().trim();
    const dest = cloneDest().trim();
    if (!url || !dest) return;

    setLoading(true);
    setError(null);
    try {
      const result = await invoke<string>("clone_repo", { url, dest });
      props.setRepoPath(result);
      await loadFiles(result);
    } catch (e) {
      setError(String(e));
    }
    setLoading(false);
  };

  const handleOpenLocal = async () => {
    const dest = cloneDest().trim();
    if (!dest) return;
    props.setRepoPath(dest);
    await loadFiles(dest);
  };

  const loadFiles = async (path: string) => {
    try {
      const result = await invoke<FileEntry[]>("get_repo_files", { repoPath: path });
      setFiles(result);
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <div style={{
      display: "flex",
      "flex-direction": "column",
      background: "var(--bg-secondary)",
      "border-right": "1px solid var(--border)",
      overflow: "hidden",
      width: "100%",
    }}>
      <div style={{
        padding: "8px",
        "border-bottom": "1px solid var(--border)",
      }}>
        <div style={{ "font-size": "11px", "font-weight": "600", "margin-bottom": "6px" }}>
          Repository
        </div>
        <input
          type="text"
          placeholder="github.com/user/repo or local path"
          value={cloneDest()}
          onInput={(e) => setCloneDest(e.currentTarget.value)}
          style={{
            width: "100%",
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-primary)",
            "border-radius": "3px",
            padding: "4px 6px",
            "font-size": "11px",
            "margin-bottom": "4px",
            "box-sizing": "border-box",
          }}
        />
        <input
          type="text"
          placeholder="Clone URL (optional)"
          value={cloneUrl()}
          onInput={(e) => setCloneUrl(e.currentTarget.value)}
          style={{
            width: "100%",
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-primary)",
            "border-radius": "3px",
            padding: "4px 6px",
            "font-size": "11px",
            "margin-bottom": "4px",
            "box-sizing": "border-box",
          }}
        />
        <div style={{ display: "flex", gap: "4px" }}>
          <button
            onClick={handleOpenLocal}
            disabled={loading()}
            style={{
              flex: 1,
              background: "var(--bg-tertiary)",
              color: "var(--text-primary)",
              border: "1px solid var(--border)",
              "border-radius": "3px",
              padding: "3px",
              "font-size": "10px",
              cursor: "pointer",
            }}
          >
            Open
          </button>
          <button
            onClick={handleClone}
            disabled={loading()}
            style={{
              flex: 1,
              background: "var(--accent-claude)",
              color: "white",
              border: "none",
              "border-radius": "3px",
              padding: "3px",
              "font-size": "10px",
              cursor: "pointer",
            }}
          >
            {loading() ? "..." : "Clone"}
          </button>
        </div>
      </div>

      <Show when={error()}>
        <div style={{
          padding: "4px 8px",
          "font-size": "10px",
          color: "#f55555",
          background: "#f5555511",
        }}>
          {error()}
        </div>
      </Show>

      <div style={{ flex: 1, "overflow-y": "auto", padding: "4px 0" }}>
        <For each={files()}>
          {(f) => (
            <div
              onClick={() => !f.is_dir && props.onFileSelect(f.path)}
              style={{
                padding: "2px 8px",
                "font-size": "11px",
                cursor: f.is_dir ? "default" : "pointer",
                color: f.is_dir ? "var(--text-secondary)" : "var(--text-primary)",
                "padding-left": `${8 + (f.path.split("/").length - 1) * 12}px`,
              }}
              onMouseEnter={(e) => {
                if (!f.is_dir) e.currentTarget.style.background = "var(--bg-tertiary)";
              }}
              onMouseLeave={(e) => {
                e.currentTarget.style.background = "transparent";
              }}
            >
              {f.is_dir ? "+" : " "} {f.path.split("/").pop()}
            </div>
          )}
        </For>
        <Show when={files().length === 0 && props.repoPath()}>
          <div style={{
            padding: "8px",
            "font-size": "10px",
            color: "var(--text-secondary)",
            "font-style": "italic",
          }}>
            No files loaded
          </div>
        </Show>
      </div>
    </div>
  );
};

export default RepoPanel;
