<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import type { AutotypeCandidate } from "$lib/types/vault";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import { normalizeAutoTypeCtxFlags } from "$lib/utils/autotype-picker-columns";

  interface Props {
    candidates: AutotypeCandidate[];
    requestId: string;
    onclose: () => void;
    /** Failure feedback for a picked candidate (page toast). */
    onerror: (message: string) => void;
  }

  let { candidates, requestId, onclose, onerror }: Props = $props();

  let s = $state($appSettings);
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      s = value;
    });
    return unsubscribe;
  });

  const lang = $derived(s.general.language);
  const flags = $derived(normalizeAutoTypeCtxFlags(s.general.autoTypeCtxFlags));
  let list = $state<HTMLDivElement>();
  let focused = $state(-1);

  function navigate(event: KeyboardEvent): void {
    if (
      event.defaultPrevented ||
      event.isComposing ||
      event.ctrlKey ||
      event.altKey ||
      event.metaKey ||
      event.shiftKey ||
      !list
    )
      return;
    if (!["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) return;
    const items = Array.from(list.querySelectorAll<HTMLButtonElement>('button[role="option"]'));
    if (items.length === 0) return;
    event.preventDefault();
    event.stopPropagation();
    const index = items.indexOf(document.activeElement as HTMLButtonElement);
    const next =
      event.key === "Home"
        ? 0
        : event.key === "End"
          ? items.length - 1
          : index < 0
            ? event.key === "ArrowUp"
              ? items.length - 1
              : 0
            : (index + (event.key === "ArrowUp" ? -1 : 1) + items.length) % items.length;
    items[next].focus();
    items[next].scrollIntoView({ block: "nearest", inline: "nearest" });
  }

  function pick(candidate: AutotypeCandidate): void {
    // Close the picker immediately (responsive UX) but surface a failed pick
    // instead of leaving the user with nothing typed and no feedback.
    void invoke("autotype_pick", {
      sessionId: candidate.sessionId,
      uuid: candidate.uuid,
      requestId,
    }).catch((e) => onerror(t(lang, "pick.failed", { error: String(e) })));
    onclose();
  }
</script>

<ModalShell
  title={t(lang, "pick.title")}
  description={t(lang, "pick.desc")}
  size="small"
  closeOnEscape
  {onclose}
>
  {#snippet children()}
    <div
      bind:this={list}
      class="autotype-pick-list"
      role="listbox"
      tabindex="-1"
      aria-label={t(lang, "pick.list")}
      onkeydown={navigate}
    >
      {#each candidates as candidate, index (`${candidate.sessionId}:${candidate.uuid}`)}
        <button
          type="button"
          class="autotype-pick-item"
          role="option"
          aria-selected={focused === index}
          onfocus={() => (focused = index)}
          onclick={() => pick(candidate)}
        >
          <span class="autotype-pick-title">{candidate.title || t(lang, "common.untitled")}</span>
          {#if (flags & 0x2) !== 0 && candidate.username}
            <span class="autotype-pick-username">{candidate.username}</span>
          {/if}
          {#if (flags & 0x8) !== 0 && candidate.url}
            <span class="autotype-pick-meta" title={candidate.url}>
              <span class="autotype-pick-label">{t(lang, "autoType.pickerUrl")}:</span>
              {candidate.url}
            </span>
          {/if}
          {#if (flags & 0x10) !== 0 && candidate.notes}
            <span class="autotype-pick-meta" title={candidate.notes}>
              <span class="autotype-pick-label">{t(lang, "autoType.pickerNotes")}:</span>
              {candidate.notes}
            </span>
          {/if}
          {#if (flags & 0x20) !== 0 && candidate.sequence}
            <span class="autotype-pick-meta autotype-pick-sequence" title={candidate.sequence}>
              {candidate.sequence}
            </span>
          {/if}
          {#if (flags & 0x40) !== 0 && candidate.comments}
            <span class="autotype-pick-meta" title={candidate.comments}>
              <span class="autotype-pick-label">{t(lang, "autoType.pickerComments")}:</span>
              {candidate.comments}
            </span>
          {/if}
        </button>
      {/each}
      {#if candidates.length === 0}
        <p class="empty-note">{t(lang, "pick.empty")}</p>
      {/if}
    </div>
  {/snippet}
</ModalShell>

<style>
  .autotype-pick-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-height: 40vh;
    overflow: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
  }

  .autotype-pick-item {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 4px;
    min-width: 0;
    padding: 8px 10px;
    border: 1px solid var(--border-subtle);
    border-radius: var(--settings-control-radius, 6px);
    background: var(--input-bg);
    color: var(--text-primary);
    font-size: 12px;
    text-align: left;
    cursor: pointer;
  }

  .autotype-pick-item:hover {
    background: var(--hover-bg);
  }

  .autotype-pick-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .autotype-pick-username {
    flex: 1;
    overflow: hidden;
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .autotype-pick-meta {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-secondary);
    font-size: var(--font-size-secondary, 11px);
  }
  .autotype-pick-label {
    color: var(--text-muted);
  }
  .autotype-pick-sequence {
    font-family: var(--font-mono);
  }
</style>
