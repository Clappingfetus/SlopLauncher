<script lang="ts">
  import { ArrowUpRight } from "@lucide/svelte";
  import { artworkIdentity, selectedArtwork } from "../lib/artwork";
  import { openResource } from "../lib/backend";
  import { currentResult } from "../lib/enrichment-identity";
  import type { Game } from "../lib/types";

  let { game, revision }: { game: Game; revision: number } = $props();
  let screenscraper = $derived(
    currentResult(game, "screenscraper", revision)?.data,
  );
  let thumbnails = $derived(currentResult(game, "libretro", revision)?.data);
  let launchbox = $derived(currentResult(game, "launchbox", revision)?.data);
  let igdb = $derived(currentResult(game, "igdb", revision)?.data);
  let steamgriddb = $derived(
    currentResult(game, "steamgriddb", revision)?.data,
  );
  type Credit = { key: string; url: string; label: string };
  let links = $derived.by(() => {
    const credits: Credit[] = [];
    for (const slot of ["cover", "hero"] as const) {
      const asset = selectedArtwork(game, slot);
      if (asset?.page) {
        const label =
          slot === "cover" ? "Selected box art" : "Selected background";
        credits.push({
          key: slot,
          url: asset.page,
          label: asset.author ? `${label} by ${asset.author}` : label,
        });
      }
    }
    if (screenscraper?.url)
      credits.push({
        key: "screenscraper",
        url: screenscraper.url,
        label: "Console information & artwork from ScreenScraper",
      });
    if (thumbnails?.url)
      credits.push({
        key: "libretro",
        url: thumbnails.url,
        label: "Box art from libretro-thumbnails",
      });
    if (launchbox?.url)
      credits.push({
        key: "launchbox",
        url: launchbox.url,
        label: "Game information & artwork from LaunchBox Games Database",
      });
    if (igdb?.url)
      credits.push({
        key: "igdb",
        url: igdb.url,
        label: "Game information from IGDB",
      });
    if (steamgriddb?.url)
      credits.push({
        key: "steamgriddb",
        url: steamgriddb.artworkPage ?? steamgriddb.url,
        label: `SteamGridDB match · ${steamgriddb.author ?? "SteamGridDB contributors"}`,
      });
    return credits;
  });
  let identity = $derived(
    JSON.stringify([game.addedAt, artworkIdentity(game), revision]),
  );
  let latestOpen: symbol | undefined;
  let failure = $state.raw<{
    identity: string;
    link: Credit;
    message: string;
  }>();
  $effect(() => {
    void identity;
    failure = undefined;
    return () => {
      latestOpen = undefined;
    };
  });

  function currentLink(link: Credit) {
    return links.some(({ key, url }) => key === link.key && url === link.url);
  }

  async function open(event: MouseEvent, link: Credit) {
    event.preventDefault();
    const request = Symbol();
    const openedIdentity = identity;
    latestOpen = request;
    failure = undefined;
    try {
      await openResource(link.url);
    } catch (error) {
      if (
        latestOpen === request &&
        identity === openedIdentity &&
        currentLink(link)
      )
        failure = { identity: openedIdentity, link, message: String(error) };
    }
  }
</script>

{#if links.length || screenscraper || thumbnails || igdb || steamgriddb}
  <details class="metadata-credits">
    <summary>Metadata & artwork credits</summary>
    {#each links as link (link.key)}
      <a href={link.url} onclick={(event) => open(event, link)}>
        {link.label}
        <ArrowUpRight size={12} />
      </a>
    {/each}
    {#if failure && failure.identity === identity && currentLink(failure.link)}
      <p role="alert">Could not open the credit link: {failure.message}</p>
    {/if}
  </details>
{/if}

<style>
  p {
    color: var(--danger);
    line-height: 1.5;
    margin: 12px 0 0;
    overflow-wrap: anywhere;
  }
</style>
