// One text of a study and its way into the folder, for everything on the page that changes it.
import { useEffect, useState } from "react";
import type { Problem, Street } from "./words";

export type Said = { text: string; problems: Problem[] };

/** Saves a study in place of the one with this etag. Nothing is said if it went well. */
export async function put(file: string, etag: string, study: string): Promise<Said | undefined> {
  try {
    const response = await fetch(`/api/v1/streets/${encodeURIComponent(file)}/study`, {
      method: "PUT",
      body: study,
      headers: { "If-Match": `"${etag}"`, "Content-Type": "application/toml" },
    });
    if (response.ok) return undefined;
    const refusal = (await response.json().catch(() => ({}))) as { problems?: Problem[] };
    const reasons: Record<number, string> = {
      412: "Jemand hat die Studie inzwischen geändert. Nichts wurde gespeichert.",
      422: "So wird die Studie nicht angenommen. Nichts wurde gespeichert.",
    };
    const text = reasons[response.status] ?? `Nicht gespeichert: Antwort ${response.status}.`;
    return { text, problems: refusal.problems ?? [] };
  } catch {
    return { text: "Der Dienst antwortet nicht. Nichts wurde gespeichert.", problems: [] };
  }
}

export function useStudy(street: Street, saved: () => void) {
  const [base, setBase] = useState({ study: street.study, etag: street.etag });
  const [text, setText] = useState(street.study);
  const [said, setSaid] = useState<Said>();
  const [busy, setBusy] = useState(false);
  // A newer file takes the place of a text nobody touched; a changed text is never lost.
  if (street.etag !== base.etag && (text === base.study || text === street.study)) {
    setBase({ study: street.study, etag: street.etag });
    setText(street.study);
    setSaid(undefined);
  }
  /** Saves a text in place of the one this page was opened with, unless somebody was faster. */
  const save = async (study: string): Promise<boolean> => {
    setBusy(true);
    setSaid(undefined);
    const wrong = await put(street.file, base.etag, study);
    setBusy(false);
    setSaid(wrong);
    if (!wrong) saved();
    return !wrong;
  };
  const discard = () => {
    setText(base.study);
    setSaid(undefined);
  };
  const changed = text !== base.study;
  // Leaving the page with a changed text asks first: it is not saved anywhere else.
  useEffect(() => {
    if (!changed) return;
    const hold = (event: BeforeUnloadEvent) => event.preventDefault();
    addEventListener("beforeunload", hold);
    return () => removeEventListener("beforeunload", hold);
  }, [changed]);
  return { base, text, setText, changed, busy, said, save, discard };
}

export type Editing = ReturnType<typeof useStudy>;
