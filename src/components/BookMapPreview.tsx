import { useState } from "react";
import { EditChapterModal } from "./EditChapterModal";
import type { MapChapterDraft } from "../types";

interface Props {
  drafts: MapChapterDraft[];
  busy: string;
  error: string;
  warnings: string[];
  onDraftsChange: (drafts: MapChapterDraft[]) => void;
  onRegenerate: () => void;
  onConfirm: () => void;
  onBackToChat: () => void;
}

export function BookMapPreview({
  drafts,
  busy,
  error,
  warnings,
  onDraftsChange,
  onRegenerate,
  onConfirm,
  onBackToChat,
}: Props) {
  const [editIndex, setEditIndex] = useState<number | null>(null);

  const move = (index: number, dir: -1 | 1) => {
    const next = [...drafts];
    const target = index + dir;
    if (target < 0 || target >= next.length) return;
    [next[index], next[target]] = [next[target], next[index]];
    onDraftsChange(next);
  };

  const remove = (index: number) => {
    onDraftsChange(drafts.filter((_, i) => i !== index));
  };

  const add = () => {
    onDraftsChange([...drafts, { title: "New chapter", purpose: "" }]);
  };

  return (
    <div className="book-map-preview">
      <div className="book-map-preview-header">
        <h3>Your chapters</h3>
        <p className="muted">
          Chapters only — add sections when you write. Reorder or edit, then start.
        </p>
      </div>

      <ol className="book-map-list book-map-list-simple">
        {drafts.map((draft, index) => (
          <li key={draft.id ?? `draft-${index}`} className="book-map-item">
            <span className="book-map-index">{index + 1}</span>
            <div className="book-map-item-body">
              <h4>{draft.title}</h4>
              {draft.purpose ? (
                <p className="summary">{draft.purpose}</p>
              ) : (
                <p className="summary muted-placeholder">No description</p>
              )}
            </div>
            <div className="book-map-item-actions">
              <button type="button" className="btn" disabled={index === 0} onClick={() => move(index, -1)}>
                ↑
              </button>
              <button
                type="button"
                className="btn"
                disabled={index === drafts.length - 1}
                onClick={() => move(index, 1)}
              >
                ↓
              </button>
              <button type="button" className="btn" onClick={() => setEditIndex(index)}>
                Edit
              </button>
              <button type="button" className="btn btn-danger" onClick={() => remove(index)}>
                ×
              </button>
            </div>
          </li>
        ))}
      </ol>

      {error && <p className="error-msg">{error}</p>}

      {warnings.map((w) => (
        <p key={w} className="muted setup-warning">
          {w}
        </p>
      ))}

      <div className="btn-row setup-map-actions">
        <button type="button" className="btn" onClick={add}>
          Add chapter
        </button>
        <button type="button" className="btn" onClick={onBackToChat}>
          Back to chat
        </button>
        <button
          type="button"
          className="btn"
          disabled={busy === "regenerate"}
          onClick={onRegenerate}
        >
          {busy === "regenerate" ? "Regenerating…" : "Regenerate"}
        </button>
        <button
          type="button"
          className="btn btn-primary"
          disabled={!!busy || drafts.length === 0}
          onClick={onConfirm}
        >
          {busy === "confirm" ? "Starting…" : "Start writing"}
        </button>
      </div>

      {editIndex !== null && drafts[editIndex] && (
        <EditChapterModal
          title="Edit chapter"
          initialTitle={drafts[editIndex].title}
          initialDescription={drafts[editIndex].purpose}
          busy={busy === "edit"}
          onCancel={() => setEditIndex(null)}
          onSave={(title, purpose) => {
            const next = [...drafts];
            next[editIndex] = { ...next[editIndex], title, purpose };
            onDraftsChange(next);
            setEditIndex(null);
          }}
        />
      )}
    </div>
  );
}
