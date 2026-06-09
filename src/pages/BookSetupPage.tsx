import { useCallback, useEffect, useState } from "react";
import { useLocation, useNavigate, useParams } from "react-router-dom";
import { api } from "../api";
import { BookMapPreview } from "../components/BookMapPreview";
import { PlanningChatPanel } from "../components/PlanningChatPanel";
import type { Book, MapChapterDraft, PlanningMessage } from "../types";
import { bookPathFromBook, isSetupComplete } from "../utils/bookRoutes";

type Step = "chat" | "map";

export function BookSetupPage() {
  const { bookId } = useParams<{ bookId: string }>();
  const navigate = useNavigate();
  const location = useLocation();
  const [book, setBook] = useState<Book | null>(null);
  const [messages, setMessages] = useState<PlanningMessage[]>([]);
  const [step, setStep] = useState<Step>("chat");
  const [drafts, setDrafts] = useState<MapChapterDraft[]>([]);
  const [busy, setBusy] = useState("");
  const [error, setError] = useState("");
  const [warnings, setWarnings] = useState<string[]>([]);

  const refresh = useCallback(async () => {
    if (!bookId) return;
    try {
      const data = await api.getBookSetup(bookId);
      setBook(data.book);
      setMessages(data.messages);
      if (isSetupComplete(data.book.setup_status)) {
        navigate(bookPathFromBook(data.book), { replace: true });
        return;
      }
      if (data.book.setup_status === "map_review") {
        setStep("map");
        const incoming = (location.state as { drafts?: MapChapterDraft[] } | null)?.drafts;
        if (!incoming?.length) {
          setDrafts(
            data.chapters.map((c) => ({
              id: c.id,
              title: c.title,
              purpose: c.purpose,
            }))
          );
        }
      } else {
        setStep("chat");
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load");
    }
  }, [bookId, navigate, location.state]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    const incoming = (location.state as { drafts?: MapChapterDraft[] } | null)?.drafts;
    if (incoming?.length) {
      setDrafts(incoming);
      setStep("map");
    }
  }, [location.state]);

  const handleSend = async (message: string) => {
    if (!bookId) return;
    setBusy("send");
    setError("");
    try {
      const updated = await api.sendPlanningMessage(bookId, message);
      setMessages(updated);
      const b = await api.getBook(bookId);
      setBook(b);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to send");
    } finally {
      setBusy("");
    }
  };

  const handleFinalize = async () => {
    if (!bookId) return;
    setBusy("finalize");
    setError("");
    try {
      const res = await api.finalizePlanningMemory(bookId);
      setBook(res.book);
      const map = await api.generateBookMap(bookId);
      setDrafts(map.chapters);
      setStep("map");
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to save");
    } finally {
      setBusy("");
    }
  };

  const handleRegenerate = async () => {
    if (!bookId) return;
    setBusy("regenerate");
    setError("");
    try {
      const map = await api.generateBookMap(bookId);
      setDrafts(map.chapters);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to regenerate");
    } finally {
      setBusy("");
    }
  };

  const handleConfirm = async () => {
    if (!bookId || drafts.length === 0) return;
    setBusy("confirm");
    setError("");
    try {
      const res = await api.confirmBookMap(bookId, drafts);
      setWarnings(res.warnings);
      navigate(`/book/${bookId}`, { replace: true });
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to start writing — try Save map first");
    } finally {
      setBusy("");
    }
  };

  const handleBackToChat = async () => {
    if (!bookId) return;
    setBusy("reopen");
    try {
      const b = await api.reopenPlanning(bookId);
      setBook(b);
      setStep("chat");
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed");
    } finally {
      setBusy("");
    }
  };

  if (!book) {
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
          <span>{book.title}</span>
          <span>/</span>
          <span>Setup</span>
        </div>
        <h2>{book.title}</h2>
        <p className="subtitle">
          {step === "chat"
            ? "Step 1 — Talk with AI about your book"
            : "Step 2 — Review your book map"}
        </p>
      </header>
      <main className="page-content setup-page">
        {step === "chat" ? (
          <PlanningChatPanel
            messages={messages}
            busy={busy === "send"}
            error={error}
            onSend={handleSend}
            onFinalize={handleFinalize}
            finalizeBusy={busy === "finalize"}
          />
        ) : (
          <BookMapPreview
            drafts={drafts}
            busy={busy}
            error={error}
            warnings={warnings}
            onDraftsChange={setDrafts}
            onRegenerate={handleRegenerate}
            onConfirm={handleConfirm}
            onBackToChat={handleBackToChat}
          />
        )}
      </main>
    </>
  );
}
