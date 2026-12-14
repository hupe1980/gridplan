import type { ReactNode } from "react";
import { number, type Problem } from "./words";

/** A filled dot holds, an open ring breaks: the same marks as in the report. */
export function Dot({ holds, label }: { holds: boolean; label?: string }) {
  const circle = <circle className={holds ? "ok" : "bad"} cx="6" cy="6" r={holds ? 4 : 3.4} />;
  return label ? (
    <svg width="12" height="12" role="img" aria-label={label}>
      {circle}
    </svg>
  ) : (
    <svg width="12" height="12" aria-hidden="true">
      {circle}
    </svg>
  );
}

export function Key() {
  return (
    <span className="keys">
      <span className="key">
        <Dot holds /> hält
      </span>{" "}
      <span className="key">
        <Dot holds={false} /> reißt eine Grenze
      </span>
    </span>
  );
}

/** Most dots of a picture; with more streets a dot stands for several. */
const DOTS = 100;
export const perDot = (total: number) => Math.ceil(total / DOTS);

/** A dot for every street or for equally many, those that break first. Any that break show. */
export function Dots({ total, broken }: { total: number; broken: number }) {
  const all = Math.ceil(total / perDot(total));
  const rounded = Math.round(broken / perDot(total));
  const bad = broken === total ? all : Math.min(all - 1, Math.max(broken ? 1 : 0, rounded));
  return (
    <svg viewBox={`0 0 82 ${Math.ceil(all / 10) * 8 + 1}`} aria-hidden="true">
      {Array.from({ length: all }, (_, index) => (
        <circle
          // biome-ignore lint/suspicious/noArrayIndexKey: a street keeps its place
          key={index}
          className={index < bad ? "bad" : "ok"}
          cx={4 + (index % 10) * 8}
          cy={4.5 + Math.floor(index / 10) * 8}
          r={index < bad ? 2.6 : 3.3}
        />
      ))}
    </svg>
  );
}

/** What is wrong with a study. */
export function Problems({ of: problems }: { of: Problem[] }) {
  if (!problems.length) return null;
  return (
    <ul className="problems">
      {problems.map(({ place, message }) => (
        <li key={place.de + message.de}>
          <b>{place.de}</b>: {message.de}
        </li>
      ))}
    </ul>
  );
}

export function Note({ children }: { children: ReactNode }) {
  return (
    <p className="note" role="status">
      {children}
    </p>
  );
}

/** The places of the desk: what the area holds, the streets to work through, what a person has to
 * settle before it is counted, and what every answer assumes. */
export type View = "overview" | "streets" | "open" | "assumptions";
export const PATHS: Record<View, string> = {
  overview: "/",
  streets: "/streets",
  open: "/open",
  assumptions: "/assumptions",
};
export const viewOf = (path: string): View | undefined =>
  (Object.entries(PATHS) as [View, string][]).find(([, at]) => at === path)?.[0];

type Bar = {
  here?: View;
  /** The choice to keep when going elsewhere, such as `?find=dorf`. */
  kept: string;
  counts?: { streets: number; open: number };
  /** Goes to a place without loading the page again; without it, a link loads it. */
  go?: (view: View) => void;
  /** The search, where the page answers it as one types; without it, a search opens the streets. */
  find?: { value: string; set: (text: string) => void; scope?: string };
};

/** The bar above every page: where a planner can go, with what waits there, and the search. */
export function Bar({ here, kept, counts, go, find }: Bar) {
  const tab = (view: View, name: string, count?: number) => (
    <a
      href={PATHS[view] + kept}
      aria-current={here === view ? "page" : undefined}
      onClick={(event) => {
        if (!go || event.metaKey || event.ctrlKey || event.shiftKey) return;
        event.preventDefault();
        go(view);
      }}
    >
      {name}
      {count !== undefined && " "}
      {count !== undefined && (
        <span className={view === "open" && count ? "count due" : "count"}>{number(count)}</span>
      )}
    </a>
  );
  return (
    <header className="bar">
      <a className="brand" href="/">
        gridplan
      </a>
      <nav aria-label="Bereiche">
        {tab("overview", "Überblick")}
        {tab("streets", "Straßen", counts?.streets)}
        {tab("open", "Zu klären", counts?.open)}
        {tab("assumptions", "Annahmen")}
      </nav>
      {find ? (
        <p className="find">
          <input
            type="search"
            aria-label="Straße oder Teil des Namens suchen"
            placeholder="Straße oder Bezirk suchen"
            value={find.value}
            onChange={(event) => find.set(event.target.value)}
          />
          {find.scope && <span aria-live="polite">{find.scope}</span>}
        </p>
      ) : (
        <form className="find" action="/streets">
          <input
            type="search"
            name="find"
            aria-label="Straße oder Teil des Namens suchen"
            placeholder="Straße oder Bezirk suchen"
          />
        </form>
      )}
    </header>
  );
}

/** Brings the list of streets, with what is said above it, into sight. */
export function toList() {
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  document
    .getElementById("order-title")
    ?.scrollIntoView({ block: "start", behavior: calm ? "auto" : "smooth" });
}
