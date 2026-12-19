import { expect, it } from "vitest";
import { createViewHistory, type View } from "./view-history";
const view = (page: View["page"], gameId: string | null = null, filter = "all"): View => ({
  page,
  gameId,
  filter,
  shelf: null,
});

it("steps back and forward and drops the forward branch on a new view", () => {
  const history = createViewHistory();
  history.record(view("home"));
  history.record(view("library"));
  history.record(view("library", "a"));
  expect(history.step(-1)).toEqual(view("library"));
  expect(history.step(-1)).toEqual(view("home"));
  expect(history.step(-1)).toBeUndefined();
  expect(history.step(1)).toEqual(view("library"));
  history.record(view("settings"));
  expect(history.step(1)).toBeUndefined();
});

it("ignores repeats and skips removed games", () => {
  const history = createViewHistory();
  history.record(view("home"));
  history.record(view("home"));
  history.record(view("library", "gone"));
  history.record(view("settings"));
  expect(history.step(-1, (v) => v.gameId !== "gone")).toEqual(view("home"));
});
