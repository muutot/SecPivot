<script lang="ts">
  import {
    appSettings,
    proxySecretPresence,
    type ProxySecretPresence,
  } from "$lib/services/settings";
  import type { ProxyAuthType, ProxyMode, ProxySettings } from "$lib/types/settings";
  import { showTip } from "$lib/services/tips";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import Button from "$lib/components/templates/action/Button.svelte";
  import RadioGroup from "$lib/components/templates/form/RadioGroup.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";

  interface Props {
    onclose: () => void;
    showHeader?: boolean;
  }

  let { onclose, showHeader = true }: Props = $props();

  let s = $state($appSettings);
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      s = value;
    });
    return unsubscribe;
  });

  let presence = $state<ProxySecretPresence>({ saved: false });
  $effect(() => {
    const unsubscribe = proxySecretPresence.subscribe((value) => {
      presence = value;
    });
    return unsubscribe;
  });

  const proxy = $derived(s.integration.proxy);
  const lang = $derived(s.general.language);
  // KeePass's ProxyAuthType.Auto is an upgrade-compatibility state, never a
  // choice in the dialog: show it resolved to Manual (when a user/password is
  // present) or Default, and write an explicit choice when the user picks one.
  const authChoice = $derived<"none" | "default" | "manual">(
    proxy.authType === "auto"
      ? proxy.userName !== "" || proxy.password !== ""
        ? "manual"
        : "default"
      : proxy.authType === "none"
        ? "none"
        : proxy.authType === "manual"
          ? "manual"
          : "default",
  );
  const manualEnabled = $derived(proxy.mode === "manual");
  const authEnabled = $derived(proxy.mode !== "none");
  const credentialsEnabled = $derived(authEnabled && authChoice === "manual");

  function change<K extends keyof ProxySettings>(key: K, value: ProxySettings[K]): void {
    appSettings.updateProxy(key, value);
  }

  async function clearSecret(): Promise<void> {
    try {
      await appSettings.clearProxySecret();
    } catch {
      showTip(t(lang, "proxy.clearFailed"), "error");
    }
  }
</script>

{#if showHeader}
  <header>
    <div>
      <span class="eyebrow">Settings · {t(lang, "proxy.title")}</span>
      <h2>{t(lang, "proxy.title")}</h2>
      <p>{t(lang, "proxy.desc")}</p>
    </div>
    <button class="close-button" onclick={onclose} aria-label={t(lang, "common.close")}>×</button>
  </header>
{/if}

<div class="settings-scroll settings-scroll--stack-rows">
  <h3 class="settings-group-heading">{t(lang, "settings.group.proxy")}</h3>
  <section class="setting-card">
    <div class="setting-heading">
      <span class="setting-icon"><AppIcon name="globe" size={17} /></span>
      <div>
        <strong>{t(lang, "proxy.modeTitle")}</strong>
        <p>{t(lang, "proxy.modeDesc")}</p>
      </div>
    </div>
    <RadioGroup
      value={proxy.mode}
      ariaLabel={t(lang, "proxy.modeTitle")}
      options={[
        { value: "none" as ProxyMode, label: t(lang, "proxy.modeNone") },
        { value: "system" as ProxyMode, label: t(lang, "proxy.modeSystem") },
        { value: "manual" as ProxyMode, label: t(lang, "proxy.modeManual") },
      ]}
      onchange={(mode) => change("mode", mode)}
    />
    <p class="settings-note">{t(lang, "proxy.connectionNote")}</p>
  </section>

  <section class="setting-card">
    <div class="setting-row">
      <div class="setting-heading">
        <span class="setting-icon"><AppIcon name="globe" size={17} /></span>
        <div>
          <strong>{t(lang, "proxy.address")}</strong>
          <p>{t(lang, "proxy.addressDesc")}</p>
        </div>
      </div>
      <div class="setting-row-input">
        <TextField
          id="proxy-address"
          ariaLabel={t(lang, "proxy.address")}
          size="control"
          type="text"
          value={proxy.address}
          placeholder="proxy.example.com"
          autocomplete="off"
          spellcheck={false}
          disabled={!manualEnabled}
          oninput={(event) => change("address", event.currentTarget.value)}
        />
      </div>
    </div>
    <div class="setting-row">
      <div class="setting-heading">
        <span class="setting-icon"><AppIcon name="globe" size={17} /></span>
        <div>
          <strong>{t(lang, "proxy.port")}</strong>
          <p>{t(lang, "proxy.portDesc")}</p>
        </div>
      </div>
      <div class="setting-row-input">
        <TextField
          id="proxy-port"
          ariaLabel={t(lang, "proxy.port")}
          size="control"
          type="text"
          value={proxy.port}
          placeholder="8080"
          autocomplete="off"
          spellcheck={false}
          disabled={!manualEnabled}
          oninput={(event) => change("port", event.currentTarget.value)}
        />
      </div>
    </div>
    <p class="settings-note">{t(lang, "proxy.manualFallbackNote")}</p>
  </section>

  <section class="setting-card">
    <div class="setting-heading">
      <span class="setting-icon"><AppIcon name="lock" size={17} /></span>
      <div>
        <strong>{t(lang, "proxy.authTitle")}</strong>
        <p>{t(lang, "proxy.authDesc")}</p>
      </div>
    </div>
    <RadioGroup
      value={authChoice}
      ariaLabel={t(lang, "proxy.authTitle")}
      disabled={!authEnabled}
      options={[
        { value: "none" as const, label: t(lang, "proxy.authNone") },
        { value: "default" as const, label: t(lang, "proxy.authDefault") },
        { value: "manual" as const, label: t(lang, "proxy.authManual") },
      ]}
      onchange={(value) => change("authType", value as ProxyAuthType)}
    />

    <div class="setting-row proxy-credential-row">
      <div class="setting-heading">
        <span class="setting-icon"><AppIcon name="user" size={17} /></span>
        <div>
          <strong>{t(lang, "proxy.userName")}</strong>
          <p>{t(lang, "proxy.userNameDesc")}</p>
        </div>
      </div>
      <div class="setting-row-input">
        <TextField
          id="proxy-user-name"
          ariaLabel={t(lang, "proxy.userName")}
          size="control"
          type="text"
          value={proxy.userName}
          placeholder="user"
          autocomplete="off"
          spellcheck={false}
          disabled={!credentialsEnabled}
          oninput={(event) => change("userName", event.currentTarget.value)}
        />
      </div>
    </div>
    <div class="setting-row">
      <div class="setting-heading">
        <span class="setting-icon"><AppIcon name="lock" size={17} /></span>
        <div>
          <strong>{t(lang, "proxy.password")}</strong>
          <p>{t(lang, "proxy.passwordDesc")}</p>
        </div>
      </div>
      <div class="setting-row-input">
        <TextField
          id="proxy-password"
          ariaLabel={t(lang, "proxy.password")}
          size="control"
          type="password"
          value={proxy.password}
          placeholder={presence.saved && proxy.password === ""
            ? t(lang, "remote.savedKeepHint")
            : "••••••••"}
          autocomplete="off"
          spellcheck={false}
          disabled={!credentialsEnabled}
          oninput={(event) => change("password", event.currentTarget.value)}
        />
      </div>
    </div>
    {#if presence.saved || proxy.password !== ""}
      <div class="proxy-secret-actions">
        <Button variant="action" type="button" onclick={() => void clearSecret()}>
          {t(lang, "proxy.clearSecret")}
        </Button>
      </div>
    {/if}
    {#if presence.unreadable}
      <p class="settings-note warn" role="status">{t(lang, "proxy.credentialUnreadable")}</p>
    {/if}
    <p class="settings-note warn">{t(lang, "proxy.limitationNote")}</p>
  </section>

  <p class="settings-note">{t(lang, "settings.autoSaveNote")}</p>
</div>

<style>
  .proxy-credential-row {
    margin-top: 10px;
  }

  .proxy-secret-actions {
    display: flex;
    justify-content: flex-end;
    margin-top: 8px;
  }
</style>
