<script lang="ts">
  import { hoverTitle, shownTitle } from "../lib/names";
  import { romKind } from "../lib/console-view";
  import { Heart, Play, Download, Eye, EyeOff, Monitor } from "@lucide/svelte";
  import { sourceIcons } from "../lib/source-icons";
  import { consoleName, consoleShortName } from "../lib/emulation";
  import { sourceNames, type Game } from "../lib/types";
  import { preferredCopy } from "../lib/library";
  import { launchAction } from "../lib/launch-action";
  import { startGameDrag, endGameDrag, draggedGameId } from "../lib/game-drag";
  import Cover from "./Cover.svelte";
  import { gameScore, scoreLabel, scoreRevision, scoreTier } from "../lib/card-score";
  import { playStates } from "../lib/play-state";
  import { downloadRows, stateLabel } from "../lib/downloads";
  let {
    game,
    thumbnail,
    priority,
    onopen,
    onfavorite,
    onhide,
    onlaunch,
    oncontext,
    versionCount = game.copies.length,
    draggable = true,
    selectionMode = false,
    selected = false,
    onselect,
  }: {
    game: Game;
    thumbnail: number;
    priority: number;
    onopen: (game: Game) => void;
    onfavorite: (game: Game) => void;
    onhide?: (game: Game) => void;
    onlaunch: (game: Game) => void;
    oncontext?: (event: MouseEvent, game: Game) => void;
    versionCount?: number;
    draggable?: boolean;
    selectionMode?: boolean;
    selected?: boolean;
    onselect?: (game: Game, event: MouseEvent) => void;
  } = $props();
  let copy = $derived(preferredCopy(game));
  let installed = $derived(!!copy?.installed);
  let action = $derived(launchAction(game));
  let playState = $derived($playStates.get(game.id));
  let download = $derived($downloadRows.get(game.id));
  let kind = $derived(romKind(game));
  let score = $derived(gameScore(game, $scoreRevision));
  let source = $derived(copy?.emulation ? "emulated" : (copy?.source ?? "manual"));
</script>

<article
  class="game-card"
  class:game-selected={selected}
  class:game-hidden={game.hidden}
  class:game-uninstalled={!installed}
  class:game-dragging={$draggedGameId === game.id}
>
  <div class="cover-wrap">
    <button
      class="cover-button"
      data-game-id={game.id}
      {draggable}
      ondragstart={(event) => {
        if (draggable) startGameDrag(event, game);
        else event.preventDefault();
      }}
      ondragend={endGameDrag}
      oncontextmenu={(event) => oncontext?.(event, game)}
      onclick={(event) => {
        if (
          onselect &&
          (selectionMode || event.ctrlKey || event.metaKey || event.shiftKey)
        )
          onselect(game, event);
        else onopen(game);
      }}
      aria-label={`View ${shownTitle(game)}`}
      ><Cover {game} {thumbnail} {priority} /></button
    >
    {#if onselect && selectionMode}<button
        class="card-select visible"
        class:active={selected}
        aria-label={`${selected ? "Deselect" : "Select"} ${shownTitle(game)}`}
        aria-pressed={selected}
        onclick={(event) => onselect?.(game, event)}
        >{selected ? "✓" : ""}</button
      >{/if}
    {#if onhide && !selectionMode}<button
        class="card-hide"
        class:active={game.hidden}
        aria-label={`${game.hidden ? "Unhide" : "Hide"} ${shownTitle(game)}`}
        title={game.hidden ? "Unhide game" : "Hide game"}
        aria-pressed={!!game.hidden}
        onclick={() => onhide?.(game)}
        >{#if game.hidden}<EyeOff size={13} />{:else}<Eye
            size={13}
          />{/if}</button
      >{/if}
    <button
      class:active={game.favorite}
      class="card-favorite"
      aria-label={`${game.favorite ? "Unfavorite" : "Favorite"} ${shownTitle(game)}`}
      title={game.favorite ? "Remove from favorites" : "Add to favorites"}
      aria-pressed={game.favorite}
      onclick={() => onfavorite(game)}
      ><Heart
        size={15}
        fill={game.favorite ? "currentColor" : "none"}
      /></button
    >
    {#if playState}<span class="card-play-state" class:running={playState === "running"} role="status"
        >{playState === "running" ? "Running" : "Launching…"}</span
      >{/if}
    {#if download}
      <div
        class="card-download"
        data-state={download.state}
        role="progressbar"
        aria-label={`${download.kind === "update" ? "Update" : "Install"}: ${stateLabel[download.state]}`}
        aria-valuemin="0"
        aria-valuemax="100"
        aria-valuenow={download.progress === null ? undefined : Math.round(download.progress * 100)}
        title={`${stateLabel[download.state]}${download.progress === null ? "" : ` · ${Math.round(download.progress * 100)}%`}`}
      >
        <span>{download.state === "active" && download.progress !== null
            ? `${Math.round(download.progress * 100)}%`
            : stateLabel[download.state]}</span>
        <i
          class:indeterminate={download.progress === null}
          style:width={download.progress === null ? undefined : `${download.progress * 100}%`}
        ></i>
      </div>
    {/if}
    <button
      class="card-play"
      disabled={!!action.unavailable}
      title={action.unavailable || action.label}
      aria-label={`${installed ? "Play" : action.storeUrl ? action.label : "Install"} ${shownTitle(game)}`}
      onclick={() => onlaunch(game)}
      >{#if installed}<Play size={17} fill="currentColor" />{:else}<Download
          size={17}
        />{/if}</button
    >
  </div>
  <button class="game-title" title={hoverTitle(game)} onclick={() => onopen(game)}
    >{shownTitle(game)}</button
  >
  <div class="game-caption">
    <span
      class="caption-source"
      data-source={source}
      role="img"
      aria-label={copy?.emulation ? "Emulated" : (sourceNames[source] ?? "Local")}
      title={copy?.emulation ? "Emulated" : (sourceNames[source] ?? "Local")}
      >{#if sourceIcons[source]}<img src={sourceIcons[source]} alt="" />{:else}<Monitor
          size={13}
        />{/if}</span
    >{#if copy?.emulation || versionCount > 1}<span
        class="game-source-label"
        title={`${copy?.emulation ? consoleName(copy.emulation.platform) : ""}${versionCount > 1 ? `${copy?.emulation ? " · " : ""}${versionCount} versions` : ""}`}
        >{copy?.emulation
          ? `${consoleShortName(copy.emulation.platform)}${kind === "hack" ? " · Hack" : kind === "translation" ? " · Translation" : ""}`
          : ""}{versionCount > 1 ? ` +${versionCount - 1}` : ""}</span
      >{/if}<span
      class="score-pill"
      data-tier={scoreTier(score)}
      title={score === undefined ? "No rating yet" : `Rating ${scoreLabel(score)} out of 10`}
      >{scoreLabel(score)}</span
    >
  </div>
</article>
