// The parts every page of the desk shares, on the stack's tokens: one accent, a state as its word,
// its icon and its tint, and every size from the type ramp. Every text is React text, never markup.
import { type ComponentProps, type ReactNode, useEffect, useRef } from "react";
import { Icon, STATUS_ICON } from "./design/Icon";
import { named, number, type Problem } from "./words";

/** The four states that carry colour; any other state stays grey text. */
export type Tone = keyof typeof STATUS_ICON;

// Whole class names, so Tailwind finds them in the source.
const TINT: Record<Tone, string> = {
  critical: "bg-critical-fill text-critical",
  soon: "bg-soon-fill text-soon",
  done: "bg-done-fill text-done",
  info: "bg-info-fill text-info",
};

/** A sentence that carries a state, with its icon and tint; without a state it stays grey. Said
 * aloud when it appears, unless it stands in a region that already does that. */
export function Note({
  tone,
  role = "status",
  children,
}: {
  tone?: Tone;
  role?: "status" | "none";
  children: ReactNode;
}) {
  return (
    <div
      role={role === "none" ? undefined : role}
      data-status={tone}
      className={`note mt-4 flex w-fit max-w-full items-start gap-2 rounded-control px-3 py-2 [overflow-wrap:anywhere] ${tone ? TINT[tone] : "bg-fill"}`}
    >
      {tone && <Icon name={STATUS_ICON[tone]} className="mt-px shrink-0" />}
      <div className="grid gap-1">{children}</div>
    </div>
  );
}

/** A short state next to what it is about: „beschlossen“, „am günstigsten“. */
export function Tag({ tone, children }: { tone?: Tone; children: ReactNode }) {
  return (
    <span
      data-status={tone}
      className={`mt-1 mr-1 inline-flex w-fit items-center gap-1 rounded-full px-2 text-callout ${tone ? TINT[tone] : "bg-fill text-text-2"}`}
    >
      {tone && <Icon name={STATUS_ICON[tone]} size={12} className="shrink-0" />}
      {children}
    </span>
  );
}

const BUTTON =
  "inline-flex min-h-8 cursor-pointer items-center justify-center gap-1.5 rounded-control px-3 text-left transition-colors disabled:cursor-default disabled:opacity-50";

const VARIANT = {
  /** The one action a form is for. */
  primary: `${BUTTON} bg-accent font-semibold text-text-on-accent hover:enabled:brightness-110`,
  /** Any other action; pressed, it carries the accent. */
  secondary: `${BUTTON} border border-edge bg-surface font-normal text-text hover:enabled:bg-fill aria-pressed:border-accent aria-pressed:bg-accent aria-pressed:text-text-on-accent`,
  /** An action inside a sentence. */
  plain:
    "cursor-pointer text-left text-accent underline underline-offset-2 hover:no-underline disabled:opacity-50",
};

export type Variant = keyof typeof VARIANT;

export function Button({
  variant = "secondary",
  className = "",
  type = "button",
  ...props
}: ComponentProps<"button"> & { variant?: Variant }) {
  return <button type={type} className={`${VARIANT[variant]} ${className}`} {...props} />;
}

/** A link that looks like the action it starts. */
export function ButtonLink({
  variant = "secondary",
  className = "",
  ...props
}: ComponentProps<"a"> & { variant?: Variant }) {
  return <a className={`${VARIANT[variant]} no-underline ${className}`} {...props} />;
}

/** A field of a form, with an edge that shows where it is and turns red where it is wrong. */
export const FIELD =
  "min-h-8 rounded-control border border-edge bg-surface px-2.5 text-text placeholder:text-text-2 aria-invalid:border-critical aria-invalid:ring-1 aria-invalid:ring-critical disabled:opacity-60";

/** The label over a field of a form. */
export const LABEL = "grid gap-1 font-semibold [&>:is(input,textarea,select)]:font-normal";

export function Page({ children }: { children: ReactNode }) {
  return <main className="mx-auto w-full max-w-6xl px-4 pb-16 sm:px-6">{children}</main>;
}

/** A part of a page, named by its heading. */
export function Section({ className = "", ...props }: ComponentProps<"section">) {
  return <section className={`mt-10 scroll-mt-20 first:mt-6 ${className}`} {...props} />;
}

export function Title({ className = "", ...props }: ComponentProps<"h1">) {
  return <h1 className={`max-w-[24em] text-large-title font-semibold ${className}`} {...props} />;
}

export function Heading({ className = "", ...props }: ComponentProps<"h2">) {
  return <h2 className={`text-title2 font-semibold ${className}`} {...props} />;
}

/** The sentence under the answer that says why. */
export function Lead({ children }: { children: ReactNode }) {
  return <p className="measure mt-3 text-title3">{children}</p>;
}

/** What a heading needs to be read right. */
export function Sub({ children, className = "" }: { children: ReactNode; className?: string }) {
  return <p className={`mt-1 mb-4 max-w-[62em] text-text-2 ${className}`}>{children}</p>;
}

/** A line under a value, in grey. */
export function Small({ children }: { children: ReactNode }) {
  return <small className="block text-callout font-normal text-text-2">{children}</small>;
}

/** A table scrolls inside its own box, never the page. */
export function Frame({ children }: { children: ReactNode }) {
  return <div className="-mx-1 overflow-x-auto p-1">{children}</div>;
}

export const TABLE =
  "w-full border-collapse [&_td]:py-2 [&_td]:pr-4 [&_td]:text-left [&_td]:align-top [&_th]:py-2 [&_th]:pr-4 [&_th]:text-left [&_th]:align-top [&_thead_th]:font-normal [&_thead_th]:text-callout [&_thead_th]:text-text-2 [&_tbody_th]:font-semibold [&_tbody_tr]:border-t [&_tbody_tr]:border-separator";

/** The page while it waits: nothing for the first moment, then its shape in grey. */
export function Loading({ title }: { title: string }) {
  return (
    <section aria-busy="true" className="mt-6">
      <h1 className="sr-only">{title}</h1>
      <div aria-hidden="true" className="grid animate-later gap-3">
        <div className="h-8 w-2/3 rounded-control bg-fill-strong" />
        <div className="h-4 w-1/2 rounded-control bg-fill" />
        <div className="mt-8 h-5 w-48 rounded-control bg-fill-strong" />
        <div className="grid grid-cols-[repeat(auto-fit,minmax(10rem,1fr))] gap-4">
          {["a", "b", "c", "d"].map((key) => (
            <div key={key} className="h-28 rounded-panel bg-fill" />
          ))}
        </div>
      </div>
    </section>
  );
}

/** The page when nothing could be read: what failed, and what happens next. */
export function Failed({ what, next }: { what: string; next: ReactNode }) {
  return (
    <section className="mt-6">
      <Title>{what}</Title>
      <Note tone="critical" role="none">
        {next}
      </Note>
    </section>
  );
}

/** A filled dot holds, an open ring breaks: the same marks as in the report. */
export function Dot({ holds, label }: { holds: boolean; label?: string }) {
  const circle = (
    <circle
      className={holds ? "fill-holds" : "fill-surface stroke-breaks stroke-[1.9]"}
      cx="6"
      cy="6"
      r={holds ? 4 : 3.4}
    />
  );
  return label ? (
    <svg width="12" height="12" role="img" aria-label={label} className="inline-block align-[-1px]">
      {circle}
    </svg>
  ) : (
    <svg width="12" height="12" aria-hidden="true" className="inline-block align-[-1px]">
      {circle}
    </svg>
  );
}

export function Key() {
  return (
    <span className="inline-flex flex-wrap gap-x-3">
      <span className="whitespace-nowrap">
        <Dot holds /> hält
      </span>{" "}
      <span className="whitespace-nowrap">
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
    <svg
      viewBox={`0 0 82 ${Math.ceil(all / 10) * 8 + 1}`}
      aria-hidden="true"
      className="my-2 block w-full max-w-36 overflow-visible"
    >
      {Array.from({ length: all }, (_, index) => (
        <circle
          // biome-ignore lint/suspicious/noArrayIndexKey: a street keeps its place
          key={index}
          className={index < bad ? "fill-surface stroke-breaks stroke-[1.9]" : "fill-holds"}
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
    <ul className="mt-4 grid list-disc gap-1.5 pl-5 [overflow-wrap:anywhere]">
      {problems.map(({ place, message }) => (
        <li key={place.de + message.de}>
          <span className="font-semibold">{place.de}</span>: {message.de}
        </li>
      ))}
    </ul>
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

const SEARCH = `${FIELD} w-full sm:w-72`;

/** The bar above every page: where a planner can go, with what waits there, and the search. `/`
 * goes to the search from anywhere but a field. */
export function Bar({ here, kept, counts, go, find }: Bar) {
  const search = useRef<HTMLInputElement>(null);
  useEffect(() => {
    const slash = (event: KeyboardEvent) => {
      const at = event.target as HTMLElement;
      if (event.key !== "/" || event.metaKey || event.ctrlKey || at.closest("input, textarea, select"))
        return;
      event.preventDefault();
      search.current?.focus();
    };
    addEventListener("keydown", slash);
    return () => removeEventListener("keydown", slash);
  }, []);
  const tab = (view: View, name: string, count?: number) => (
    <a
      href={PATHS[view] + kept}
      aria-current={here === view ? "page" : undefined}
      className="inline-flex min-h-8 items-center gap-1.5 rounded-control px-2.5 text-text-2 no-underline hover:bg-fill hover:text-text aria-[current=page]:bg-fill-strong aria-[current=page]:font-semibold aria-[current=page]:text-text"
      onClick={(event) => {
        if (!go || event.metaKey || event.ctrlKey || event.shiftKey) return;
        event.preventDefault();
        go(view);
      }}
    >
      {name}
      {count !== undefined && " "}
      {count !== undefined && (
        <span
          className={`text-callout tabular-nums ${view === "open" && count ? "rounded-full bg-text px-1.5 font-semibold text-bg" : ""}`}
        >
          {number(count)}
        </span>
      )}
    </a>
  );
  const input = {
    ref: search,
    type: "search",
    "aria-label": named.find,
    "aria-keyshortcuts": "/",
    placeholder: "Straße oder Datei suchen",
    className: SEARCH,
  } as const;
  return (
    <header data-chrome className="bar material z-10 border-b border-separator lg:sticky lg:top-0">
      <div className="mx-auto flex min-h-(--topbar) w-full max-w-6xl flex-wrap items-center gap-x-6 gap-y-2 px-4 py-2 sm:px-6">
        <a className="text-title3 font-semibold text-text no-underline" href="/">
          gridplan
        </a>
        <nav aria-label={named.areas} className="flex min-w-0 flex-wrap gap-1">
          {tab("overview", "Überblick")}
          {tab("streets", "Straßen", counts?.streets)}
          {tab("open", "Zu klären", counts?.open)}
          {tab("assumptions", "Annahmen")}
        </nav>
        {find ? (
          <p className="find flex w-full flex-wrap items-center gap-x-3 gap-y-1 sm:ml-auto sm:w-auto">
            <input {...input} value={find.value} onChange={(event) => find.set(event.target.value)} />
            {find.scope && (
              <span aria-live="polite" className="text-callout text-text-2">
                {find.scope}
              </span>
            )}
          </p>
        ) : (
          <form className="find w-full sm:ml-auto sm:w-auto" action="/streets">
            <input {...input} name="find" />
          </form>
        )}
      </div>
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
