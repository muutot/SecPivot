<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";

  /** Text field template (`.text-input` / `.settings-input`). Owns every
   *  control style; consumers compose it and pass data + limited variants. */
  interface Props {
    value?: string;
    type?: string;
    min?: number;
    max?: number;
    step?: number;
    placeholder?: string;
    /** Monospace text (seeds, sequences, URLs, code). */
    mono?: boolean;
    /** Preserve password presentation when a field is explicitly revealed. */
    passwordFont?: boolean;
    /** Multi-line textarea instead of a single-line input. */
    multiline?: boolean;
    rows?: number;
    maxlength?: number;
    disabled?: boolean;
    readonly?: boolean;
    spellcheck?: boolean;
    id?: string;
    ariaLabel?: string;
    autocomplete?: HTMLInputAttributes["autocomplete"];
    /** Hide number spinners (numeric fields). */
    numeric?: boolean;
    /** Red invalid ring (inline validation). */
    invalid?: boolean;
    /** `"control"` renders the compact 30px settings-control form. */
    size?: "md" | "control";
    /** Focus the field once on mount. */
    autofocus?: boolean;
    /** Extra right padding (px) to reserve space for an embedded action. */
    paddingRightPx?: number;
    onkeydown?: (event: KeyboardEvent) => void;
    oninput?: (event: Event & { currentTarget: HTMLInputElement | HTMLTextAreaElement }) => void;
  }

  let {
    value = $bindable(""),
    type = "text",
    min,
    max,
    step,
    placeholder = undefined,
    mono = false,
    passwordFont = false,
    multiline = false,
    rows,
    maxlength = undefined,
    disabled = false,
    readonly = false,
    spellcheck = undefined,
    id = undefined,
    autocomplete = undefined,
    ariaLabel = undefined,
    numeric = false,
    invalid = false,
    size = "md",
    autofocus = false,
    paddingRightPx = undefined,
    onkeydown,
    oninput,
  }: Props = $props();

  let el = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);

  $effect(() => {
    if (autofocus) el?.focus();
  });
</script>

{#if multiline}
  <textarea
    bind:this={el}
    {id}
    class="field mono"
    class:password-font={passwordFont}
    class:control={size === "control"}
    style:padding-right={paddingRightPx ? `${paddingRightPx}px` : undefined}
    bind:value
    {placeholder}
    {rows}
    {maxlength}
    {disabled}
    {readonly}
    {spellcheck}
    aria-label={ariaLabel}
    {onkeydown}
    {oninput}></textarea>
{:else}
  <input
    bind:this={el}
    {id}
    class="field"
    class:mono
    class:password-font={passwordFont || type === "password"}
    class:numeric
    class:invalid
    class:control={size === "control"}
    {type}
    {min}
    {max}
    {step}
    style:padding-right={paddingRightPx ? `${paddingRightPx}px` : undefined}
    bind:value
    {placeholder}
    {maxlength}
    {disabled}
    {readonly}
    {spellcheck}
    {autocomplete}
    aria-label={ariaLabel}
    {onkeydown}
    {oninput}
  />
{/if}

<style>
  .field {
    width: 100%;
    box-sizing: border-box;
    height: 32px;
    padding: 0 10px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-primary);
    background: var(--input-bg);
    font-size: 12px;
  }

  .field.mono {
    font-family: var(--font-mono);
  }

  .field:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  textarea.field {
    height: auto;
    padding: 8px 10px;
    line-height: 1.5;
    resize: vertical;
  }

  /* Numeric fields read as textfields; spinners are never shown. */
  .field.numeric {
    -moz-appearance: textfield;
    appearance: textfield;
  }

  .field.numeric::-webkit-inner-spin-button,
  .field.numeric::-webkit-outer-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }

  /* Compact settings-control form (.settings-input) */
  .field.control {
    height: 30px;
    font-size: var(--settings-control-size, var(--font-size-secondary, 11px));
  }

  .field.invalid {
    border-color: color-mix(in srgb, var(--danger-color) 60%, var(--border-color));
    box-shadow: 0 0 0 1px color-mix(in srgb, var(--danger-color) 25%, transparent);
  }
</style>
