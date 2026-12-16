export interface StoreGame {
  appId: number;
  title: string;
  released: string;
  price: string | null;
  image: string;
}
export interface StoreFeed {
  fetchedAt: number;
  released: StoreGame[];
  upcoming: StoreGame[];
  warning?: string;
}

export const storefronts = [
  { id: "steam", name: "Steam", url: "https://store.steampowered.com/" },
  { id: "epic", name: "Epic Games", url: "https://store.epicgames.com/" },
  { id: "gog", name: "GOG", url: "https://www.gog.com/" },
  { id: "itch", name: "itch.io", url: "https://itch.io/games" },
  { id: "ggdeals", name: "gg.deals", url: "https://gg.deals/" },
] as const;

export const genres = [
  ["all", "All"],
  ["action", "Action"],
  ["adventure", "Adventure"],
  ["rpg", "RPG"],
  ["strategy", "Strategy"],
  ["simulation", "Simulation"],
  ["horror", "Horror"],
  ["indie", "Indie"],
  ["puzzle", "Puzzle"],
  ["racing", "Racing"],
  ["sports", "Sports"],
] as const;
export type Genre = (typeof genres)[number][0];

export const storePage = (appId: number) =>
  `https://store.steampowered.com/app/${appId}/`;

/** "Dec 11, 2026" as a time; NaN for "Q1 2027", "Coming soon" and the like. */
export const exactDate = (released: string) =>
  /^[A-Z][a-z]{2} \d{1,2}, \d{4}$/.test(released)
    ? Date.parse(released)
    : NaN;

const DAY = 86_400_000;
const RECENT_DAYS = 120;

// Steam's lists keep its popularity order but include older games that are
// having a moment, and titles that have shipped since they were wishlisted.
export const recentlyReleased = (games: StoreGame[], now: number) =>
  games.filter((game) => {
    const age = now - exactDate(game.released);
    return age >= 0 && age <= RECENT_DAYS * DAY;
  });
export const stillUpcoming = (games: StoreGame[], now: number) =>
  games.filter((game) => !(exactDate(game.released) <= now - DAY));
