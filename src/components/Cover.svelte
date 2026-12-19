<script lang="ts">
  import { shownTitle } from "../lib/names";
  import type { Game } from "../lib/types";
  import { Gamepad2 } from "@lucide/svelte";
  import {
    acquireArtwork,
    peekArtwork,
    retryArtwork,
    artworkCatalogState,
    invalidatePreparedArtwork,
  } from "../lib/backend";
  import { onlineVersion } from "../lib/online";
  import { untrack } from "svelte";
  let {
    game,
    hero = false,
    thumbnail = 0,
    priority = 0,
    preview,
  }: {
    game: Game;
    hero?: boolean;
    thumbnail?: number;
    priority?: number;
    preview?: string;
  } = $props();
  let failure = $state("");
  let resolved = $state({ key: "", src: "" });
  let reconnect = $state(0);
  let reveal = $state(false);
  // The title stays under an image until its pixels have arrived.
  let painted = $state("");
  let rejected = $state.raw<{ identity: string; urls: string[] }>({
    identity: "",
    urls: [],
  });
  let candidates = $derived(preview ? [preview] : [
    ...new Set(
      [
        hero ? game.hero : game.cover,
        ...(game.artworkFallbacks?.[hero ? "hero" : "cover"] ?? []),
      ].filter((url): url is string => !!url),
    ),
  ]);
  let candidateIdentity = $derived(`${game.id}\0${candidates.join("\0")}`);
  let url = $derived(
    candidates.find(
      (url) =>
        rejected.identity !== candidateIdentity || !rejected.urls.includes(url),
    ),
  );
  function rejectCurrent() {
    if (!url) return;
    rejected = {
      identity: candidateIdentity,
      urls: [
        ...(rejected.identity === candidateIdentity ? rejected.urls : []),
        url,
      ],
    };
  }
  let key = $derived(`${url ?? ""}\0${thumbnail}`);
  let failed = $derived(failure === key);
  let display = $derived.by(() => {
    if (!url) return "";
    if (resolved.key === key) return resolved.src;
    // A mounted, decoded image already has its source. Only a waiting card
    // needs to recheck the persistent index as other thumbnails arrive.
    void $artworkCatalogState;
    return peekArtwork(url, thumbnail);
  });
  $effect(() => {
    void reconnect;
    const current = url;
    const currentKey = key;
    let live = true;
    // Track the request identity, never carry a previous game's image across a rematch.
    if (!current) return;
    const alreadyVisible = !!peekArtwork(current, thumbnail);
    const request = acquireArtwork(current, thumbnail, priority);
    request.promise
      .then((value) => {
        if (live) {
          reveal = !alreadyVisible && !display;
          failure = "";
          resolved = { key: currentKey, src: value };
        }
      })
      .catch(() => {
        if (live) {
          failure = currentKey;
          rejectCurrent();
        }
      });
    return () => {
      live = false;
      request.release();
    };
  });
  // Without usable box art, a blurred screenshot keeps the tile recognisable.
  let shot = $derived(
    !hero && !preview && !url ? game.screenshots[0] || game.hero : undefined,
  );
  let backdrop = $state({ url: "", src: "" });
  $effect(() => {
    void reconnect;
    const current = shot;
    if (!current) return;
    let live = true;
    const request = acquireArtwork(current, thumbnail, priority);
    request.promise
      .then((src) => {
        if (live) backdrop = { url: current, src };
      })
      .catch(() => {});
    return () => {
      live = false;
      request.release();
    };
  });
  let shape = $state({ src: "", wide: false });
  // Box art that is not portrait is shown whole instead of being cropped.
  let framed = $derived(!hero && shape.wide && shape.src === display);
  let lastOnline = untrack(() => $onlineVersion);
  $effect(() => {
    const version = $onlineVersion;
    if (version === lastOnline) return;
    lastOnline = version;
    untrack(() => {
      for (const rejectedUrl of rejected.urls)
        retryArtwork(rejectedUrl, thumbnail);
      rejected = { identity: "", urls: [] };
      if (failed && url) {
        retryArtwork(url, thumbnail);
        failure = "";
        reconnect++;
      }
    });
  });
</script>

{#snippet art()}<img
    src={display}
    class="box-art"
    class:artwork-reveal={reveal && resolved.key === key}
    alt=""
    loading="eager"
    decoding="async"
    onload={(event) => {
      const image = event.currentTarget as HTMLImageElement;
      painted = image.getAttribute("src") ?? "";
      shape = {
        src: image.getAttribute("src") ?? "",
        wide: image.naturalWidth > image.naturalHeight * 1.05,
      };
    }}
    onerror={() => {
      failure = key;
      if (url) {
        invalidatePreparedArtwork(url);
        retryArtwork(url, thumbnail);
      }
      rejectCurrent();
    }}
  />{/snippet}

{#if display && !failed}{@const pending = painted !== display}<span
    class="cover-frame"
    class:framed
    class:pending
  >
    {#if pending}<div class="cover-fallback loading-art" aria-hidden="true">
        <span>{shownTitle(game)}</span>
      </div>{/if}
    {#if framed}<img class="frame-blur" src={display} alt="" />{/if}
    {@render art()}
  </span>{:else}<div
    class="cover-fallback"
    class:loading-art={url && !failed}
    class:with-shot={shot && backdrop.url === shot}
  >
    {#if shot && backdrop.url === shot}<img
        class="shot-blur"
        src={backdrop.src}
        alt=""
        onerror={() => (backdrop = { url: "", src: "" })}
      />{:else}<Gamepad2 size={hero ? 48 : 28} strokeWidth={1} />{/if}
    <span>{preview && !url ? "Preview unavailable" : shownTitle(game)}</span>
  </div>{/if}

<style>
  .cover-frame {
    display: contents;
  }
  .cover-frame.pending {
    display: grid;
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    width: 100%;
    height: 100%;
  }
  .cover-frame.pending > :global(*) {
    grid-area: 1 / 1;
    min-width: 0;
    min-height: 0;
  }
  .cover-frame.pending > img {
    position: relative;
    z-index: 1;
  }
  .cover-frame.framed {
    display: block;
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
  }
  .cover-frame.framed img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .cover-frame.framed .box-art {
    object-fit: contain;
  }
  .cover-frame.framed .frame-blur {
    object-fit: cover;
    filter: blur(14px) brightness(0.55);
    transform: scale(1.2);
  }
  .cover-fallback.with-shot {
    position: relative;
    overflow: hidden;
  }
  .cover-fallback.with-shot .shot-blur {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: blur(5px) brightness(0.5);
    transform: scale(1.15);
  }
  .cover-fallback.with-shot span {
    position: relative;
    color: #fff;
    font-weight: 600;
    text-shadow: 0 1px 6px #000c;
    padding-inline: 8px;
  }
</style>
