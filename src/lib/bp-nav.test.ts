import { describe, expect, it } from "vitest";
import { nextPosition } from "./bp-nav";

describe("big picture navigation", () => {
  it("moves within a row and stops at the ends", () => {
    expect(nextPosition([3], 0, 0, "left")).toEqual([0, 0]);
    expect(nextPosition([3], 0, 1, "right")).toEqual([0, 2]);
    expect(nextPosition([3], 0, 2, "right")).toEqual([0, 2]);
  });
  it("returns to where a shelf was left and keeps a grid column", () => {
    expect(nextPosition([5, 5], 0, 4, "down", () => 1)).toEqual([1, 1]);
    expect(nextPosition([5, 3], 0, 4, "down")).toEqual([1, 2]);
    expect(nextPosition([2, 0, 2], 0, 1, "down")).toEqual([2, 1]);
    expect(nextPosition([2], 0, 1, "up")).toEqual([0, 1]);
  });
});
