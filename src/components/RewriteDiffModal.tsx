interface Props {
  before: string;
  after: string;
  reason: string;
  onAccept: () => void;
  onReject: () => void;
}

export function RewriteDiffModal({ before, after, reason, onAccept, onReject }: Props) {
  return (
    <div className="modal-overlay" onClick={onReject}>
      <div className="modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h3>Review changes</h3>
          <button type="button" className="btn" onClick={onReject}>
            Close
          </button>
        </div>
        <div className="modal-body">
          {reason && <p className="muted" style={{ marginBottom: "1rem" }}>{reason}</p>}
          <div className="diff-panel">
            <div className="diff-side">
              <h4>Before</h4>
              {before || "(empty)"}
            </div>
            <div className="diff-side">
              <h4>After</h4>
              {after || "(empty)"}
            </div>
          </div>
        </div>
        <div className="modal-footer">
          <button type="button" className="btn" onClick={onReject}>
            Reject
          </button>
          <button type="button" className="btn btn-primary" onClick={onAccept}>
            Accept
          </button>
        </div>
      </div>
    </div>
  );
}
