import { describe, expect, it } from "vitest";
import { get } from "svelte/store";
import { createScrapeLog, describeData, scrapeLogLimit } from "./scrape-log";
import type { Game } from "./types";

const game = {
  title: "Chrono Trigger",
  copies: [{ id: "a", source: "emulated", emulation: { platform: "snes" } }],
} as unknown as Game;

describe("scrape log", () => {
  it("shows a lookup while it runs and what came back", () => {
    let time = 1000;
    const log = createScrapeLog(() => time);
    const finish = log.start(game, "libretro");
    expect(get(log)[0]).toMatchObject({ title: "Chrono Trigger", emulated: true, status: "searching" });
    time = 1400;
    finish({ status: "ready", data: { cover: "x", year: 1995 } });
    expect(get(log)).toHaveLength(1);
    expect(get(log)[0]).toMatchObject({ status: "ready", detail: "cover, release 1995", ms: 400 });
  });
  it("keeps only the newest entries", () => {
    const log = createScrapeLog();
    for (let i = 0; i < scrapeLogLimit + 5; i++) log.start(game, "launchbox");
    expect(get(log)).toHaveLength(scrapeLogLimit);
  });
  it("describes an empty result as nothing", () => {
    expect(describeData(undefined)).toBe("");
  });
});
