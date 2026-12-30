// Reading the service: again every second while something is calculated, otherwise rarely.
import { useCallback, useEffect, useState } from "react";

export type Read<T> = { data?: T; error?: string; gone?: boolean; again: () => void };

export function useRead<T>(url: string, busy: (data: T) => boolean): Read<T> {
  const [state, setState] = useState<{ url: string; data?: T; error?: string; gone?: boolean }>({
    url,
  });
  const [turn, setTurn] = useState(0);
  // biome-ignore lint/correctness/useExhaustiveDependencies: a turn asks again
  useEffect(() => {
    const stop = new AbortController();
    let timer: ReturnType<typeof setTimeout>;
    const ask = async () => {
      let pause = 5_000;
      try {
        const response = await fetch(url, { signal: stop.signal });
        // A study just put into the folder is not there until the service has read it, and one that an
        // editor replaces is gone for a moment: ask again, and keep what was read and typed.
        if (response.status === 404)
          setState((before) => ({
            url,
            data: before.url === url ? before.data : undefined,
            error: "Diese Straße gibt es hier nicht.",
            gone: true,
          }));
        else if (!response.ok) throw new Error(`Antwort ${response.status}`);
        else {
          const data = (await response.json()) as T;
          setState({ url, data });
          if (busy(data)) pause = 1_000;
        }
      } catch (error) {
        if (stop.signal.aborted) return;
        const lost = error instanceof TypeError;
        const text = lost
          ? "Der Dienst antwortet nicht."
          : error instanceof Error
            ? error.message
            : String(error);
        // What was read before stays, marked as old by the message.
        setState((before) => ({ url, data: before.url === url ? before.data : undefined, error: text }));
      }
      timer = setTimeout(ask, pause);
    };
    ask();
    return () => {
      stop.abort();
      clearTimeout(timer);
    };
  }, [url, turn]);
  const again = useCallback(() => setTurn((n) => n + 1), []);
  return { ...(state.url === url ? state : {}), again };
}
