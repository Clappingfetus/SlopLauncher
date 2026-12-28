import { sourceNames, type Game, type GameCollection } from "./types";

/** What a big picture tab shows. */
export type BpView = "home" | "library" | "search" | "stats" | "settings" | "filter";

/** A kind of content a tab can show. Derived from the live library, never stored. */
export interface BpTabDef {
  id: string;
  label: string;
  view: BpView;
  /** Library filter of a `filter` tab, in the library's own filter ids. */
  filter?: string;
  note: string;
}

/** What is saved: the order, plus a name only where the player changed it. */
export interface BpTabPref {
  id: string;
  label?: string;
}

export interface BpTab extends BpTabDef {
  /** The default name for this content, shown when the tab has no name of its own. */
  fallback: string;
  renamed: boolean;
}

const builtin: BpTabDef[] = [
  { id: "home", label: "Home", view: "home", note: "Shelves and a spotlight" },
  { id: "library", label: "Library", view: "library", note: "Every game, with filters" },
  { id: "search", label: "Search", view: "search", note: "On-screen keyboard" },
  { id: "stats", label: "Stats", view: "stats", note: "Play time and progress" },
  { id: "settings", label: "Settings", view: "settings", note: "These settings" },
];

/** Short names that fit a tab; other sources use their full name. */
const shortNames: Record<string, string> = { emulated: "Emulated", manual: "Manual", pcport: "PC Ports" };
/** Full names for sources the shared name list does not cover. */
const fullNames: Record<string, string> = { pcport: "PC ports" };

export const settingsTab = "settings";
export const defaultTabs: BpTabPref[] = [
  { id: "home" },
  { id: "library" },
  { id: "source:emulated" },
  { id: "source:manual" },
  { id: "source:pcport" },
  { id: "search" },
  { id: "stats" },
  { id: "settings" },
];

/** Every tab the current library can fill: the fixed screens, game lists by source, and each collection. */
export function tabDefs(games: Game[], collections: GameCollection[]): BpTabDef[] {
  // The three non-store sources always get a tab, even before any game of that kind exists.
  const found = new Set<string>([...Object.keys(sourceNames), "emulated", "manual", "pcport"]);
  for (const game of games) for (const copy of game.copies) found.add(copy.source);
  const lists = (id: string, label: string, note: string): BpTabDef => ({ id, label, view: "filter", filter: id, note });
  return [
    ...builtin,
    lists("favorites", "Favorites", "Games you starred"),
    lists("installed", "Installed", "Games ready to play"),
    lists("unplayed", "Not started", "Games you have not begun"),
    ...[...found].map((source) =>
      lists(`source:${source}`, shortNames[source] ?? sourceNames[source as keyof typeof sourceNames] ?? source, `Games from ${fullNames[source] ?? sourceNames[source as keyof typeof sourceNames] ?? source}`),
    ),
    ...collections.map((c) => lists(`collection:${c.id}`, c.name, "A collection")),
  ];
}

/**
 * The saved tabs matched to what exists now. A tab whose content is gone (a deleted
 * collection) is left out, Settings can never be missing, and an empty or unset list
 * gives the defaults.
 */
export function resolveTabs(saved: BpTabPref[] | undefined, defs: BpTabDef[]): BpTab[] {
  const known = new Map(defs.map((d) => [d.id, d]));
  const seen = new Set<string>();
  const out: BpTab[] = [];
  const add = (pref: BpTabPref) => {
    const def = known.get(pref.id);
    if (!def || seen.has(def.id)) return;
    seen.add(def.id);
    const name = pref.label?.trim();
    out.push({ ...def, label: name || def.label, fallback: def.label, renamed: !!name });
  };
  for (const pref of saved?.length ? saved : defaultTabs) add(pref);
  if (!out.length) for (const pref of defaultTabs) add(pref);
  if (!seen.has(settingsTab)) add({ id: settingsTab });
  return out;
}

/** The preferences to save for a tab list, keeping only names the player chose. */
export function toPrefs(tabs: BpTab[]): BpTabPref[] {
  return tabs.map((t) => (t.renamed ? { id: t.id, label: t.label } : { id: t.id }));
}

export function moveTab<T>(list: T[], from: number, delta: number): T[] {
  const to = from + delta;
  if (from < 0 || to < 0 || to >= list.length || from >= list.length) return list;
  const next = [...list];
  next.splice(to, 0, ...next.splice(from, 1));
  return next;
}

/** Shows different content in a tab, dropping a custom name that described the old content. */
export function retarget(tabs: BpTab[], index: number, def: BpTabDef): BpTab[] {
  if (tabs.some((t, i) => i !== index && t.id === def.id)) return tabs;
  return tabs.map((t, i) => (i === index ? { ...def, fallback: def.label, renamed: false } : t));
}

export function renameTab(tabs: BpTab[], id: string, name: string): BpTab[] {
  const text = name.trim().slice(0, 18);
  return tabs.map((t) => (t.id === id ? { ...t, label: text || t.fallback, renamed: !!text && text !== t.fallback } : t));
}
