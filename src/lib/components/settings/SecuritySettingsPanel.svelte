<script lang="ts">
  import { appSettings, isMobile, isTauriRuntime } from "$lib/services/settings";
  import { invoke } from "@tauri-apps/api/core";
  import type { SecuritySettings, SecuritySettingsSection } from "$lib/types/settings";
  import MasterKeyChangeForm from "$lib/components/MasterKeyChangeForm.svelte";
  import MasterKeyExpiryRuleCard from "$lib/components/settings/MasterKeyExpiryRuleCard.svelte";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import SettingRangeCard from "$lib/components/settings/SettingRangeCard.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import SettingToggleCard from "$lib/components/settings/SettingToggleCard.svelte";
  import { t } from "$lib/i18n";

  interface Props {
    onclose: () => void;
    showHeader?: boolean;
    section?: SecuritySettingsSection | "all";
  }

  let { onclose, showHeader = true, section = "all" }: Props = $props();

  let s = $state($appSettings);
  let exitClipboardSupported = $state(false);
  let clipboardPrivacySupported = $state(false);
  let globalIdleSupported = $state(false);
  let charPickerSupported = $state(false);
  $effect(() => {
    let disposed = false;
    if (isTauriRuntime() && !isMobile()) {
      void invoke<boolean>("char_picker_supported")
        .then((supported) => {
          if (!disposed) charPickerSupported = supported === true;
        })
        .catch(() => {});
    }
    return () => {
      disposed = true;
    };
  });
  $effect(() => {
    let disposed = false;
    if (isTauriRuntime() && !isMobile()) {
      void invoke<boolean>("global_idle_lock_supported")
        .then((supported) => {
          if (!disposed) globalIdleSupported = supported === true;
        })
        .catch(() => {});
    }
    return () => {
      disposed = true;
    };
  });
  let systemLockCapabilities = $state({
    sessionSwitch: false,
    suspend: false,
    remoteControlChange: false,
    windowMinimize: false,
  });
  const systemLockKeys = [
    { key: "lockOnWindowMinimize", capability: "windowMinimize" },
    { key: "lockOnSessionSwitch", capability: "sessionSwitch" },
    { key: "lockOnSuspend", capability: "suspend" },
    { key: "lockOnRemoteControlChange", capability: "remoteControlChange" },
  ] as const;
  $effect(() => {
    let disposed = false;
    if (isTauriRuntime() && !isMobile()) {
      void invoke<typeof systemLockCapabilities>("system_lock_capabilities")
        .then((supported) => {
          if (!disposed)
            systemLockCapabilities = {
              sessionSwitch: supported?.sessionSwitch === true,
              suspend: supported?.suspend === true,
              remoteControlChange: supported?.remoteControlChange === true,
              windowMinimize: supported?.windowMinimize === true,
            };
        })
        .catch(() => {});
    }
    return () => {
      disposed = true;
    };
  });
  $effect(() => {
    let disposed = false;
    if (isTauriRuntime() && !isMobile()) {
      void invoke<boolean>("clipboard_exit_clear_supported")
        .then((supported) => {
          if (!disposed) exitClipboardSupported = supported;
        })
        .catch(() => {});
    }
    return () => {
      disposed = true;
    };
  });
  $effect(() => {
    let disposed = false;
    if (isTauriRuntime() && !isMobile()) {
      void invoke<boolean>("clipboard_privacy_supported")
        .then((supported) => {
          if (!disposed) clipboardPrivacySupported = supported === true;
        })
        .catch(() => {});
    }
    return () => {
      disposed = true;
    };
  });
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      s = value;
    });
    return unsubscribe;
  });

  const security = $derived(s.security);
  const lang = $derived(s.general.language);

  function change<K extends keyof SecuritySettings>(key: K, value: SecuritySettings[K]): void {
    appSettings.updateSecurity(key, value);
  }
</script>

{#if showHeader}
  <header>
    <div>
      <span class="eyebrow">Settings · {t(lang, "security.title")}</span>
      <h2>{t(lang, "security.title")}</h2>
      <p>{t(lang, "security.desc")}</p>
    </div>
    <button class="close-button" onclick={onclose} aria-label={t(lang, "common.close")}>×</button>
  </header>
{/if}

<div class="settings-scroll">
  {#if section === "all" || section === "lock"}
    <h3 class="settings-group-heading">{t(lang, "settings.group.lockSystem")}</h3>
    {#each systemLockKeys as option}
      <SettingToggleCard
        icon="lock"
        label={t(lang, `security.${option.key}`)}
        description={t(lang, `security.${option.key}Desc`)}
        checked={security[option.key]}
        disabled={!systemLockCapabilities[option.capability]}
        onchange={(checked) => change(option.key, checked)}
      />
    {/each}
    <h3 class="settings-group-heading">{t(lang, "settings.group.lockAuto")}</h3>
    <SettingRangeCard
      icon="lock"
      label={t(lang, "security.autoLock")}
      description={t(lang, "security.autoLockDesc")}
      value={s.security.autoLockMinutes}
      valueLabel={s.security.autoLockMinutes > 0
        ? t(lang, "security.minutes", { count: s.security.autoLockMinutes })
        : t(lang, "settings.effectOff")}
      min={0}
      max={60}
      onchange={(value) => change("autoLockMinutes", value)}
    />

    {#if !isMobile()}
      <section class="setting-card">
        <div class="setting-heading">
          <span class="setting-icon"><AppIcon name="clock" size={17} /></span>
          <div class="heading-inline">
            <div>
              <strong>{t(lang, "security.globalIdleLock")}</strong>
              <p>{t(lang, "security.globalIdleLockDesc")}</p>
            </div>
            <div class="master-key-tries-control">
              <TextField
                type="number"
                numeric
                size="control"
                min={0}
                max={86_400}
                step={1}
                value={String(security.lockAfterGlobalSeconds)}
                ariaLabel={t(lang, "security.globalIdleLock")}
                disabled={!globalIdleSupported}
                oninput={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isInteger(value) && value >= 0 && value <= 86_400)
                    change("lockAfterGlobalSeconds", value);
                }}
              />
            </div>
          </div>
        </div>
      </section>
      <SettingToggleCard
        icon="lock"
        label={t(lang, "security.exitInsteadOfLockingAfterTime")}
        description={t(lang, "security.exitInsteadOfLockingAfterTimeDesc")}
        checked={security.exitInsteadOfLockingAfterTime}
        disabled={!isTauriRuntime()}
        onchange={(checked) => change("exitInsteadOfLockingAfterTime", checked)}
      />
      <SettingToggleCard
        icon="lock"
        label={t(lang, "security.alwaysExitInsteadOfLocking")}
        description={t(lang, "security.alwaysExitInsteadOfLockingDesc")}
        checked={security.alwaysExitInsteadOfLocking}
        disabled={!isTauriRuntime()}
        onchange={(checked) => change("alwaysExitInsteadOfLocking", checked)}
      />
    {/if}

    <h3 class="settings-group-heading">{t(lang, "settings.group.lockTray")}</h3>
    <SettingToggleCard
      icon="shield"
      label={t(lang, "security.minimizeTray")}
      description={t(lang, "security.minimizeTrayDesc")}
      checked={security.minimizeToTray}
      onchange={(checked) => change("minimizeToTray", checked)}
    />

    <SettingToggleCard
      icon="lock"
      label={t(lang, "security.lockOnMinimizeTray")}
      description={t(lang, "security.lockOnMinimizeTrayDesc")}
      checked={security.lockOnMinimizeToTray}
      disabled={!security.minimizeToTray}
      onchange={(checked) => change("lockOnMinimizeToTray", checked)}
    />

    <SettingToggleCard
      icon="minimize"
      label={t(lang, "security.minimizeAfterLocking")}
      description={t(lang, "security.minimizeAfterLockingDesc")}
      checked={security.minimizeAfterLocking}
      disabled={security.alwaysExitInsteadOfLocking && isTauriRuntime() && !isMobile()}
      onchange={(checked) => change("minimizeAfterLocking", checked)}
    />

    <SettingToggleCard
      icon="unlock"
      label={t(lang, "security.lockOnFocusLoss")}
      description={t(lang, "security.lockOnFocusLossDesc")}
      checked={security.lockOnFocusLoss}
      onchange={(checked) => change("lockOnFocusLoss", checked)}
    />
  {/if}

  {#if section === "all" || section === "clipboard"}
    <h3 class="settings-group-heading">{t(lang, "settings.group.clipboardClear")}</h3>
    <SettingRangeCard
      icon="clock"
      label={t(lang, "security.clipboardClear")}
      description={t(lang, "security.clipboardClearDesc")}
      value={s.security.clipboardClearSeconds}
      valueLabel={s.security.clipboardClearSeconds > 0
        ? t(lang, "security.seconds", { count: s.security.clipboardClearSeconds })
        : t(lang, "settings.effectOff")}
      min={0}
      max={120}
      step={5}
      onchange={(value) => change("clipboardClearSeconds", value)}
    />

    <SettingToggleCard
      icon="copy"
      label={t(lang, "security.clearOnLock")}
      description={t(lang, "security.clearOnLockDesc")}
      checked={security.clearOnLock}
      onchange={(checked) => change("clearOnLock", checked)}
    />

    <h3 class="settings-group-heading">{t(lang, "settings.group.clipboardPrivacy")}</h3>
    <SettingToggleCard
      icon="copy"
      label={t(lang, "security.clipboardNoPersist")}
      description={t(lang, "security.clipboardNoPersistDesc")}
      checked={security.clipboardNoPersist}
      disabled={!clipboardPrivacySupported}
      onchange={(checked) => change("clipboardNoPersist", checked)}
    />

    <SettingToggleCard
      icon="eye-off"
      label={t(lang, "security.useClipboardViewerIgnoreFormat")}
      description={t(lang, "security.useClipboardViewerIgnoreFormatDesc")}
      checked={security.useClipboardViewerIgnoreFormat}
      disabled={!clipboardPrivacySupported}
      onchange={(checked) => change("useClipboardViewerIgnoreFormat", checked)}
    />

    {#if !isMobile()}
      <SettingToggleCard
        icon="copy"
        label={t(lang, "security.clipboardClearOnExit")}
        description={t(lang, "security.clipboardClearOnExitDesc")}
        checked={security.clipboardClearOnExit}
        disabled={!exitClipboardSupported}
        onchange={(checked) => change("clipboardClearOnExit", checked)}
      />
    {/if}

    <SettingToggleCard
      icon="eye-off"
      label={t(lang, "security.lockAfterAction")}
      description={t(lang, "security.lockAfterActionDesc")}
      checked={security.lockAfterAction}
      onchange={(checked) => change("lockAfterAction", checked)}
    />
  {/if}

  {#if section === "all" || section === "passwords"}
    <h3 class="settings-group-heading">{t(lang, "settings.group.passwordsHidden")}</h3>
    <SettingToggleCard
      icon="eye-off"
      label={t(lang, "security.rememberHidingPasswordsMain")}
      description={t(lang, "security.rememberHidingPasswordsMainDesc")}
      checked={security.rememberHidingPasswordsMain}
      onchange={(checked) => change("rememberHidingPasswordsMain", checked)}
    />
    <SettingToggleCard
      icon="eye-off"
      label={t(lang, "security.separateHidingSettings")}
      description={t(lang, "security.separateHidingSettingsDesc")}
      checked={security.separateHidingSettings}
      onchange={(checked) => change("separateHidingSettings", checked)}
    />
    <SettingToggleCard
      icon="eye-off"
      label={t(lang, "security.hideInEntryWindow")}
      description={t(lang, "security.hideInEntryWindowDesc")}
      checked={security.hideInEntryWindow}
      disabled={!security.separateHidingSettings}
      onchange={(checked) => change("hideInEntryWindow", checked)}
    />
    <h3 class="settings-group-heading">{t(lang, "settings.group.passwordsReveal")}</h3>
    <SettingToggleCard
      icon="eye-off"
      label={t(lang, "security.unhideEmptyData")}
      description={t(lang, "security.unhideEmptyDataDesc")}
      checked={security.unhideEmptyData}
      onchange={(checked) => change("unhideEmptyData", checked)}
    />
    <SettingToggleCard
      icon="eye"
      label={t(lang, "security.unhideButtonAlsoUnhidesSource")}
      description={t(lang, "security.unhideButtonAlsoUnhidesSourceDesc")}
      checked={security.unhideButtonAlsoUnhidesSource}
      disabled={!charPickerSupported}
      onchange={(checked) => change("unhideButtonAlsoUnhidesSource", checked)}
    />
  {/if}

  {#if section === "all" || section === "masterKey"}
    <h3 class="settings-group-heading">{t(lang, "settings.group.masterKeyExpiry")}</h3>
    <MasterKeyExpiryRuleCard setting="masterKeyExpiryRec" />

    <MasterKeyExpiryRuleCard setting="masterKeyExpiryForce" />

    {#if !isMobile()}
      <h3 class="settings-group-heading">{t(lang, "settings.group.masterKeyFiles")}</h3>
      <SettingToggleCard
        icon="key"
        label={t(lang, "security.searchKeyFiles")}
        description={t(lang, "security.searchKeyFilesDesc")}
        checked={s.integration.searchKeyFiles}
        onchange={(checked) => appSettings.updateIntegration("searchKeyFiles", checked)}
      />
      <SettingToggleCard
        icon="folder"
        label={t(lang, "security.searchKeyFilesRemovable")}
        description={t(lang, "security.searchKeyFilesRemovableDesc")}
        checked={s.integration.searchKeyFilesOnRemovableMedia}
        disabled={!s.integration.searchKeyFiles}
        onchange={(checked) =>
          appSettings.updateIntegration("searchKeyFilesOnRemovableMedia", checked)}
      />
    {/if}

    <h3 class="settings-group-heading">{t(lang, "settings.group.masterKeyVerify")}</h3>
    <section class="setting-card">
      <div class="setting-heading">
        <span class="setting-icon"><AppIcon name="key" size={17} /></span>
        <div class="heading-inline">
          <div>
            <strong>{t(lang, "security.masterKeyTries")}</strong>
            <p>{t(lang, "security.masterKeyTriesDesc")}</p>
          </div>
          <div class="master-key-tries-control">
            <TextField
              type="number"
              numeric
              size="control"
              min={1}
              max={2_147_483_647}
              step={1}
              value={String(security.masterKeyTries)}
              ariaLabel={t(lang, "security.masterKeyTries")}
              oninput={(event) => {
                const value = Number(event.currentTarget.value);
                if (Number.isInteger(value) && value >= 1 && value <= 2_147_483_647) {
                  change("masterKeyTries", value);
                }
              }}
            />
          </div>
        </div>
      </div>
    </section>

    <SettingToggleCard
      icon="eye-off"
      label={t(lang, "security.repeatPasswordOnlyWhenHidden")}
      description={t(lang, "security.repeatPasswordOnlyWhenHiddenDesc")}
      checked={security.repeatPasswordOnlyWhenHidden}
      onchange={(checked) => change("repeatPasswordOnlyWhenHidden", checked)}
    />

    <SettingToggleCard
      icon="key"
      label={t(lang, "security.keyTransformWeakWarning")}
      description={t(lang, "security.keyTransformWeakWarningDesc")}
      checked={security.keyTransformWeakWarning}
      onchange={(checked) => change("keyTransformWeakWarning", checked)}
    />

    <SettingToggleCard
      icon="key"
      label={t(lang, "security.rememberPassword")}
      description={t(lang, "security.rememberPasswordDesc")}
      checked={security.rememberPassword}
      ariaLabel={t(lang, "security.rememberPasswordAria")}
      onchange={(checked) => change("rememberPassword", checked)}
    />

    <h3 class="settings-group-heading">{t(lang, "settings.group.masterKeyChange")}</h3>
    <MasterKeyChangeForm />
  {/if}

  {#if section === "all" || section === "saving"}
    <h3 class="settings-group-heading">{t(lang, "settings.group.savingAuto")}</h3>
    <SettingToggleCard
      icon="save"
      label={t(lang, "security.autoSaveAfterEdit")}
      description={t(lang, "security.autoSaveAfterEditDesc")}
      checked={security.autoSaveAfterEdit}
      onchange={(checked) => change("autoSaveAfterEdit", checked)}
    />

    <SettingToggleCard
      icon="save"
      label={t(lang, "security.autoSaveOnClose")}
      description={t(lang, "security.autoSaveOnCloseDesc")}
      checked={security.autoSaveOnClose}
      onchange={(checked) => change("autoSaveOnClose", checked)}
    />
  {/if}

  {#if section === "all" || section === "expiry"}
    <h3 class="settings-group-heading">{t(lang, "settings.group.expiryPolicy")}</h3>
    <SettingRangeCard
      icon="clock"
      label={t(lang, "security.defaultExpire")}
      description={t(lang, "security.defaultExpireDesc")}
      value={s.security.defaultExpireDays}
      valueLabel={s.security.defaultExpireDays > 0
        ? t(lang, "security.days", { count: s.security.defaultExpireDays })
        : t(lang, "settings.effectOff")}
      min={0}
      max={3650}
      step={1}
      onchange={(value) => change("defaultExpireDays", value)}
    />

    <SettingToggleCard
      icon="clock"
      label={t(lang, "security.showExpiredOnOpen")}
      description={t(lang, "security.showExpiredOnOpenDesc")}
      checked={security.showExpiredOnOpen}
      onchange={(checked) => change("showExpiredOnOpen", checked)}
    />

    <SettingRangeCard
      icon="clock"
      label={t(lang, "security.expirySoonDays")}
      description={t(lang, "security.expirySoonDaysDesc")}
      value={security.expirySoonDays}
      valueLabel={security.expirySoonDays > 0
        ? t(lang, "security.days", { count: security.expirySoonDays })
        : t(lang, "settings.effectOff")}
      min={0}
      max={365}
      step={1}
      onchange={(value) => change("expirySoonDays", value)}
    />
  {/if}
  <p class="auto-save-note">{t(lang, "settings.autoSaveNote")}</p>
</div>

<style>
  .master-key-tries-control {
    width: 96px;
    flex: 0 0 96px;
  }
</style>
