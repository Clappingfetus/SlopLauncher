import { emulatorPresets, consoleName, type EmulatorKind } from "./emulation";

/** One line on what each emulator is for. Download pages are opened by the app by id. */
const notes: Partial<Record<EmulatorKind, string>> = {
  duckstation: "Accurate, easy PlayStation 1 emulator.",
  pcsx2: "The standard PlayStation 2 emulator.",
  rpcs3: "PlayStation 3 emulator with a large compatibility list.",
  shadps4: "Early but fast-moving PlayStation 4 emulator.",
  switch: "Eden, the active Yuzu-style Switch emulator.",
  ryujinx: "Ryubing, the maintained Ryujinx fork for Switch.",
  citron: "Yuzu-style Switch emulator. No verified official site, so no link here.",
  dolphin: "GameCube and Wii emulator.",
  cemu: "Wii U emulator.",
  retroarch: "One app with a core for almost every classic system.",
  mesen: "Accurate NES, SNES, Game Boy and PC Engine emulator.",
  snes9x: "Fast, simple Super Nintendo emulator.",
  project64: "Long-running Nintendo 64 emulator.",
  mgba: "Game Boy, Game Boy Color and Game Boy Advance emulator.",
  melonds: "Nintendo DS emulator.",
  azahar: "Nintendo 3DS emulator, the successor to Citra.",
  blastem: "Accurate Sega Genesis / Mega Drive emulator.",
  flycast: "Sega Dreamcast and Naomi arcade emulator.",
  ppsspp: "PlayStation Portable emulator.",
  xemu: "Original Xbox emulator.",
  xenia: "Xbox 360 emulator.",
};
/** Emulators without a listed official website. */
const noSite = new Set<EmulatorKind>(["citron"]);

export interface CatalogEntry {
  id: EmulatorKind;
  name: string;
  note: string;
  consoles: string[];
  hasSite: boolean;
}
export function emulatorCatalog(): CatalogEntry[] {
  return emulatorPresets
    .filter((p) => p.id !== "custom")
    .map((p) => ({
      id: p.id,
      name: p.name,
      note: notes[p.id] ?? "",
      consoles: p.consoles.map((c) => consoleName(c)),
      hasSite: !noSite.has(p.id),
    }));
}
