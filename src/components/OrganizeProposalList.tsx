import type { OrganizeProposal } from "../types";

interface Props {
  proposals: OrganizeProposal[];
  onAccept: (id: string) => void;
  onReject: (id: string) => void;
  busy: string;
}

export function OrganizeProposalList({ proposals, onAccept, onReject, busy }: Props) {
  if (proposals.length === 0) {
    return <p className="muted">No proposals yet. Run Organize book to get suggestions.</p>;
  }

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "0.75rem" }}>
      {proposals.map((p) => (
        <div key={p.id} className="card">
          <span className="tag">{p.proposal_type.replace(/_/g, " ")}</span>
          <p style={{ marginTop: "0.5rem", lineHeight: 1.5 }}>{p.description}</p>
          <div className="btn-row">
            <button
              type="button"
              className="btn btn-primary"
              disabled={busy === p.id}
              onClick={() => onAccept(p.id)}
            >
              Accept
            </button>
            <button
              type="button"
              className="btn"
              disabled={busy === p.id}
              onClick={() => onReject(p.id)}
            >
              Reject
            </button>
          </div>
        </div>
      ))}
    </div>
  );
}
