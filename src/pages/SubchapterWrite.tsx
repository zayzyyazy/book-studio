import { useCallback, useEffect, useRef, useState } from "react";
import { useNavigate, useParams } from "react-router-dom";
import { api } from "../api";
import { CardMenu } from "../components/CardMenu";
import { ConfirmModal } from "../components/ConfirmModal";
import { DumpCard } from "../components/DumpCard";
import { QuestionBanner } from "../components/QuestionBanner";
import { RenameModal } from "../components/RenameModal";
import { RewriteDiffModal } from "../components/RewriteDiffModal";
import type { Book, DumpItem, Subchapter } from "../types";
import { REWRITE_ACTIONS } from "../types";
import { applyRewrite, getTextareaSelection } from "../utils/applyRewrite";

export function SubchapterWrite() {
  const { bookId, chapterId, subId } = useParams<{
    bookId: string;
    chapterId: string;
    subId: string;
  }>();
  const navigate = useNavigate();
  const [book, setBook] = useState<Book | null>(null);
  const [sub, setSub] = useState<Subchapter | null>(null);
  const [answer, setAnswer] = useState("");
  const [linkedDump, setLinkedDump] = useState<DumpItem[]>([]);
  const [busy, setBusy] = useState("");
  const [error, setError] = useState("");
  const [pendingRewrite, setPendingRewrite] = useState<{
    before: string;
    after: string;
    reason: string;
    start: number;
    end: number;
  } | null>(null);
  const bodyRef = useRef<HTMLTextAreaElement>(null);
  const saveTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const questionFetched = useRef(false);
  const [renameOpen, setRenameOpen] = useState(false);
  const [deleteOpen, setDeleteOpen] = useState(false);

  const refresh = useCallback(async () => {
    if (!bookId || !subId) return;
    try {
      const [b, s, dumps] = await Promise.all([
        api.getBook(bookId),
        api.getSubchapter(subId),
        api.dumpForSubchapter(subId),
      ]);
      setBook(b);
      setSub(s);
      setLinkedDump(dumps);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load");
    }
  }, [bookId, subId]);

  const fetchNextQuestion = useCallback(async () => {
    if (!subId) return null;
    setBusy("question");
    setError("");
    try {
      const updated = await api.nextWritingQuestion(subId);
      setSub(updated);
      return updated;
    } catch (e) {
      setError(e instanceof Error ? e.message : "Could not get a question — check Settings for API key");
      return null;
    } finally {
      setBusy("");
    }
  }, [subId]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (!sub || questionFetched.current || !subId) return;
    if (!sub.current_question.trim()) {
      questionFetched.current = true;
      fetchNextQuestion();
    } else {
      questionFetched.current = true;
    }
  }, [sub, subId, fetchNextQuestion]);

  const debouncedSave = useCallback(
    (body: string) => {
      if (!subId) return;
      if (saveTimer.current) clearTimeout(saveTimer.current);
      saveTimer.current = setTimeout(async () => {
        try {
          const updated = await api.updateSubchapter(subId, body);
          setSub(updated);
        } catch {
          /* ignore autosave errors */
        }
      }, 1200);
    },
    [subId]
  );

  const handleBodyChange = (text: string) => {
    if (!sub) return;
    setSub({ ...sub, body: text });
    debouncedSave(text);
  };

  const handleSaveTurn = async () => {
    if (!subId || !sub || !answer.trim()) return;
    setBusy("save");
    try {
      const question = sub.current_question || "Write freely";
      const updated = await api.saveWritingTurn({
        subchapter_id: subId,
        question,
        answer: answer.trim(),
      });
      setSub(updated);
      setAnswer("");
      await fetchNextQuestion();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to save");
    } finally {
      setBusy("");
    }
  };

  const handleRewrite = async (action: string) => {
    if (!subId || !sub || !bodyRef.current) return;
    const sel = getTextareaSelection(bodyRef.current);
    if (!sel.hasRange && action !== "continue" && action !== "next_question") {
      setError("Select text first");
      return;
    }
    setBusy(action);
    setError("");
    try {
      const res = await api.rewriteSelection({
        subchapter_id: subId,
        action,
        selection_text: sel.text,
        selection_start: sel.start,
        selection_end: sel.end,
        body_context: sub.body,
      });
      if (action === "next_question") {
        const updated = await api.updateSubchapter(subId, sub.body, res.text);
        setSub(updated);
      } else {
        setPendingRewrite({
          before: sel.text || sub.body.slice(-200),
          after: res.text,
          reason: res.reason,
          start: sel.start,
          end: sel.end,
        });
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : "Rewrite failed");
    } finally {
      setBusy("");
    }
  };

  const acceptRewrite = () => {
    if (!pendingRewrite || !sub) return;
    const newBody = applyRewrite(
      sub.body,
      {
        text: pendingRewrite.after,
        insert_mode:
          pendingRewrite.start === pendingRewrite.end ? "append_body" : "replace_selection",
        reason: pendingRewrite.reason,
      },
      pendingRewrite.start,
      pendingRewrite.end
    );
    setSub({ ...sub, body: newBody });
    debouncedSave(newBody);
    setPendingRewrite(null);
  };

  if (!book || !sub) {
    return (
      <main className="page-content">
        <p className="muted">{error || "Loading…"}</p>
      </main>
    );
  }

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
          <button
            type="button"
            onClick={() => navigate(`/book/${bookId}/chapter/${chapterId}`)}
          >
            Chapter
          </button>
          <span>/</span>
          <span>{sub.title}</span>
        </div>
        <div className="page-title-row">
          <div>
            <h2>{sub.title}</h2>
          </div>
          <CardMenu
            items={[
              { label: "Rename section", onClick: () => setRenameOpen(true) },
              { label: "Delete section", danger: true, onClick: () => setDeleteOpen(true) },
            ]}
          />
        </div>
      </header>
      <main className="page-content">
        {error && <p className="error-msg">{error}</p>}

        {busy === "question" && !sub.current_question && (
          <p className="muted" style={{ marginBottom: "1rem" }}>Getting your first question…</p>
        )}

        <QuestionBanner question={sub.current_question} />

        <div className="writing-area">
          <label className="form-group">
            <label>Your writing so far</label>
            <textarea
              ref={bodyRef}
              className="textarea"
              value={sub.body}
              onChange={(e) => handleBodyChange(e.target.value)}
              placeholder="Your words live here…"
            />
          </label>

          <div className="rewrite-toolbar">
            {REWRITE_ACTIONS.map((a) => (
              <button
                key={a.id}
                type="button"
                className="btn"
                disabled={busy === a.id}
                onClick={() => handleRewrite(a.id)}
              >
                {a.label}
              </button>
            ))}
          </div>

          <div className="form-group" style={{ marginTop: "1.5rem" }}>
            <label>Answer the question</label>
            <textarea
              className="textarea"
              rows={6}
              value={answer}
              onChange={(e) => setAnswer(e.target.value)}
              placeholder="Write your answer freely…"
            />
          </div>

          <div className="btn-row">
            <button
              type="button"
              className="btn btn-primary"
              disabled={busy === "save" || !answer.trim()}
              onClick={handleSaveTurn}
            >
              {busy === "save" ? "Saving…" : "Save & next question"}
            </button>
            <button
              type="button"
              className="btn"
              disabled={busy === "question"}
              onClick={fetchNextQuestion}
            >
              Different question
            </button>
          </div>
        </div>

        {linkedDump.length > 0 && (
          <div style={{ marginTop: "2rem" }}>
            <h3 style={{ fontFamily: "var(--font-serif)", marginBottom: "0.75rem" }}>
              Related dump fragments
            </h3>
            <div className="card-grid">
              {linkedDump.map((d) => (
                <DumpCard key={d.id} item={d} />
              ))}
            </div>
          </div>
        )}
      </main>

      {renameOpen && subId && (
        <RenameModal
          title="Rename section"
          label="Section title"
          initialValue={sub.title}
          busy={busy === "rename"}
          onCancel={() => setRenameOpen(false)}
          onSave={async (title) => {
            setBusy("rename");
            try {
              const updated = await api.renameSubchapter(subId, title);
              setSub(updated);
              setRenameOpen(false);
            } catch (e) {
              setError(e instanceof Error ? e.message : "Failed");
            } finally {
              setBusy("");
            }
          }}
        />
      )}

      {deleteOpen && subId && bookId && chapterId && (
        <ConfirmModal
          title="Delete section"
          message={`Delete "${sub.title}" and all writing in it? This cannot be undone.`}
          busy={busy === "delete"}
          onCancel={() => setDeleteOpen(false)}
          onConfirm={async () => {
            setBusy("delete");
            try {
              await api.deleteSubchapter(subId);
              navigate(`/book/${bookId}/chapter/${chapterId}`);
            } catch (e) {
              setError(e instanceof Error ? e.message : "Failed");
            } finally {
              setBusy("");
            }
          }}
        />
      )}

      {pendingRewrite && (
        <RewriteDiffModal
          before={pendingRewrite.before}
          after={pendingRewrite.after}
          reason={pendingRewrite.reason}
          onAccept={acceptRewrite}
          onReject={() => setPendingRewrite(null)}
        />
      )}
    </>
  );
}
