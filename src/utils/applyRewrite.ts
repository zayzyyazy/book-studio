import type { RewriteResult } from "../types";

export function applyRewrite(
  body: string,
  result: RewriteResult,
  selectionStart: number,
  selectionEnd: number
): string {
  if (!result.text) return body;

  const mode = result.insert_mode;
  if (mode === "replace_selection" && selectionEnd > selectionStart) {
    const s = Math.min(selectionStart, body.length);
    const e = Math.min(selectionEnd, body.length);
    return body.slice(0, s) + result.text + body.slice(e);
  }
  if (mode === "append_body") {
    return body.trim() ? `${body.trimEnd()}\n\n${result.text}` : result.text;
  }
  return body;
}

export function getTextareaSelection(textarea: HTMLTextAreaElement | null) {
  if (!textarea) {
    return { start: 0, end: 0, text: "", hasRange: false };
  }
  const start = textarea.selectionStart ?? 0;
  const end = textarea.selectionEnd ?? 0;
  return {
    start,
    end,
    text: end > start ? textarea.value.slice(start, end) : "",
    hasRange: end > start,
  };
}

export function formatRelativeDate(iso: string): string {
  try {
    const d = new Date(iso);
    const now = new Date();
    const diff = now.getTime() - d.getTime();
    const days = Math.floor(diff / (1000 * 60 * 60 * 24));
    if (days === 0) return "Today";
    if (days === 1) return "Yesterday";
    if (days < 7) return `${days} days ago`;
    return d.toLocaleDateString();
  } catch {
    return iso;
  }
}
