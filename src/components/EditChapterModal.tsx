import { useState } from "react";

interface Props {
  title: string;
  initialTitle: string;
  initialDescription: string;
  onSave: (title: string, description: string) => void;
  onCancel: () => void;
  busy?: boolean;
}

export function EditChapterModal({
  title,
  initialTitle,
  initialDescription,
  onSave,
  onCancel,
  busy,
}: Props) {
  const [chapterTitle, setChapterTitle] = useState(initialTitle);
  const [description, setDescription] = useState(initialDescription);

  return (
    <div className="modal-overlay" onClick={onCancel}>
      <div className="modal" style={{ maxWidth: 480 }} onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>{title}</h3>
        </div>
        <div className="modal-body">
          <div className="form-group">
            <label>Chapter title</label>
            <input
              className="input"
              value={chapterTitle}
              onChange={(e) => setChapterTitle(e.target.value)}
              autoFocus
            />
          </div>
          <div className="form-group" style={{ marginBottom: 0 }}>
            <label>Short description</label>
            <textarea
              className="textarea"
              rows={3}
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              placeholder="What this chapter is about — a line or two for yourself…"
            />
          </div>
        </div>
        <div className="modal-footer">
          <button type="button" className="btn" disabled={busy} onClick={onCancel}>
            Cancel
          </button>
          <button
            type="button"
            className="btn btn-primary"
            disabled={busy || !chapterTitle.trim()}
            onClick={() => onSave(chapterTitle.trim(), description.trim())}
          >
            {busy ? "Saving…" : "Save"}
          </button>
        </div>
      </div>
    </div>
  );
}
