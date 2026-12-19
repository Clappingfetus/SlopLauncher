import type { Game } from "./types";
export const consoles = [
  { id: "ps1", name: "PlayStation", igdb: 7 },
  { id: "ps2", name: "PlayStation 2", igdb: 8 },
  { id: "ps3", name: "PlayStation 3", igdb: 9 },
  { id: "ps4", name: "PlayStation 4", igdb: 48 },
  { id: "switch", name: "Nintendo Switch", igdb: 130 },
  { id: "gamecube", name: "Nintendo GameCube", igdb: 21 },
  { id: "wiiu", name: "Nintendo Wii U", igdb: 41 },
  { id: "nes", name: "Nintendo NES", igdb: 18 },
  { id: "snes", name: "Super Nintendo", igdb: 19 },
  { id: "n64", name: "Nintendo 64", igdb: 4 },
  { id: "gb", name: "Game Boy", igdb: 33 },
  { id: "gbc", name: "Game Boy Color", igdb: 22 },
  { id: "gba", name: "Game Boy Advance", igdb: 24 },
  { id: "nds", name: "Nintendo DS", igdb: 20 },
  { id: "n3ds", name: "Nintendo 3DS", igdb: 37 },
  { id: "wii", name: "Nintendo Wii", igdb: 5 },
  { id: "genesis", name: "Sega Genesis / Mega Drive", igdb: 29 },
  { id: "mastersystem", name: "Sega Master System", igdb: 64 },
  { id: "gamegear", name: "Sega Game Gear", igdb: 35 },
  { id: "segacd", name: "Sega CD", igdb: 78 },
  { id: "sega32x", name: "Sega 32X", igdb: 30 },
  { id: "saturn", name: "Sega Saturn", igdb: 32 },
  { id: "dreamcast", name: "Sega Dreamcast", igdb: 23 },
  { id: "psp", name: "PlayStation Portable", igdb: 38 },
  { id: "xbox", name: "Xbox", igdb: 11 },
  { id: "xbox360", name: "Xbox 360", igdb: 12 },
  { id: "atari2600", name: "Atari 2600", igdb: 59 },
  { id: "atari7800", name: "Atari 7800", igdb: 60 },
  { id: "lynx", name: "Atari Lynx", igdb: 61 },
  { id: "jaguar", name: "Atari Jaguar", igdb: 62 },
  { id: "pcengine", name: "PC Engine / TurboGrafx-16", igdb: 86 },
  { id: "neogeo", name: "Neo Geo", igdb: 80 },
  { id: "ngp", name: "Neo Geo Pocket", igdb: 119 },
  { id: "arcade", name: "Arcade (MAME)", igdb: 52 },
  { id: "3do", name: "3DO", igdb: 50 },
  { id: "wonderswan", name: "WonderSwan", igdb: 57 },
  { id: "virtualboy", name: "Virtual Boy", igdb: 87 },
  { id: "colecovision", name: "ColecoVision", igdb: 68 },
  { id: "intellivision", name: "Intellivision", igdb: 67 },
  { id: "msx", name: "MSX", igdb: 27 },
  { id: "c64", name: "Commodore 64", igdb: 15 },
  { id: "amiga", name: "Commodore Amiga", igdb: 16 },
  { id: "other", name: "Other consoles", igdb: undefined },
] as const;
export type ConsoleId = (typeof consoles)[number]["id"];
export const emulatorPresets = [
  {
    id: "duckstation",
    name: "DuckStation",
    consoles: ["ps1"],
    args: ["-batch", "--", "{game}"],
  },
  {
    id: "pcsx2",
    name: "PCSX2",
    consoles: ["ps2"],
    args: ["-batch", "--", "{game}"],
  },
  {
    id: "rpcs3",
    name: "RPCS3",
    consoles: ["ps3"],
    args: ["--no-gui", "{game}"],
  },
  { id: "shadps4", name: "shadPS4", consoles: ["ps4"], args: ["-g", "{game}"] },
  {
    id: "switch",
    name: "Eden (Yuzu-compatible)",
    consoles: ["switch"],
    args: ["-g", "{game}"],
  },
  {
    id: "ryujinx",
    name: "Ryubing / Ryujinx",
    consoles: ["switch"],
    args: ["{game}"],
  },
  {
    id: "dolphin",
    name: "Dolphin",
    consoles: ["gamecube", "wii"],
    args: ["-b", "-e", "{game}"],
  },
  { id: "cemu", name: "Cemu", consoles: ["wiiu"], args: ["-g", "{game}"] },
  {
    id: "retroarch",
    name: "RetroArch",
    consoles: [
      "ps1",
      "ps2",
      "gamecube",
      "other",
      "nes",
      "snes",
      "n64",
      "gb",
      "gbc",
      "gba",
      "nds",
      "n3ds",
      "wii",
      "genesis",
      "mastersystem",
      "gamegear",
      "segacd",
      "sega32x",
      "saturn",
      "dreamcast",
      "psp",
      "atari2600",
      "atari7800",
      "lynx",
      "jaguar",
      "pcengine",
      "neogeo",
      "ngp",
      "arcade",
      "3do",
      "wonderswan",
      "virtualboy",
      "colecovision",
      "intellivision",
      "msx",
      "c64",
      "amiga",
    ],
    args: ["-L", "{core}", "{game}"],
  },
  {
    id: "mesen",
    name: "Mesen",
    consoles: ["nes", "snes", "gb", "gbc", "gba", "pcengine", "mastersystem", "gamegear"],
    args: ["{game}"],
  },
  {
    id: "snes9x",
    name: "Snes9x",
    consoles: ["snes"],
    args: ["{game}"],
  },
  {
    id: "project64",
    name: "Project64",
    consoles: ["n64"],
    args: ["{game}"],
  },
  {
    id: "mgba",
    name: "mGBA",
    consoles: ["gb", "gbc", "gba"],
    args: ["-f", "{game}"],
  },
  {
    id: "melonds",
    name: "melonDS",
    consoles: ["nds"],
    args: ["{game}"],
  },
  {
    id: "azahar",
    name: "Azahar / Citra-compatible",
    consoles: ["n3ds"],
    args: ["{game}"],
  },
  {
    id: "blastem",
    name: "BlastEm",
    consoles: ["genesis"],
    args: ["{game}"],
  },
  {
    id: "flycast",
    name: "Flycast",
    consoles: ["dreamcast", "arcade"],
    args: ["{game}"],
  },
  {
    id: "ppsspp",
    name: "PPSSPP",
    consoles: ["psp"],
    args: ["{game}"],
  },
  {
    id: "xemu",
    name: "xemu",
    consoles: ["xbox"],
    args: ["-dvd_path", "{game}"],
  },
  {
    id: "xenia",
    name: "Xenia",
    consoles: ["xbox360"],
    args: ["{game}"],
  },
  {
    id: "citron",
    name: "Citron (Yuzu-compatible)",
    consoles: ["switch"],
    args: ["-g", "{game}"],
  },
  {
    id: "custom",
    name: "Custom emulator",
    consoles: consoles.map((p) => p.id),
    args: ["{game}"],
  },
] as const;
export type EmulatorKind = (typeof emulatorPresets)[number]["id"];
export interface EmulatorProfile {
  id: string;
  name: string;
  platform: ConsoleId;
  kind: EmulatorKind;
  executable: string;
  corePath?: string;
  arguments: string[];
  /** Other consoles this (custom) emulator also runs. */
  extraPlatforms?: ConsoleId[];
  /** Game file types it accepts; empty uses the console defaults. */
  extensions?: string[];
  /** Folder the emulator starts in; empty uses its own folder. */
  workingDir?: string;
}
export interface EmulatedCopy {
  retroAchievementsGameId?: number;
  platform: ConsoleId;
  profileId: string;
  gamePath: string;
  /** A RetroArch core for this game instead of the profile's. */
  core?: string;
  /** Screen look for this game; unset follows the system's. */
  look?: string;
}
export interface EmulatedGameInput {
  title: string;
  profileId: string;
  gamePath: string;
  platform?: ConsoleId;
}
/** True when a profile runs games for this console. */
export function profileServes(profile: EmulatorProfile, platform: ConsoleId) {
  return profile.platform === platform || !!profile.extraPlatforms?.includes(platform);
}
const consoleMakers: [string, string[]][] = [
  ["Nintendo", ["nes", "snes", "n64", "gamecube", "wii", "wiiu", "switch", "gb", "gbc", "gba", "nds", "n3ds", "virtualboy"]],
  ["Sony", ["ps1", "ps2", "ps3", "ps4", "psp"]],
  ["Microsoft", ["xbox", "xbox360", "msx"]],
  ["Sega", ["mastersystem", "genesis", "segacd", "sega32x", "saturn", "dreamcast", "gamegear"]],
  ["Atari", ["atari2600", "atari7800", "lynx", "jaguar"]],
  ["Other classic systems", ["pcengine", "neogeo", "ngp", "arcade", "3do", "wonderswan", "colecovision", "intellivision", "c64", "amiga", "other"]],
];
/** Consoles grouped by maker for the Systems dropdown; anything unlisted lands in the last group. */
export function consoleGroups() {
  const listed = new Set(consoleMakers.flatMap(([, ids]) => ids));
  return consoleMakers.map(([maker, ids], index, all) => ({
    maker,
    items: [
      ...ids.flatMap((id) => consoles.filter((c) => c.id === id)),
      ...(index === all.length - 1 ? consoles.filter((c) => !listed.has(c.id)) : []),
    ],
  }));
}
export function consoleName(id?: string) {
  return consoles.find((p) => p.id === id)?.name ?? "Emulated";
}
/** The names players use, for tight spots such as the caption under a cover. */
const shortNames: Record<ConsoleId, string> = {
  ps1: "PS1", ps2: "PS2", ps3: "PS3", ps4: "PS4", psp: "PSP",
  nes: "NES", snes: "SNES", n64: "N64", gamecube: "GameCube", wii: "Wii",
  wiiu: "Wii U", switch: "Switch", gb: "GB", gbc: "GBC", gba: "GBA",
  nds: "DS", n3ds: "3DS", virtualboy: "Virtual Boy",
  genesis: "Genesis", mastersystem: "Master System", gamegear: "Game Gear",
  segacd: "Sega CD", sega32x: "32X", saturn: "Saturn", dreamcast: "Dreamcast",
  xbox: "Xbox", xbox360: "X360",
  atari2600: "2600", atari7800: "7800", lynx: "Lynx", jaguar: "Jaguar",
  pcengine: "TG-16", neogeo: "Neo Geo", ngp: "NGP", arcade: "Arcade",
  "3do": "3DO", wonderswan: "WonderSwan", colecovision: "ColecoVision",
  intellivision: "Intellivision", msx: "MSX", c64: "C64", amiga: "Amiga",
  other: "Other",
};
export function consoleShortName(id?: string) {
  return shortNames[id as ConsoleId] ?? "Emulated";
}
export function presetsFor(platform: ConsoleId) {
  return emulatorPresets.filter((p) =>
    (p.consoles as readonly string[]).includes(platform),
  );
}
export function emulatedPlatform(game: Game) {
  const platforms = [
    ...new Set(
      game.copies.flatMap((c) => (c.emulation ? [c.emulation.platform] : [])),
    ),
  ];
  return platforms.length === 1 &&
    game.copies.every((c) => c.source === "emulated")
    ? platforms[0]
    : undefined;
}
