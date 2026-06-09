use crate::models::OrganizeProposal;
use rusqlite::{params, Connection};
use uuid::Uuid;

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn save_organize_proposals(
    conn: &Connection,
    book_id: &str,
    proposals: &[OrganizeProposal],
) -> Result<Vec<OrganizeProposal>, String> {
    conn.execute(
        "DELETE FROM organize_proposals WHERE book_id = ?1 AND status = 'pending'",
        params![book_id],
    )
    .map_err(|e| e.to_string())?;

    let now = crate::db::now_iso();
    let mut saved = Vec::new();
    for p in proposals {
        let id = new_id();
        let details = serde_json::to_string(&p.details).map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO organize_proposals (id, book_id, proposal_type, description, details, status, created_at)
             VALUES (?1,?2,?3,?4,?5,'pending',?6)",
            params![id, book_id, p.proposal_type, p.description, details, now],
        )
        .map_err(|e| e.to_string())?;
        saved.push(OrganizeProposal {
            id,
            book_id: book_id.to_string(),
            proposal_type: p.proposal_type.clone(),
            description: p.description.clone(),
            details: p.details.clone(),
            status: "pending".into(),
            created_at: now.clone(),
        });
    }
    Ok(saved)
}

pub fn list_organize_proposals(conn: &Connection, book_id: &str) -> Result<Vec<OrganizeProposal>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, book_id, proposal_type, description, details, status, created_at
             FROM organize_proposals WHERE book_id = ?1 AND status = 'pending' ORDER BY created_at",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![book_id], |r| {
            let details_str: String = r.get(4)?;
            let details: serde_json::Value =
                serde_json::from_str(&details_str).unwrap_or(serde_json::json!({}));
            Ok(OrganizeProposal {
                id: r.get(0)?,
                book_id: r.get(1)?,
                proposal_type: r.get(2)?,
                description: r.get(3)?,
                details,
                status: r.get(5)?,
                created_at: r.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

pub fn reject_proposal(conn: &Connection, proposal_id: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE organize_proposals SET status = 'rejected' WHERE id = ?1",
        params![proposal_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn accept_proposal(conn: &Connection, proposal_id: &str) -> Result<(), String> {
    let proposal = conn
        .query_row(
            "SELECT id, book_id, proposal_type, description, details, status, created_at
             FROM organize_proposals WHERE id = ?1",
            params![proposal_id],
            |r| {
                let details_str: String = r.get(4)?;
                let details: serde_json::Value =
                    serde_json::from_str(&details_str).unwrap_or(serde_json::json!({}));
                Ok(OrganizeProposal {
                    id: r.get(0)?,
                    book_id: r.get(1)?,
                    proposal_type: r.get(2)?,
                    description: r.get(3)?,
                    details,
                    status: r.get(5)?,
                    created_at: r.get(6)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    crate::chapters::apply_organize_proposal(conn, &proposal)?;
    Ok(())
}
