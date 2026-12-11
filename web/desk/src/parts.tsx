import type { ReactNode } from "react";
import type { Problem } from "./words";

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

/** Brings the list of streets, with what is said above it, into sight. */
export function toList() {
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  document
    .getElementById("order-title")
    ?.scrollIntoView({ block: "start", behavior: calm ? "auto" : "smooth" });
}
