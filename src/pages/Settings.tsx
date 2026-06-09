import { useEffect, useState } from "react";
import { api } from "../api";

const MODELS = ["gpt-4o-mini", "gpt-4o", "gpt-4.1-mini", "gpt-4.1"];

export function Settings() {
  const [apiKey, setApiKey] = useState("");
  const [model, setModel] = useState("gpt-4o-mini");
  const [dataDir, setDataDir] = useState("");
  const [status, setStatus] = useState("");
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    Promise.all([api.getSettings(), api.getDataDir().catch(() => "")])
      .then(([s, dir]) => {
        setModel(s.openai_model || "gpt-4o-mini");
        if (s.has_api_key) setApiKey(s.openai_api_key);
        setDataDir(dir);
      })
      .finally(() => setLoading(false));
  }, []);

  const handleSave = async () => {
    setStatus("Saving…");
    try {
      await api.saveSettings({
        openai_api_key: apiKey,
        openai_model: model,
      });
      setStatus("Saved");
    } catch (e) {
      setStatus(e instanceof Error ? e.message : "Save failed");
    }
  };

  const handleTest = async () => {
    setStatus("Testing…");
    try {
      const res = await api.testApiKey(apiKey || undefined);
      setStatus(res.includes("OK") ? "API key works" : res);
    } catch (e) {
      setStatus(e instanceof Error ? e.message : "Test failed");
    }
  };

  if (loading) {
    return (
      <main className="page-content">
        <p className="muted">Loading…</p>
      </main>
    );
  }

  return (
    <>
      <header className="page-header">
        <h2>Settings</h2>
        <p className="subtitle">OpenAI API for your private writing studio</p>
      </header>
      <main className="page-content" style={{ maxWidth: 520 }}>
        <div className="form-group">
          <label>OpenAI API key</label>
          <input
            className="input"
            type="password"
            value={apiKey}
            onChange={(e) => setApiKey(e.target.value)}
            placeholder="sk-…"
          />
        </div>
        <div className="form-group">
          <label>Model</label>
          <select className="select" value={model} onChange={(e) => setModel(e.target.value)}>
            {MODELS.map((m) => (
              <option key={m} value={m}>
                {m}
              </option>
            ))}
          </select>
        </div>
        <div className="btn-row">
          <button type="button" className="btn btn-primary" onClick={handleSave}>
            Save
          </button>
          <button type="button" className="btn" onClick={handleTest}>
            Test key
          </button>
        </div>
        {status && <p className="muted" style={{ marginTop: "0.75rem" }}>{status}</p>}
        {dataDir && (
          <p className="muted" style={{ marginTop: "2rem", fontSize: "0.78rem" }}>
            Data: {dataDir}
          </p>
        )}
      </main>
    </>
  );
}
