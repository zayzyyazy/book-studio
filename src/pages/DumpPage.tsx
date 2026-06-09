import { useCallback, useEffect, useState } from "react";
import { useNavigate, useParams } from "react-router-dom";
import { api } from "../api";
import { DumpCard } from "../components/DumpCard";
import type { Book, DumpConnectionSuggestion, DumpItem } from "../types";
import { DUMP_TYPES } from "../types";

export function DumpPage() {
  const { bookId } = useParams<{ bookId: string }>();
  const navigate = useNavigate();
  const [book, setBook] = useState<Book | null>(null);
  const [items, setItems] = useState<DumpItem[]>([]);
  const [content, setContent] = useState("");
  const [fragmentType, setFragmentType] = useState<string>("paragraph");
  const [suggestions, setSuggestions] = useState<DumpConnectionSuggestion[]>([]);
  const [busy, setBusy] = useState("");
  const [error, setError] = useState("");

  const refresh = useCallback(async () => {
    if (!bookId) return;
    try {
      const [b, dumps] = await Promise.all([
        api.getBook(bookId),
        api.listDumpItems(bookId),
      ]);
      setBook(b);
      setItems(dumps);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load");
    }
  }, [bookId]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const handleAdd = async () => {
    if (!bookId || !content.trim()) return;
    setBusy("add");
    try {
      await api.addDumpItem(bookId, content.trim(), fragmentType);
      setContent("");
      await refresh();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to add");
    } finally {
      setBusy("");
    }
  };

  const handleSuggest = async () => {
    if (!bookId) return;
    setBusy("suggest");
    try {
      const s = await api.suggestDumpConnections(bookId);
      setSuggestions(s);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed");
    } finally {
      setBusy("");
    }
  };

  const handleLinkSuggestion = async (s: DumpConnectionSuggestion) => {
    try {
      await api.linkDumpItem(s.dump_id, s.subchapter_id);
      await refresh();
      setSuggestions((prev) => prev.filter((x) => x.dump_id !== s.dump_id));
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to link");
    }
  };

  if (!book) {
    return (
      <main className="page-content">
        <p className="muted">{error || "Loading…"}</p>
      </main>
    );
  }

  const unused = items.filter((i) => i.status === "unused");

  return (
    <>
      <header className="page-header">
        <div className="breadcrumb">
          <button type="button" onClick={() => navigate("/")}>
            Books
          </button>
          <span>/</span>
          <button type="button" onClick={() => navigate(`/book/${bookId}`)}>
            {book.title}
          </button>
          <span>/</span>
          <span>Dump</span>
        </div>
        <h2>Dump</h2>
        <p className="subtitle">
          Throw in memories, lines, scenes — organize later
        </p>
      </header>
      <main className="page-content">
        {error && <p className="error-msg">{error}</p>}

        <div className="card" style={{ marginBottom: "1.5rem" }}>
          <div className="form-group">
            <label>Quick add</label>
            <textarea
              className="textarea"
              rows={4}
              value={content}
              onChange={(e) => setContent(e.target.value)}
              placeholder="A memory, a line, a scene, an emotion…"
            />
          </div>
          <div className="form-group">
            <label>Type</label>
            <select
              className="select"
              value={fragmentType}
              onChange={(e) => setFragmentType(e.target.value)}
            >
              {DUMP_TYPES.map((t) => (
                <option key={t} value={t}>
                  {t}
                </option>
              ))}
            </select>
          </div>
          <div className="btn-row">
            <button
              type="button"
              className="btn btn-primary"
              disabled={busy === "add" || !content.trim()}
              onClick={handleAdd}
            >
              Add to dump
            </button>
            <button
              type="button"
              className="btn"
              disabled={busy === "suggest" || unused.length === 0}
              onClick={handleSuggest}
            >
              {busy === "suggest" ? "Thinking…" : "Suggest connections"}
            </button>
          </div>
        </div>

        {suggestions.length > 0 && (
          <div style={{ marginBottom: "1.5rem" }}>
            <h3 style={{ fontFamily: "var(--font-serif)", marginBottom: "0.75rem" }}>
              Suggested connections
            </h3>
            {suggestions.map((s) => (
              <div key={s.dump_id} className="card" style={{ marginBottom: "0.5rem" }}>
                <p>
                  <strong>
                    {s.chapter_title} → {s.subchapter_title}
                  </strong>
                </p>
                <p className="muted">{s.reason}</p>
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => handleLinkSuggestion(s)}
                >
                  Link fragment
                </button>
              </div>
            ))}
          </div>
        )}

        <p className="muted" style={{ marginBottom: "0.75rem" }}>
          {unused.length} unused · {items.length} total
        </p>

        <div className="card-grid">
          {items.map((item) => (
            <DumpCard
              key={item.id}
              item={item}
              onDelete={async () => {
                await api.deleteDumpItem(item.id);
                await refresh();
              }}
            />
          ))}
        </div>

        {items.length === 0 && (
          <div className="empty-state">
            <h3>Empty dump</h3>
            <p>Start throwing fragments here — the AI will help place them later.</p>
          </div>
        )}
      </main>
    </>
  );
}
