import { useState } from "react";

interface Props {
  title: string;
  label: string;
  initialValue: string;
  onSave: (value: string) => void;
  onCancel: () => void;
  busy?: boolean;
}

export function RenameModal({ title, label, initialValue, onSave, onCancel, busy }: Props) {
  const [value, setValue] = useState(initialValue);

  return (
    <div className="modal-overlay" onClick={onCancel}>
      <div className="modal" style={{ maxWidth: 420 }} onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>{title}</h3>
        </div>
        <div className="modal-body">
          <div className="form-group">
            <label>{label}</label>
            <input
              className="input"
              value={value}
              onChange={(e) => setValue(e.target.value)}
              autoFocus
              onKeyDown={(e) => {
                if (e.key === "Enter" && value.trim()) onSave(value.trim());
              }}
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
            disabled={busy || !value.trim()}
            onClick={() => onSave(value.trim())}
          >
            {busy ? "Saving…" : "Save"}
          </button>
        </div>
      </div>
    </div>
  );
}
