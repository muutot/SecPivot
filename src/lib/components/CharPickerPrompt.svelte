<script lang="ts">
  import { onMount } from "svelte";
  import { get } from "svelte/store";
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { appSettings, isTauriRuntime, isMobile } from "$lib/services/settings";
  import { vault } from "$lib/services/vault";
  import {
    CharPickerController,
    type CharPickerRequest,
    type CharPickerPreview,
    type CharPickerState,
  } from "$lib/services/char-picker";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import Feedback from "$lib/components/templates/form/Feedback.svelte";
  import { t } from "$lib/i18n";

  let pickerState = $state.raw<CharPickerState>({
    request: null,
    indices: [],
    hidden: true,
    selected: null,
    source: null,
    busy: false,
    error: false,
  });
  let selectedField = $state<HTMLDivElement>();
  let controller: CharPickerController | undefined;
  const lang = $derived($appSettings.general.language);
  const selected = $derived(
    pickerState.hidden
      ? "•".repeat(pickerState.indices.length)
      : (pickerState.selected ?? "•".repeat(pickerState.indices.length)),
  );

  function range(): [number, number] {
    const input = selectedField?.querySelector("input");
    return [
      input?.selectionStart ?? pickerState.indices.length,
      input?.selectionEnd ?? pickerState.indices.length,
    ];
  }
  async function pick(index: number): Promise<void> {
    const [start, end] = range();
    await controller?.select(index, start, end);
    const input = selectedField?.querySelector("input");
    input?.setSelectionRange(start + 1, start + 1);
  }
  function editSelection(event: KeyboardEvent): void {
    if (event.defaultPrevented || event.isComposing || pickerState.busy) return;
    if (event.key !== "Backspace" && event.key !== "Delete") return;
    event.preventDefault();
    event.stopPropagation();
    let [start, end] = range();
    if (start === end) {
      if (event.key === "Backspace") start = Math.max(0, start - 1);
      else end = Math.min(pickerState.indices.length, end + 1);
    }
    void controller?.remove(start, end).then(() => {
      selectedField?.querySelector("input")?.setSelectionRange(start, start);
    });
  }

  onMount(() => {
    if (!isTauriRuntime() || isMobile()) return;
    controller = new CharPickerController({
      query: () => invoke<CharPickerRequest | null>("char_picker_current"),
      reply: (id, indices, hidden, accept) =>
        invoke<CharPickerPreview>("char_picker_reply", { id, indices, hidden, accept }),
      cancel: (id) => invoke("char_picker_cancel", { id }),
      canRevealSource: () => get(appSettings).security.unhideButtonAlsoUnhidesSource,
      publish: (next) => {
        pickerState = next;
      },
    });
    let disposed = false;
    const listeners: Promise<UnlistenFn>[] = [
      listen("char-picker-request", () => void controller?.sync()),
      listen<string>("char-picker-close", (event) => controller?.closed(event.payload)),
    ];
    for (const pending of listeners)
      void pending
        .then((stop) => {
          if (disposed) stop();
          else void controller?.sync();
        })
        .catch(() => {});
    const stopSettings = appSettings.subscribe(() => controller?.concealSource());
    const stopTabs = vault.tabs.subscribe(() => void controller?.sync());
    return () => {
      disposed = true;
      stopSettings();
      stopTabs();
      controller?.dispose();
      controller = undefined;
      for (const pending of listeners) void pending.then((stop) => stop()).catch(() => {});
    };
  });
</script>

{#if pickerState.request}
  {@const request = pickerState.request}
  <ModalShell
    title={t(
      lang,
      request.kind === "passwordReference" ? "passwordReference.title" : "charPicker.title",
    )}
    description={t(
      lang,
      request.kind === "passwordReference"
        ? "passwordReference.desc"
        : request.count > 0
          ? "charPicker.countDesc"
          : "charPicker.desc",
      {
        count: request.count,
      },
    )}
    size="small"
    scrollable
    showClose
    closeOnEscape
    onclose={() => controller?.dismiss()}
  >
    {#snippet icon()}<AppIcon name="key" size={18} />{/snippet}
    {#snippet children()}
      {#if request.kind === "passwordReference"}
        <p class="settings-note">{t(lang, "passwordReference.hint")}</p>
      {:else}
        <div class="character-grid" role="group" aria-label={t(lang, "charPicker.source")}>
          {#each Array.from({ length: request.length }, (_, index) => index) as index}
            <div class="character-position">
              <Button
                variant="field"
                disabled={pickerState.busy}
                ariaLabel={t(lang, "charPicker.position", { count: index + 1 })}
                onclick={() => void pick(index)}
              >
                {pickerState.source?.charAt(index) ?? "•"}
              </Button>
              <span>{index + 1}</span>
            </div>
          {/each}
        </div>
        <div class="selected-characters" bind:this={selectedField}>
          <TextField
            value={selected}
            readonly
            mono
            size="control"
            autocomplete="off"
            spellcheck={false}
            ariaLabel={t(lang, "charPicker.selected")}
            onkeydown={editSelection}
          />
        </div>
        <div class="character-tools">
          <Button
            variant="action"
            disabled={pickerState.busy}
            onclick={() => void controller?.setHidden(!pickerState.hidden)}
          >
            <AppIcon name={pickerState.hidden ? "eye" : "eye-off"} size={14} />
            {t(lang, pickerState.hidden ? "charPicker.reveal" : "charPicker.hide")}
          </Button>
          <Button
            variant="action"
            disabled={pickerState.busy || pickerState.indices.length === 0}
            onclick={() => void controller?.clear()}>{t(lang, "charPicker.clear")}</Button
          >
        </div>
        <p class="settings-note">{t(lang, "charPicker.hint")}</p>
      {/if}
      {#if pickerState.error}<Feedback
          inline
          message={t(
            lang,
            request.kind === "passwordReference" ? "passwordReference.failed" : "charPicker.failed",
          )}
        />{/if}
    {/snippet}
    {#snippet actions()}
      <Button onclick={() => controller?.dismiss()}>{t(lang, "common.cancel")}</Button>
      <Button
        variant="primary"
        disabled={pickerState.busy ||
          (request.count > 0 && pickerState.indices.length !== request.count)}
        onclick={() => void controller?.confirm()}
        >{t(
          lang,
          request.kind === "passwordReference" ? "passwordReference.allow" : "common.ok",
        )}</Button
      >
    {/snippet}
  </ModalShell>
{/if}

<style>
  .character-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(30px, 1fr));
    gap: 6px;
    max-height: 240px;
    overflow: auto;
  }
  .character-position {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    min-width: 0;
  }
  .character-position span {
    font-size: var(--font-size-secondary);
    color: var(--text-muted);
  }
  .selected-characters {
    margin-top: 10px;
    min-width: 0;
  }
  .character-tools {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 10px;
  }
</style>
