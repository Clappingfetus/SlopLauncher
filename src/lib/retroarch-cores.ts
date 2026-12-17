import { emulatorPresets, profileServes, type ConsoleId, type EmulatorProfile } from "./emulation";

export interface CoreChoice {
  /** File name, such as snes9x_libretro.dll. */
  file: string;
  name: string;
}
const c = (file: string, name: string): CoreChoice => ({ file: `${file}_libretro.dll`, name });
/** Recommended cores for each system, best first. */
export const recommendedCores: Partial<Record<ConsoleId, CoreChoice[]>> = {
  nes: [c("mesen", "Mesen"), c("nestopia", "Nestopia UE"), c("fceumm", "FCEUmm")],
  snes: [c("snes9x", "Snes9x"), c("bsnes", "bsnes"), c("mesen-s", "Mesen-S")],
  n64: [c("mupen64plus_next", "Mupen64Plus-Next"), c("parallel_n64", "ParaLLEl N64")],
  gb: [c("gambatte", "Gambatte"), c("sameboy", "SameBoy"), c("mgba", "mGBA")],
  gbc: [c("gambatte", "Gambatte"), c("sameboy", "SameBoy"), c("mgba", "mGBA")],
  gba: [c("mgba", "mGBA"), c("vba_next", "VBA Next"), c("gpsp", "gpSP")],
  nds: [c("melondsds", "melonDS DS"), c("melonds", "melonDS"), c("desmume", "DeSmuME")],
  n3ds: [c("citra", "Citra")],
  gamecube: [c("dolphin", "Dolphin")],
  wii: [c("dolphin", "Dolphin")],
  ps1: [c("swanstation", "SwanStation"), c("beetle_psx_hw", "Beetle PSX HW"), c("pcsx_rearmed", "PCSX ReARMed")],
  ps2: [c("pcsx2", "LRPS2 / PCSX2")],
  psp: [c("ppsspp", "PPSSPP")],
  genesis: [c("genesis_plus_gx", "Genesis Plus GX"), c("picodrive", "PicoDrive")],
  mastersystem: [c("genesis_plus_gx", "Genesis Plus GX"), c("picodrive", "PicoDrive"), c("gearsystem", "Gearsystem")],
  gamegear: [c("genesis_plus_gx", "Genesis Plus GX"), c("gearsystem", "Gearsystem")],
  segacd: [c("genesis_plus_gx", "Genesis Plus GX"), c("picodrive", "PicoDrive")],
  sega32x: [c("picodrive", "PicoDrive")],
  saturn: [c("mednafen_saturn", "Beetle Saturn"), c("yabause", "Yabause"), c("kronos", "Kronos")],
  dreamcast: [c("flycast", "Flycast")],
  atari2600: [c("stella", "Stella")],
  atari7800: [c("prosystem", "ProSystem")],
  lynx: [c("handy", "Handy"), c("mednafen_lynx", "Beetle Lynx")],
  jaguar: [c("virtualjaguar", "Virtual Jaguar")],
  pcengine: [c("mednafen_pce", "Beetle PCE"), c("mednafen_pce_fast", "Beetle PCE Fast")],
  neogeo: [c("fbneo", "FinalBurn Neo"), c("geolith", "Geolith")],
  ngp: [c("mednafen_ngp", "Beetle NeoGeo Pocket")],
  arcade: [c("fbneo", "FinalBurn Neo"), c("mame", "MAME"), c("mame2003_plus", "MAME 2003-Plus")],
  "3do": [c("opera", "Opera")],
  wonderswan: [c("mednafen_wswan", "Beetle Cygne")],
  virtualboy: [c("mednafen_vb", "Beetle VB")],
  colecovision: [c("bluemsx", "blueMSX"), c("gearcoleco", "Gearcoleco")],
  intellivision: [c("freeintv", "FreeIntv")],
  msx: [c("bluemsx", "blueMSX"), c("fmsx", "fMSX")],
  c64: [c("vice_x64", "VICE x64")],
  amiga: [c("puae", "PUAE")],
};
const key = (file: string) => file.toLowerCase();

export interface CoreReport {
  /** Systems with at least one installed core, using the best installed one. */
  ready: { platform: ConsoleId; core: CoreChoice }[];
  /** Systems wanted but without any installed core. */
  missing: { platform: ConsoleId; suggested: CoreChoice[] }[];
}
export function analyzeCores(installed: string[], wanted: ConsoleId[]): CoreReport {
  const have = new Set(installed.map(key));
  const ready: CoreReport["ready"] = [];
  const missing: CoreReport["missing"] = [];
  for (const platform of wanted) {
    const options = recommendedCores[platform];
    if (!options) continue;
    const core = options.find((o) => have.has(key(o.file)));
    if (core) ready.push({ platform, core });
    else missing.push({ platform, suggested: options.slice(0, 2) });
  }
  return { ready, missing };
}
/** Systems whose installed cores we have no recommendation for, so nothing is hidden from the person. */
export function otherCores(installed: string[]) {
  const known = new Set(Object.values(recommendedCores).flat().map((o) => key(o!.file)));
  return installed.filter((f) => !known.has(key(f)));
}
/** A RetroArch profile for one system using one installed core. */
export function coreProfile(
  base: Pick<EmulatorProfile, "executable" | "workingDir">,
  platform: ConsoleId,
  core: CoreChoice,
  coresDir: string,
  systemName: string,
): EmulatorProfile {
  const preset = emulatorPresets.find((p) => p.id === "retroarch")!;
  return {
    id: crypto.randomUUID(),
    name: `RetroArch · ${systemName} (${core.name})`,
    platform,
    kind: "retroarch",
    executable: base.executable,
    corePath: `${coresDir.replace(/[\\/]+$/, "")}\\${core.file}`,
    arguments: [...preset.args],
    workingDir: base.workingDir,
  };
}
/** True when a RetroArch profile already runs this system. */
export function hasRetroArchProfile(profiles: EmulatorProfile[], platform: ConsoleId) {
  return profiles.some((p) => p.kind === "retroarch" && profileServes(p, platform));
}
