import { describe, expect, it } from "vitest";
import { blockText, parseNews } from "./news-body";

describe("parseNews", () => {
  it("builds headings, paragraphs and lists from BBCode", () => {
    const blocks = parseNews("[h1]Patch 1.2[/h1]\nSome [b]bold[/b] news\n[list]\n[*]Fix one\n[*]Fix two\n[/list]");
    expect(blocks.map((b) => b.kind)).toEqual(["heading", "paragraph", "list"]);
    expect(blockText(blocks[0])).toBe("Patch 1.2");
    const paragraph = blocks[1];
    expect(paragraph.kind === "paragraph" && paragraph.text.some((p) => p.bold && p.text === "bold")).toBe(true);
    expect(blocks[2].kind === "list" && blocks[2].items.length).toBe(2);
  });

  it("never produces markup from untrusted text", () => {
    const blocks = parseNews('<script>alert(1)</script><img src="https://evil.example/x.png" onerror="x()">[img]javascript:alert(1)[/img]hello');
    expect(blocks.some((b) => b.kind === "image")).toBe(false);
    expect(JSON.stringify(blocks)).not.toContain("evil.example");
    expect(blocks.map(blockText).join(" ")).toContain("hello");
  });

  it("keeps only http(s) links", () => {
    const [block] = parseNews("[url=javascript:alert(1)]bad[/url] [url=https://example.com/a]good[/url]");
    const parts = block.kind === "paragraph" ? block.text : [];
    expect(parts.find((p) => p.text === "bad")?.href).toBeUndefined();
    expect(parts.find((p) => p.text === "good")?.href).toBe("https://example.com/a");
  });

  it("resolves Steam image placeholders to Steam's image host", () => {
    const blocks = parseNews("[img]{STEAM_CLAN_IMAGE}/44/abc.png[/img]");
    expect(blocks).toEqual([{ kind: "image", src: "https://clan.fastly.steamstatic.com/images/44/abc.png" }]);
  });

  it("drops script and style text instead of showing it", () => {
    const blocks = parseNews("Hi<script>alert(1)</script> there<style>p{color:red}</style>");
    expect(blocks.map(blockText).join(" ")).toBe("Hi there");
  });

  it("survives unbalanced and empty input", () => {
    expect(parseNews("")).toEqual([]);
    expect(() => parseNews("[b][i][list][*]x[/url][/h1]<p><b>")).not.toThrow();
  });
});
