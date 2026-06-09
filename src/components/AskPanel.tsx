import { useState } from "react";
import { ASK_PRESETS } from "../types";

interface Props {
  title: string;
  onAsk: (question: string) => Promise<string>;
  onClose: () => void;
}

export function AskPanel({ title, onAsk, onClose }: Props) {
  const [question, setQuestion] = useState("");
  const [answer, setAnswer] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  const submit = async (q: string) => {
    const trimmed = q.trim();
    if (!trimmed) return;
    setLoading(true);
    setError("");
    setAnswer("");
    try {
      const res = await onAsk(trimmed);
      setAnswer(res);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Ask failed");
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="slide-panel">
      <div className="modal-header">
        <h3>{title}</h3>
        <button type="button" className="btn" onClick={onClose}>
          Close
        </button>
      </div>
      <div className="modal-body" style={{ flex: 1 }}>
        <div className="chip-row">
          {ASK_PRESETS.map((preset) => (
            <button
              key={preset}
              type="button"
              className="chip"
              onClick={() => {
                setQuestion(preset);
                submit(preset);
              }}
            >
              {preset}
            </button>
          ))}
        </div>
        <textarea
          className="textarea"
          rows={3}
          value={question}
          onChange={(e) => setQuestion(e.target.value)}
          placeholder="Ask about this book…"
        />
        <div className="btn-row">
          <button
            type="button"
            className="btn btn-primary"
            disabled={loading || !question.trim()}
            onClick={() => submit(question)}
          >
            {loading ? "Thinking…" : "Ask"}
          </button>
        </div>
        {error && <p className="error-msg">{error}</p>}
        {answer && (
          <div
            className="card"
            style={{ marginTop: "1rem", whiteSpace: "pre-wrap", lineHeight: 1.6 }}
          >
            {answer}
          </div>
        )}
      </div>
    </div>
  );
}
