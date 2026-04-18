import { Component, createSignal, Show, For } from "solid-js";
import { invoke } from "@tauri-apps/api/core";

interface GitInfo {
  branch: string;
  changed_files: { path: string; status: string }[];
  ahead: number;
  behind: number;
}

interface PrResult {
  url: string;
  number: number;
}

interface Props {
  repoPath: () => string | null;
}

const GitStatus: Component<Props> = (props) => {
  const [info, setInfo] = createSignal<GitInfo | null>(null);
  const [newBranch, setNewBranch] = createSignal("");
  const [commitMsg, setCommitMsg] = createSignal("");
  const [prTitle, setPrTitle] = createSignal("");
  const [prBody, setPrBody] = createSignal("");
  const [feedback, setFeedback] = createSignal<string | null>(null);
  const [loading, setLoading] = createSignal(false);

  const refresh = async () => {
    const rp = props.repoPath();
    if (!rp) return;
    try {
      const result = await invoke<GitInfo>("git_status", { repoPath: rp });
      setInfo(result);
    } catch (e) {
      setFeedback(String(e));
    }
  };

  const handleCreateBranch = async () => {
    const rp = props.repoPath();
    const name = newBranch().trim();
    if (!rp || !name) return;
    setLoading(true);
    try {
      await invoke("create_branch", { repoPath: rp, name });
      setFeedback(`Branch '${name}' created`);
      setNewBranch("");
      await refresh();
    } catch (e) {
      setFeedback(String(e));
    }
    setLoading(false);
  };

  const handleCommit = async () => {
    const rp = props.repoPath();
    const msg = commitMsg().trim();
    if (!rp || !msg) return;
    setLoading(true);
    try {
      await invoke("commit_changes", { repoPath: rp, message: msg });
      setFeedback("Committed");
      setCommitMsg("");
      await refresh();
    } catch (e) {
      setFeedback(String(e));
    }
    setLoading(false);
  };

  const handlePush = async () => {
    const rp = props.repoPath();
    if (!rp) return;
    setLoading(true);
    try {
      await invoke("push_branch", { repoPath: rp });
      setFeedback("Pushed");
      await refresh();
    } catch (e) {
      setFeedback(String(e));
    }
    setLoading(false);
  };

  const handlePr = async () => {
    const rp = props.repoPath();
    const title = prTitle().trim();
    if (!rp || !title) return;
    setLoading(true);
    try {
      const result = await invoke<PrResult>("create_pr", {
        repoPath: rp,
        title,
        body: prBody(),
      });
      setFeedback(`PR #${result.number}: ${result.url}`);
      setPrTitle("");
      setPrBody("");
    } catch (e) {
      setFeedback(String(e));
    }
    setLoading(false);
  };

  return (
    <div style={{
      padding: "8px",
      "border-top": "1px solid var(--border)",
      "font-size": "11px",
    }}>
      <div style={{
        display: "flex",
        "justify-content": "space-between",
        "align-items": "center",
        "margin-bottom": "6px",
      }}>
        <span style={{ "font-weight": "600" }}>Git</span>
        <button
          onClick={refresh}
          style={{
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-secondary)",
            "border-radius": "3px",
            padding: "1px 6px",
            "font-size": "10px",
            cursor: "pointer",
          }}
        >
          Refresh
        </button>
      </div>

      <Show when={info()}>
        {(gi) => (
          <>
            <div style={{ "margin-bottom": "4px" }}>
              Branch: <strong>{gi().branch}</strong>
              <Show when={gi().ahead > 0}>
                <span style={{ color: "#50fa7b", "margin-left": "4px" }}>
                  +{gi().ahead}
                </span>
              </Show>
              <Show when={gi().behind > 0}>
                <span style={{ color: "#ff5555", "margin-left": "4px" }}>
                  -{gi().behind}
                </span>
              </Show>
            </div>

            <Show when={gi().changed_files.length > 0}>
              <div style={{ "margin-bottom": "4px", color: "var(--text-secondary)", "font-size": "10px" }}>
                <For each={gi().changed_files}>
                  {(f) => <div>{f.status} {f.path}</div>}
                </For>
              </div>
            </Show>
          </>
        )}
      </Show>

      <div style={{ display: "flex", gap: "3px", "margin-bottom": "4px" }}>
        <input
          type="text"
          placeholder="New branch"
          value={newBranch()}
          onInput={(e) => setNewBranch(e.currentTarget.value)}
          style={{
            flex: 1,
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-primary)",
            "border-radius": "3px",
            padding: "3px 5px",
            "font-size": "10px",
          }}
        />
        <button
          onClick={handleCreateBranch}
          disabled={loading()}
          style={{
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-primary)",
            "border-radius": "3px",
            padding: "3px 6px",
            "font-size": "10px",
            cursor: "pointer",
          }}
        >
          Branch
        </button>
      </div>

      <div style={{ display: "flex", gap: "3px", "margin-bottom": "4px" }}>
        <input
          type="text"
          placeholder="Commit message"
          value={commitMsg()}
          onInput={(e) => setCommitMsg(e.currentTarget.value)}
          style={{
            flex: 1,
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-primary)",
            "border-radius": "3px",
            padding: "3px 5px",
            "font-size": "10px",
          }}
        />
        <button
          onClick={handleCommit}
          disabled={loading()}
          style={{
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-primary)",
            "border-radius": "3px",
            padding: "3px 6px",
            "font-size": "10px",
            cursor: "pointer",
          }}
        >
          Commit
        </button>
      </div>

      <div style={{ display: "flex", gap: "3px", "margin-bottom": "4px" }}>
        <button
          onClick={handlePush}
          disabled={loading()}
          style={{
            flex: 1,
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-primary)",
            "border-radius": "3px",
            padding: "3px 6px",
            "font-size": "10px",
            cursor: "pointer",
          }}
        >
          Push
        </button>
      </div>

      <div style={{ display: "flex", "flex-direction": "column", gap: "3px", "margin-bottom": "4px" }}>
        <input
          type="text"
          placeholder="PR title"
          value={prTitle()}
          onInput={(e) => setPrTitle(e.currentTarget.value)}
          style={{
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-primary)",
            "border-radius": "3px",
            padding: "3px 5px",
            "font-size": "10px",
          }}
        />
        <textarea
          placeholder="PR description"
          value={prBody()}
          onInput={(e) => setPrBody(e.currentTarget.value)}
          rows={2}
          style={{
            background: "var(--bg-tertiary)",
            border: "1px solid var(--border)",
            color: "var(--text-primary)",
            "border-radius": "3px",
            padding: "3px 5px",
            "font-size": "10px",
            resize: "vertical",
          }}
        />
        <button
          onClick={handlePr}
          disabled={loading()}
          style={{
            background: "var(--accent-claude)",
            color: "white",
            border: "none",
            "border-radius": "3px",
            padding: "3px 6px",
            "font-size": "10px",
            cursor: "pointer",
          }}
        >
          Create PR
        </button>
      </div>

      <Show when={feedback()}>
        <div style={{
          padding: "3px 6px",
          "font-size": "10px",
          color: "var(--text-secondary)",
          background: "var(--bg-tertiary)",
          "border-radius": "3px",
          "word-break": "break-all",
        }}>
          {feedback()}
        </div>
      </Show>
    </div>
  );
};

export default GitStatus;
