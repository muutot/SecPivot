<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import type { AutotypeCandidate } from "$lib/types/vault";
  import { appSettings } from "$lib/services/settings";
  import { t } from "$lib/i18n";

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
    <div class="autotype-pick-list" role="listbox" aria-label={t(lang, "pick.list")}>
      {#each candidates as candidate (candidate.uuid)}
        <button
          type="button"
          class="autotype-pick-item"
          role="option"
          aria-selected="false"
          onclick={() => pick(candidate)}
        >
          <span class="autotype-pick-title">{candidate.title || t(lang, "common.untitled")}</span>
          {#if candidate.username}
            <span class="autotype-pick-username">{candidate.username}</span>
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
    align-items: baseline;
    gap: 8px;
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
</style>
