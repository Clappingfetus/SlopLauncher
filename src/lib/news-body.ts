// Steam announcements arrive as BBCode mixed with some HTML. They come from
// outside the app, so nothing here produces markup: the text is parsed into
// plain blocks that the reader draws itself, and only http(s) links and
// images from Steam's own image hosts survive.

export interface Inline {
  text: string;
  bold?: boolean;
  italic?: boolean;
  href?: string;
}
export type Block =
  | { kind: "heading"; level: 1 | 2 | 3; text: Inline[] }
  | { kind: "paragraph"; text: Inline[] }
  | { kind: "quote"; text: Inline[] }
  | { kind: "list"; ordered: boolean; items: Inline[][] }
  | { kind: "image"; src: string }
  | { kind: "rule" };

const IMAGE_HOSTS = new Set([
  "clan.fastly.steamstatic.com",
  "clan.akamai.steamstatic.com",
  "clan.cloudflare.steamstatic.com",
  "shared.fastly.steamstatic.com",
  "shared.akamai.steamstatic.com",
  "cdn.akamai.steamstatic.com",
  "cdn.cloudflare.steamstatic.com",
]);
const IMAGE_BASE = "https://clan.fastly.steamstatic.com/images/";

/** Only Steam's own image hosts over https; the app's CSP allows no others. */
export function safeImage(raw: string): string | undefined {
  try {
    const url = new URL(raw.trim());
    return url.protocol === "https:" && IMAGE_HOSTS.has(url.hostname) ? url.href : undefined;
  } catch {
    return undefined;
  }
}
export function safeLink(raw: string): string | undefined {
  try {
    const url = new URL(raw.trim());
    return url.protocol === "https:" || url.protocol === "http:" ? url.href : undefined;
  } catch {
    return undefined;
  }
}

const entities: Record<string, string> = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " " };
function decode(text: string) {
  return text.replace(/&(#x?[0-9a-f]+|[a-z]+);/gi, (whole, name: string) => {
    if (name[0] === "#") {
      const code = name[1].toLowerCase() === "x" ? parseInt(name.slice(2), 16) : parseInt(name.slice(1), 10);
      return code > 0 && code < 0x110000 ? String.fromCodePoint(code) : "";
    }
    return entities[name.toLowerCase()] ?? whole;
  });
}

const TOKEN =
  /\[(\/?)([a-z0-9*]+)(?:[= ]([^\]]*))?\]|<(\/?)([a-z0-9]+)([^>]*)>|(\r?\n)/gi;

export function parseNews(raw: string): Block[] {
  const source = raw
    .replace(/\{STEAM_CLAN_(?:LOC_)?IMAGE\}\/?/g, IMAGE_BASE)
    .slice(0, 80_000);
  const blocks: Block[] = [];
  let line: Inline[] = [];
  let context: "paragraph" | "heading" | "quote" | "item" = "paragraph";
  let level: 1 | 2 | 3 = 2;
  let list: { ordered: boolean; items: Inline[][] } | undefined;
  let listDepth = 0;
  let bold = 0;
  let italic = 0;
  const links: (string | undefined)[] = [];
  let image: string | undefined;
  let silent = 0; // inside <script> or <style>, whose text is never content

  const trimmed = (parts: Inline[]) => {
    const out = parts.map((p) => ({ ...p }));
    while (out.length && !out[0].text.trim()) out.shift();
    while (out.length && !out[out.length - 1].text.trim()) out.pop();
    if (out.length) {
      out[0].text = out[0].text.replace(/^\s+/, "");
      out[out.length - 1].text = out[out.length - 1].text.replace(/\s+$/, "");
    }
    return out;
  };
  const flush = () => {
    const text = trimmed(line);
    line = [];
    if (!text.length) return;
    if (context === "item" && list) list.items.push(text);
    else if (context === "heading") blocks.push({ kind: "heading", level, text });
    else if (context === "quote") blocks.push({ kind: "quote", text });
    else blocks.push({ kind: "paragraph", text });
  };
  const closeList = () => {
    flush();
    if (list?.items.length) blocks.push({ kind: "list", ordered: list.ordered, items: list.items });
    list = undefined;
    listDepth = 0;
    context = "paragraph";
  };
  const add = (text: string) => {
    if (!text || silent) return;
    if (image !== undefined) {
      image += text;
      return;
    }
    const clean = decode(text).replace(/[\u0000-\u0008\u000b-\u001f]/g, "").replace(/[ \t]+/g, " ");
    const href = links[links.length - 1];
    const part: Inline = { text: clean };
    if (bold) part.bold = true;
    if (italic) part.italic = true;
    if (href) part.href = href;
    line.push(part);
  };
  const image_end = () => {
    const src = image === undefined ? undefined : safeImage(decode(image));
    image = undefined;
    if (src) {
      flush();
      blocks.push({ kind: "image", src });
    }
  };
  const open = (name: string, arg: string | undefined, closing: boolean) => {
    switch (name) {
      case "b":
      case "strong":
        bold = Math.max(0, bold + (closing ? -1 : 1));
        break;
      case "i":
      case "em":
        italic = Math.max(0, italic + (closing ? -1 : 1));
        break;
      case "h1":
      case "h2":
      case "h3":
      case "h4":
      case "h5":
      case "h6":
        flush();
        if (closing) {
          context = list ? "item" : "paragraph";
        } else {
          context = "heading";
          level = name === "h1" ? 1 : name === "h2" ? 2 : 3;
        }
        break;
      case "quote":
      case "blockquote":
        flush();
        context = closing ? (list ? "item" : "paragraph") : "quote";
        break;
      case "p":
      case "div":
      case "br":
        if (name === "br" || closing || context === "paragraph") flush();
        break;
      case "hr":
        flush();
        blocks.push({ kind: "rule" });
        break;
      case "list":
      case "olist":
      case "ul":
      case "ol":
        if (closing) {
          if (listDepth > 0 && --listDepth === 0) closeList();
        } else if (listDepth++ === 0) {
          flush();
          list = { ordered: name === "olist" || name === "ol" || arg === "1", items: [] };
          context = "item";
        }
        break;
      case "*":
      case "li":
        if (!list) break;
        flush();
        context = "item";
        break;
      case "url":
      case "a":
        if (closing) links.pop();
        else links.push(arg !== undefined ? safeLink(arg.replace(/^["']|["']$/g, "")) : undefined);
        break;
      case "script":
      case "style":
        silent = Math.max(0, silent + (closing ? -1 : 1));
        break;
      case "img":
        if (closing) image_end();
        else image = "";
        break;
      default:
        break; // u, s, code, spoiler, previewyoutube and the rest only lose their markup
    }
  };

  let last = 0;
  for (const match of source.matchAll(TOKEN)) {
    add(source.slice(last, match.index));
    last = match.index + match[0].length;
    if (match[7] !== undefined) {
      if (image !== undefined) continue;
      if (context === "paragraph") flush();
      else add(" ");
      continue;
    }
    if (match[2] !== undefined) {
      const name = match[2].toLowerCase();
      // Steam spells a link target as [url=https://…]; an HTML-style body needs no handling.
      open(name, match[3], match[1] === "/");
    } else {
      const name = match[5].toLowerCase();
      const attrs = match[6] ?? "";
      if (name === "img" && !match[4]) {
        const src = /src\s*=\s*["']([^"']+)["']/i.exec(attrs)?.[1];
        const safe = src ? safeImage(decode(src)) : undefined;
        if (safe) {
          flush();
          blocks.push({ kind: "image", src: safe });
        }
      } else if (name === "a" && !match[4]) {
        const href = /href\s*=\s*["']([^"']+)["']/i.exec(attrs)?.[1];
        open("a", href ? decode(href) : undefined, false);
      } else open(name, undefined, !!match[4]);
    }
  }
  add(source.slice(last));
  image_end();
  closeList();
  flush();
  return blocks;
}

/** Plain text, used for the screen reader label and for tests. */
export const blockText = (block: Block) =>
  block.kind === "list"
    ? block.items.map((item) => item.map((p) => p.text).join("")).join(" ")
    : block.kind === "image" || block.kind === "rule"
      ? ""
      : block.text.map((p) => p.text).join("");
