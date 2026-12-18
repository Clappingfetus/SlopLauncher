import { profileServes, type ConsoleId, type EmulatorProfile } from "./emulation";

/** Puts a system's chosen profile first, so later additions use it too. */
export function preferProfile(
  profiles: EmulatorProfile[],
  system: string,
  id: string,
): EmulatorProfile[] {
  const chosen = profiles.find((p) => p.id === id);
  const first = profiles.findIndex((p) => profileServes(p, system as ConsoleId));
  if (!chosen || first < 0 || profiles[first].id === id) return profiles;
  const rest = profiles.filter((p) => p.id !== id);
  return [...rest.slice(0, first), chosen, ...rest.slice(first)];
}
