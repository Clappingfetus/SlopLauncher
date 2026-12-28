import { describe, expect, it } from "vitest";
import { defaultTabs, moveTab, renameTab, resolveTabs, retarget, tabDefs, toPrefs } from "./bp-tabs";
import type { Game, GameCollection } from "./types";

const game = (source: string) => ({ id: source, copies: [{ source }] }) as unknown as Game;
const collection = { id: "c1", name: "Backlog", gameIds: [] } as unknown as GameCollection;

describe("big picture tabs", () => {
  it("gives Emulated, Manual and PC Ports their own tabs by default", () => {
    const tabs = resolveTabs(undefined, tabDefs([], []));
    expect(tabs.map((t) => t.label)).toEqual(["Home", "Library", "Emulated", "Manual", "PC Ports", "Search", "Stats", "Settings"]);
  });
  it("offers new sources and collections as they appear", () => {
    const defs = tabDefs([game("newstore")], [collection]);
    expect(defs.some((d) => d.id === "source:newstore")).toBe(true);
    expect(defs.find((d) => d.id === "collection:c1")?.label).toBe("Backlog");
  });
  it("drops a tab whose collection is gone but never loses Settings", () => {
    const tabs = resolveTabs([{ id: "collection:gone" }, { id: "home" }, { id: "home" }], tabDefs([], []));
    expect(tabs.map((t) => t.id)).toEqual(["home", "settings"]);
  });
  it("follows a renamed collection and keeps a custom name", () => {
    const tabs = resolveTabs([{ id: "collection:c1" }, { id: "home", label: "Start" }], tabDefs([], [{ ...collection, name: "Later" }]));
    expect(tabs[0].label).toBe("Later");
    expect(tabs[1].label).toBe("Start");
    expect(toPrefs(tabs).slice(0, 2)).toEqual([{ id: "collection:c1" }, { id: "home", label: "Start" }]);
  });
  it("reorders, renames and retargets", () => {
    const tabs = resolveTabs(defaultTabs, tabDefs([], []));
    expect(moveTab(tabs, 0, 1)[0].id).toBe("library");
    expect(moveTab(tabs, 0, -1)).toBe(tabs);
    expect(renameTab(tabs, "home", "Start").find((t) => t.id === "home")?.renamed).toBe(true);
    expect(renameTab(renameTab(tabs, "home", "Start"), "home", "").find((t) => t.id === "home")?.label).toBe("Home");
    const defs = tabDefs([], []);
    expect(retarget(tabs, 2, defs.find((d) => d.id === "favorites")!)[2].id).toBe("favorites");
    expect(retarget(tabs, 2, defs.find((d) => d.id === "home")!)).toBe(tabs);
  });
});
