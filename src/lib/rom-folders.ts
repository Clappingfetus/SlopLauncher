import { consoles, profileServes, type ConsoleId, type EmulatorProfile } from "./emulation";

/** A saved ROM folder. The system decides which emulator profiles can run it. */
export interface RomFolder {
  id: string;
  path: string;
  platform: ConsoleId;
  profileId?: string;
}

/**
 * Names people and front-ends give a console's folder: full names, company +
 * name, EmulationStation / RetroBat short names and LaunchBox-style names.
 * Keys are compared after lowercasing and removing everything but letters and digits.
 */
const aliases: Record<string, string[]> = {
  nes: ["nes", "famicom", "nintendoentertainmentsystem", "nintendofamicom", "famicomdisksystem", "fds"],
  snes: ["snes", "sfc", "superfamicom", "supernintendo", "supernintendoentertainmentsystem", "superfamicomsnes", "snesmsu1"],
  n64: ["n64", "nintendo64", "n64dd", "64dd"],
  gb: ["gb", "gameboy", "nintendogameboy"],
  gbc: ["gbc", "gameboycolor", "nintendogameboycolor"],
  gba: ["gba", "gameboyadvance", "nintendogameboyadvance"],
  nds: ["nds", "ds", "nintendods", "ndsi", "nintendodsi"],
  n3ds: ["3ds", "n3ds", "nintendo3ds", "new3ds", "newnintendo3ds"],
  gamecube: ["gc", "gamecube", "ngc", "nintendogamecube", "dolphin"],
  wii: ["wii", "nintendowii"],
  wiiu: ["wiiu", "nintendowiiu", "wii u"],
  switch: ["switch", "nintendoswitch", "nsw"],
  ps1: ["psx", "ps1", "psone", "playstation", "playstation1", "sonyplaystation", "sonyplaystation1", "sonypsx", "ps"],
  ps2: ["ps2", "playstation2", "sonyplaystation2"],
  ps3: ["ps3", "playstation3", "sonyplaystation3"],
  ps4: ["ps4", "playstation4", "sonyplaystation4"],
  psp: ["psp", "playstationportable", "sonyplaystationportable"],
  xbox: ["xbox", "microsoftxbox", "originalxbox", "xboxoriginal"],
  xbox360: ["xbox360", "x360", "microsoftxbox360"],
  genesis: ["genesis", "megadrive", "md", "segagenesis", "segamegadrive", "segagenesismegadrive", "genesismegadrive", "megadrivegenesis", "mdgenesis", "segamd"],
  mastersystem: ["mastersystem", "sms", "segamastersystem", "mark3", "segamarkiii"],
  gamegear: ["gamegear", "gg", "segagamegear"],
  segacd: ["segacd", "megacd", "segamegacd", "segacdmegacd", "megacdsegacd", "scd"],
  sega32x: ["sega32x", "32x", "segagenesis32x", "megadrive32x", "genesis32x"],
  saturn: ["saturn", "segasaturn"],
  dreamcast: ["dreamcast", "dc", "segadreamcast"],
  atari2600: ["atari2600", "a2600", "2600", "atari26", "atari2600vcs"],
  atari7800: ["atari7800", "a7800", "7800", "atari78"],
  lynx: ["lynx", "atarilynx"],
  jaguar: ["jaguar", "atarijaguar", "atarijaguarcd"],
  pcengine: ["pcengine", "tg16", "turbografx16", "turbografx", "pcenginecd", "pcecd", "pce", "tgcd", "turbografxcd", "turbografx16pcengine", "pcenginesupergrafx", "supergrafx", "pcenginecdturbografxcd"],
  neogeo: ["neogeo", "neo", "neogeoaes", "neogeomvs", "aes", "mvs", "neogeocd", "neogeocdz", "snkneogeo", "snkneogeoaes", "snkneogeocd"],
  ngp: ["ngp", "ngpc", "neogeopocket", "neogeopocketcolor", "snkneogeopocket", "snkneogeopocketcolor"],
  arcade: ["arcade", "mame", "fbneo", "fba", "fbalpha", "cps1", "cps2", "cps3", "naomi", "atomiswave", "finalburnneo", "mameold", "mamenew", "mamearcade"],
  "3do": ["3do", "panasonic3do", "3dointeractivemultiplayer", "the3docompany"],
  wonderswan: ["wonderswan", "ws", "wsc", "wonderswancolor", "bandaiwonderswan", "bandaiwonderswancolor"],
  virtualboy: ["virtualboy", "vb", "nintendovirtualboy"],
  colecovision: ["colecovision", "coleco"],
  intellivision: ["intellivision", "intv", "mattelintellivision"],
  msx: ["msx", "msx1", "msx2", "msx2plus", "microsoftmsx", "microsoftmsx2"],
  c64: ["c64", "commodore64", "commodorec64"],
  amiga: ["amiga", "commodoreamiga", "amiga500", "amiga1200", "amigacd32", "cd32", "amigacdtv"],
};
const lookup = new Map<string, ConsoleId>();
const known = new Set<string>(consoles.map((c) => c.id));
for (const [id, names] of Object.entries(aliases)) {
  if (!known.has(id)) throw new Error(`Unknown console ${id}`);
  for (const name of names) lookup.set(name.replace(/[^a-z0-9]/g, ""), id as ConsoleId);
}
for (const c of consoles) {
  lookup.set(c.name.toLowerCase().replace(/[^a-z0-9]/g, ""), c.id);
}
lookup.delete("otherconsoles");
const companies = [
  "nintendo", "sony", "sega", "microsoft", "atari", "nec", "snk", "commodore",
  "bandai", "panasonic", "mattel", "coleco", "the",
];
/** Words that only say "this folder holds games", dropped before matching. */
const noise = new Set([
  "roms", "rom", "games", "game", "isos", "iso", "images", "image", "collection",
  "library", "files", "dumps", "dump", "console", "system", "systems", "complete", "full",
  "set", "sets", "romset", "romsets", "archive", "backup", "new", "old", "mini",
]);
/** Names that mean "a folder of system folders", not a system. */
const containers = new Set(["roms", "rom", "games", "emulation", "retrobat", "emulationstation", "launchbox", "isos", "library", "collection", "console", "consoles", "systems"]);

function keysFor(name: string): string[] {
  const base = name
    .toLowerCase()
    .replace(/&/g, " and ")
    .replace(/[([{].*?[)\]}]/g, " ");
  const tokens = base.split(/[^a-z0-9]+/).filter(Boolean);
  const kept = tokens.filter((t) => !noise.has(t));
  const tries = new Set<string>();
  for (const list of [tokens, kept]) {
    const joined = list.join("");
    if (joined) tries.add(joined);
    const noAnd = list.filter((t) => t !== "and").join("");
    if (noAnd) tries.add(noAnd);
    for (const company of companies) {
      if (joined.startsWith(company) && joined.length > company.length)
        tries.add(joined.slice(company.length));
    }
  }
  return [...tries];
}
/** The system a folder name most likely means, or undefined when unclear. */
export function detectSystem(folderName: string): ConsoleId | undefined {
  for (const key of keysFor(folderName)) {
    const hit = lookup.get(key);
    if (hit) return hit;
    if (/^mame\d*/.test(key) || /^fbneo|^fbalpha/.test(key)) return "arcade";
  }
  return undefined;
}
/** True for names like "Roms" or "Emulation" that hold one folder per system. */
export function looksLikeContainer(folderName: string) {
  return containers.has(folderName.toLowerCase().replace(/[^a-z0-9]/g, ""));
}
/** The profile that should run a console's folder: the saved choice, else the first that serves it. */
export function profileForFolder(folder: Pick<RomFolder, "platform" | "profileId">, profiles: EmulatorProfile[]) {
  const chosen = profiles.find((p) => p.id === folder.profileId);
  if (chosen && profileServes(chosen, folder.platform)) return chosen;
  return profiles.find((p) => profileServes(p, folder.platform));
}
export function folderLabel(path: string) {
  return path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;
}
