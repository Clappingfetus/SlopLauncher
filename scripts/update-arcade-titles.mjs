// Rebuilds src-tauri/data/arcade-titles.tsv.gz, the table that turns arcade ROM
// set names (sf2.zip) into titles. See docs/ARCADE-TITLES.md for the downloads.
//   node scripts/update-arcade-titles.mjs <mame listxml .xml> <FBNeo arcade .dat>
import { createReadStream, mkdirSync, writeFileSync } from "node:fs";
import { createInterface } from "node:readline";
import { gzipSync } from "node:zlib";

const [mame, fbneo] = process.argv.slice(2);
if (!mame || !fbneo) {
  console.error("Usage: node scripts/update-arcade-titles.mjs <mame.xml> <fbneo arcade.dat>");
  process.exit(1);
}

const entities = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'" };
const decode = (s) =>
  s.replace(/&(#x?[0-9a-fA-F]+|\w+);/g, (all, e) =>
    e[0] === "#"
      ? String.fromCodePoint(e[1] === "x" ? parseInt(e.slice(2), 16) : Number(e.slice(1)))
      : (entities[e] ?? all),
  );
const attr = (tag, name) => tag.match(new RegExp(`\\s${name}="([^"]*)"`))?.[1];

/** Reads <machine>/<game> entries. BIOS and device sets keep an empty title. */
async function read(file) {
  const found = new Map();
  let current;
  for await (const line of createInterface({ input: createReadStream(file), crlfDelay: Infinity })) {
    const open = line.match(/<(?:machine|game)\s[^>]*>/)?.[0];
    if (open) {
      current = {
        name: attr(open, "name")?.toLowerCase(),
        support: attr(open, "isbios") === "yes" || attr(open, "isdevice") === "yes",
      };
      continue;
    }
    const description = current && line.match(/<description>(.*)<\/description>/)?.[1];
    if (!description) continue;
    const title = decode(description).replace(/\s+/g, " ").trim();
    if (current.name && title) found.set(current.name, current.support ? "" : title);
    current = undefined;
  }
  return found;
}

const titles = await read(mame);
const fromMame = titles.size;
for (const [name, title] of await read(fbneo)) if (!titles.has(name)) titles.set(name, title);
if (fromMame < 30_000 || titles.size === fromMame) throw new Error("The input lists look incomplete.");
const table = [...titles]
  .sort(([a], [b]) => (a < b ? -1 : 1))
  .map(([name, title]) => `${name}\t${title}\n`)
  .join("");
mkdirSync("src-tauri/data", { recursive: true });
const packed = gzipSync(table, { level: 9 });
writeFileSync("src-tauri/data/arcade-titles.tsv.gz", packed);
console.log(`${fromMame} MAME + ${titles.size - fromMame} FBNeo-only sets, ${packed.length} bytes`);
