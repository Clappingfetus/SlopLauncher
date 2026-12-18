import { romKind } from "./console-view";
import type { Game } from "./types";

export const screenLooks = [
  ["off", "Plain, no shader"],
  ["crt", "CRT television"],
  ["lcd", "Handheld LCD"],
  ["sharp", "Sharp pixels"],
] as const;

const regions = ["USA", "Europe", "Japan", "World", "Asia", "Australia", "Brazil", "Canada", "China", "France", "Germany", "Italy", "Korea", "Spain", "Sweden", "Taiwan", "UK"];
const short: Record<string, string> = { U: "USA", E: "Europe", J: "Japan" };
const languages: Record<string, string> = { En: "English", Ja: "Japanese", Fr: "French", De: "German", Es: "Spanish", It: "Italian", Pt: "Portuguese", Nl: "Dutch", Sv: "Swedish", No: "Norwegian", Da: "Danish", Fi: "Finnish", Zh: "Chinese", Ko: "Korean", Ru: "Russian", Pl: "Polish" };
const codes: Record<string, string> = { Eng: "English", Spa: "Spanish", Fre: "French", Ger: "German", Ita: "Italian", Por: "Portuguese", Rus: "Russian", Chi: "Chinese", Kor: "Korean", Jap: "Japanese" };

/** Facts that No-Intro, Redump and translation-patch naming put in a file name. */
export function romInfo(game: Game): [label: string, value: string][] {
  const path = (
    game.copies.find((c) => c.id === game.preferredCopy && c.emulation) ??
    game.copies.find((c) => c.emulation)
  )?.emulation?.gamePath;
  if (!path) return [];
  const file = path.split(/[\\/]/).pop()!;
  const extension = file.match(/\.([a-z0-9]{1,5})$/i)?.[1];
  const name = extension ? file.slice(0, -extension.length - 1) : file;
  const groups = [...name.matchAll(/\(([^()]*)\)/g)].map((m) => m[1].trim());
  const tags = [...name.matchAll(/\[([^\]]*)\]/g)].map((m) => m[1].trim());
  const region: string[] = [];
  const language: string[] = [];
  const notes: string[] = [];
  let revision = "";
  let hackOf = "";
  for (const group of groups) {
    const parts = group.split(/,\s*/);
    const changed = group.match(/^(.+?) (?:modification|hack)$/i)?.[1];
    if (changed) hackOf = changed;
    else if (parts.every((p) => regions.includes(p) || p in short))
      region.push(...parts.map((p) => short[p] ?? p));
    else if (parts.every((p) => p in languages)) language.push(...parts.map((p) => languages[p]));
    else if (/^rev[ -]?[a-z0-9.]+$/i.test(group) || /^v?\d+(\.\d+)+$/i.test(group))
      revision = group;
    else if (/^(beta|proto|demo|sample|unl|pirate|aftermarket)/i.test(group))
      notes.push(group === "Unl" ? "Unlicensed" : group.replace(/^Proto$/, "Prototype"));
    else if (/^disc \d/i.test(group)) notes.push(group);
  }
  const translations: string[] = [];
  const additions: string[] = [];
  for (const tag of tags) {
    const t = tag.match(/^T[-+]([A-Za-z]{2,3})[^ ]*(?: by (.+?))?(?: (v[\w.]+))?$/i);
    if (t) {
      const lang = codes[t[1]] ?? languages[t[1]] ?? t[1];
      translations.push([`${lang}${t[2] ? ` by ${t[2]}` : ""}`, t[3]].filter(Boolean).join(", "));
    } else if (/^Add by /i.test(tag)) additions.push(tag.replace(/^Add by /i, ""));
    else if (tag === "!") notes.push("Verified dump");
    else if (/^b\d*$/.test(tag)) notes.push("Bad dump");
  }
  const kind = romKind(game);
  const rows: [string, string][] = [
    ["Version", kind === "hack" ? "ROM hack" : kind === "translation" ? "Fan translation" : "Original release"],
    ["Based on", hackOf],
    ["Region", region.join(", ")],
    ["Language", language.join(", ")],
    ["Translation", translations.join("; ")],
    ["Extra patches", additions.join(", ")],
    ["Revision", revision],
    ["Notes", notes.join(", ")],
    ["Format", extension?.toUpperCase() ?? ""],
  ];
  return rows.filter(([, value]) => value);
}
