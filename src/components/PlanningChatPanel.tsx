import { useEffect, useRef, useState } from "react";
import { PLANNING_SUGGESTIONS, type PlanningMessage } from "../types";

interface Props {
  messages: PlanningMessage[];
  busy: boolean;
  error: string;
  onSend: (message: string) => void;
  onFinalize: () => void;
  finalizeBusy: boolean;
}

export function PlanningChatPanel({
  messages,
  busy,
  error,
  onSend,
  onFinalize,
  finalizeBusy,
}: Props) {
  const [input, setInput] = useState("");
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    scrollRef.current?.scrollTo({ top: scrollRef.current.scrollHeight, behavior: "smooth" });
  }, [messages, busy]);

  const hasUserMessage = messages.some((m) => m.role === "user");

  return (
    <div className="planning-chat">
      <div className="planning-chat-header">
        <h3>Talk about your book</h3>
        <p className="muted">
          Help the AI understand your book deeply before mapping its chapters. Nothing is saved to
          memory until you click Save understanding.
        </p>
      </div>

      <div className="planning-chat-messages" ref={scrollRef}>
        {messages.length === 0 && (
          <div className="planning-msg planning-msg-assistant">
            <p>
              I've read your book brief. Let's make sure I understand this project before we map
              its chapters. What feels most urgent or unfinished about this book right now?
            </p>
          </div>
        )}
        {messages.map((msg) => (
          <div
            key={msg.id}
            className={`planning-msg planning-msg-${msg.role === "user" ? "user" : "assistant"}`}
          >
            <p style={{ whiteSpace: "pre-wrap" }}>{msg.content}</p>
          </div>
        ))}
        {busy && (
          <div className="planning-msg planning-msg-assistant">
            <p className="muted">Thinking…</p>
          </div>
        )}
      </div>

      {error && <p className="error-msg">{error}</p>}

      <div className="chip-row">
        {PLANNING_SUGGESTIONS.map((s) => (
          <button
            key={s}
            type="button"
            className="chip"
            disabled={busy}
            onClick={() => setInput(s)}
          >
            {s}
          </button>
        ))}
      </div>

      <div className="planning-chat-input">
        <textarea
          className="textarea"
          rows={3}
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder="Share what this book is really about…"
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey && input.trim()) {
              e.preventDefault();
              onSend(input.trim());
              setInput("");
            }
          }}
        />
        <div className="btn-row">
          <button
            type="button"
            className="btn btn-primary"
            disabled={busy || !input.trim()}
            onClick={() => {
              onSend(input.trim());
              setInput("");
            }}
          >
            Send
          </button>
          <button
            type="button"
            className="btn"
            disabled={finalizeBusy || !hasUserMessage}
            onClick={onFinalize}
          >
            {finalizeBusy ? "Saving…" : "Save understanding"}
          </button>
        </div>
      </div>
    </div>
  );
}
