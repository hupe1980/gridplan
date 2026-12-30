// Which streets somebody looks at. It is part of the address, so that a link, the way back and the
// next street keep it.
export type Choice = {
  find: string;
  year?: number;
  unsolved: boolean;
  /** Streets whose decision is not enough. */
  short?: boolean;
  /** Streets with a decision, or those that break without one. */
  decided?: boolean;
  /** The last year of a period in which something is built; 0 for the one after the last year. */
  build?: number;
  /** The year in which work has to begin; 0 where nobody knows it. */
  start?: number;
  /** A figure the streets lack, by its entry in the study or the grid. */
  missing?: string;
  from: number;
};

export function readChoice(search: string): Choice {
  const query = new URLSearchParams(search);
  const year = (name: string) => {
    const text = query.get(name);
    return text !== null && /^\d{1,4}$/.test(text) ? Number(text) : undefined;
  };
  const decided = query.get("decided");
  return {
    find: query.get("find") ?? "",
    year: year("year"),
    build: year("build"),
    start: year("start"),
    missing: query.get("missing") || undefined,
    decided: decided === "true" ? true : decided === "false" ? false : undefined,
    unsolved: query.get("unsolved") === "true",
    short: query.get("short") === "true" || undefined,
    from: Math.max(0, Math.trunc(Number(query.get("from"))) || 0),
  };
}

/** The query of a choice, such as `?year=2030`, or nothing for all streets. */
export function query({ find, year, unsolved, short, decided, build, start, missing, from }: Choice): string {
  const query = new URLSearchParams();
  if (find.trim()) query.set("find", find.trim());
  if (year !== undefined) query.set("year", String(year));
  if (unsolved) query.set("unsolved", "true");
  if (short) query.set("short", "true");
  if (decided !== undefined) query.set("decided", String(decided));
  if (build !== undefined) query.set("build", String(build));
  if (start !== undefined) query.set("start", String(start));
  if (missing) query.set("missing", missing);
  if (from) query.set("from", String(from));
  return query.size ? `?${query}` : "";
}

/** The state a choice asks for, as one of the buttons above the list. */
export type State = "any" | "undecided" | "decided" | "short" | "unsolved" | "holding";
export function stateOf({ year, unsolved, short, decided }: Choice): State {
  if (year === 0) return "holding";
  if (unsolved) return "unsolved";
  if (short) return "short";
  return decided === undefined ? "any" : decided ? "decided" : "undecided";
}

/** Another state with the same search, time and missing figure. A street that holds has no time. */
export const withState = ({ find, year, build, start, missing }: Choice, state: State): Choice => ({
  find,
  missing,
  unsolved: state === "unsolved",
  short: state === "short" || undefined,
  decided: state === "decided" ? true : state === "undecided" ? false : undefined,
  year: state === "holding" ? 0 : year || undefined,
  build: state === "holding" ? undefined : build,
  start: state === "holding" ? undefined : start,
  from: 0,
});

/** A year, a period or a start in place of the one chosen, or none; the state stays. */
export const withTime = (
  choice: Choice,
  time: { year?: number; build?: number; start?: number },
): Choice => ({
  ...(stateOf(choice) === "holding" ? withState(choice, "any") : choice),
  year: undefined,
  build: undefined,
  start: undefined,
  ...time,
  from: 0,
});

export const ALL: Choice = { find: "", unsolved: false, from: 0 };
export const PAGE = 100;

const LAST = "gridplan.street";
/** The street opened last: the list shows it again where it was left. */
export const lastStreet = () => sessionStorage.getItem(LAST);
export const openStreet = (file: string) => sessionStorage.setItem(LAST, file);
