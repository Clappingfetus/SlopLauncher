import { newsArticle } from "./backend";
import { parseNews, type Block } from "./news-body";
import type { Game } from "./types";

export interface NewsItem {
  id: string;
  title: string;
  url: string;
  date: number;
  summary: string;
}

/** News is keyed to the Steam copy, so a rematched game never shows another game's article. */
export function steamApp(game: Game): number | undefined {
  const id = Number(game.copies.find((copy) => copy.source === "steam")?.sourceId);
  return Number.isInteger(id) && id > 0 ? id : undefined;
}

const cache = new Map<string, Block[]>();
const pending = new Map<string, Promise<Block[]>>();

/** One request per article; a failed request is not remembered. */
export function loadArticle(app: number, id: string): Promise<Block[]> {
  const key = `${app}:${id}`;
  const hit = cache.get(key);
  if (hit) return Promise.resolve(hit);
  let request = pending.get(key);
  if (!request) {
    request = newsArticle(app, id)
      .then((raw) => {
        const blocks = parseNews(raw);
        if (cache.size >= 30) cache.delete(cache.keys().next().value!);
        cache.set(key, blocks);
        return blocks;
      })
      .finally(() => pending.delete(key));
    pending.set(key, request);
  }
  return request;
}
