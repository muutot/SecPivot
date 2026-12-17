<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import { appSettings, isTauriRuntime } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import GeneralSettingsPanel from "$lib/components/settings/GeneralSettingsPanel.svelte";
  import AppearanceSettingsPanel from "$lib/components/settings/AppearanceSettingsPanel.svelte";
  import SecuritySettingsPanel from "$lib/components/settings/SecuritySettingsPanel.svelte";
  import DatabaseSettingsPanel from "$lib/components/settings/DatabaseSettingsPanel.svelte";
  import RemoteSettingsPanel from "$lib/components/settings/RemoteSettingsPanel.svelte";
  import BridgeSettingsPanel from "$lib/components/settings/BridgeSettingsPanel.svelte";
  import RpcSettingsPanel from "$lib/components/settings/RpcSettingsPanel.svelte";
  import UrlOverridesSettingsPanel from "$lib/components/settings/UrlOverridesSettingsPanel.svelte";
  import AutoTypeSettingsPanel from "$lib/components/settings/AutoTypeSettingsPanel.svelte";
  import KeyboardSettingsPanel from "$lib/components/settings/KeyboardSettingsPanel.svelte";
  import AboutSettingsPanel from "$lib/components/settings/AboutSettingsPanel.svelte";

  type Section =
    | "general"
    | "appearance"
    | "security"
    | "keyboard"
    | "database"
    | "remote"
    | "integrations"
    | "about";
  type GeneralTab = "general" | "network";
  type AppearanceTab = "theme" | "display" | "window" | "layout" | "toolbar";
  type RemoteTab = "s3" | "webdav";
  type IntegrationsTab = "http" | "rpc" | "url" | "autoType";
  type SecurityTab = "lock" | "clipboard" | "passwords" | "masterKey" | "saving" | "expiry";

  interface Props {
    onclose: () => void;
  }

  let { onclose }: Props = $props();

  let s = $state($appSettings);
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      s = value;
    });
    return unsubscribe;
  });

  const lang = $derived(s.general.language);

  let appVersion = $state("0.1.0");

  $effect(() => {
    void (async () => {
      if (!isTauriRuntime()) return;
      try {
        appVersion = await getVersion();
      } catch {
        /* keep fallback */
      }
    })();
  });

  let active: Section = $state("general");
  let generalTab: GeneralTab = $state("general");
  let appearanceTab: AppearanceTab = $state("theme");
  let securityTab: SecurityTab = $state("lock");
  let remoteTab: RemoteTab = $state("s3");
  let integrationsTab: IntegrationsTab = $state("http");
  let mobileNavOpen = $state(false);

  const currentTab = $derived(
    active === "general"
      ? generalTab
      : active === "appearance"
        ? appearanceTab
        : active === "security"
          ? securityTab
          : active === "remote"
            ? remoteTab
            : active === "integrations"
              ? integrationsTab
              : null,
  );

  const sections: {
    id: Section;
    label: string;
    icon: "sliders" | "palette" | "shield" | "keyboard" | "database" | "cloud" | "plug" | "info";
    description: string;
    tabs?: { id: string; label: string }[];
    title: string;
  }[] = $derived([
    {
      id: "general",
      label: t(lang, "nav.general.label"),
      icon: "sliders",
      title: t(lang, "nav.general.title"),
      description: t(lang, "nav.general.description"),
      tabs: [
        { id: "general", label: t(lang, "nav.general.general") },
        { id: "network", label: t(lang, "nav.general.network") },
      ],
    },
    {
      id: "appearance",
      label: t(lang, "nav.appearance.label"),
      icon: "palette",
      title: t(lang, "nav.appearance.title"),
      description: t(lang, "nav.appearance.description"),
      tabs: [
        { id: "theme", label: t(lang, "nav.appearance.theme") },
        { id: "display", label: t(lang, "nav.appearance.display") },
        { id: "window", label: t(lang, "nav.appearance.window") },
        { id: "layout", label: t(lang, "nav.appearance.layout") },
        { id: "toolbar", label: t(lang, "nav.appearance.toolbar") },
      ],
    },
    {
      id: "security",
      label: t(lang, "nav.security.label"),
      icon: "shield",
      title: t(lang, "nav.security.title"),
      description: t(lang, "nav.security.description"),
      tabs: [
        { id: "lock", label: t(lang, "nav.security.lock") },
        { id: "clipboard", label: t(lang, "nav.security.clipboard") },
        { id: "masterKey", label: t(lang, "nav.security.masterKey") },
        { id: "passwords", label: t(lang, "nav.security.passwords") },
        { id: "saving", label: t(lang, "nav.security.saving") },
        { id: "expiry", label: t(lang, "nav.security.expiry") },
      ],
    },
    {
      id: "keyboard",
      label: t(lang, "nav.keyboard.label"),
      icon: "keyboard",
      title: t(lang, "nav.keyboard.title"),
      description: t(lang, "nav.keyboard.description"),
    },
    {
      id: "database",
      label: t(lang, "nav.database.label"),
      icon: "database",
      title: t(lang, "nav.database.title"),
      description: t(lang, "nav.database.description"),
    },
    {
      id: "remote",
      label: t(lang, "nav.remote.label"),
      icon: "cloud",
      title: t(lang, "nav.remote.title"),
      description: t(lang, "nav.remote.description"),
      tabs: [
        { id: "s3", label: "S3" },
        { id: "webdav", label: "WebDAV" },
      ],
    },
    {
      id: "integrations",
      label: t(lang, "nav.integrations.label"),
      icon: "plug",
      title: t(lang, "nav.integrations.title"),
      description: t(lang, "nav.integrations.description"),
      tabs: [
        { id: "http", label: "KeePassHttp" },
        { id: "rpc", label: "KeePassRPC" },
        { id: "url", label: t(lang, "nav.integrations.urlOverrides") },
        { id: "autoType", label: t(lang, "autoType.title") },
      ],
    },
    {
      id: "about",
      label: t(lang, "nav.about.label"),
      icon: "info",
      title: t(lang, "nav.about.title"),
      description: t(lang, "nav.about.description"),
    },
  ]);

  const activeSection = $derived(sections.find((s) => s.id === active) ?? sections[0]);
</script>

<div
  class="settings-dialog settings-dialog--standalone"
  class:mobile-nav-open={mobileNavOpen}
  role="dialog"
  aria-label={t(lang, "nav.settings")}
>
  <aside class="settings-sidebar" data-tauri-drag-region>
    <div class="settings-brand">
      <span class="brand-icon"><AppIcon name="key" size={17} /></span>
      <div class="brand-text">
        <strong>SecPivot</strong>
        <small>v{appVersion}</small>
      </div>
    </div>
    <nav
      id="settings-primary-nav"
      class="settings-primary-nav"
      aria-label={t(lang, "nav.categories")}
    >
      {#each sections as section (section.id)}
        <button
          class="settings-nav-item"
          class:active={active === section.id}
          onclick={() => {
            active = section.id;
            if (section.id === "general") generalTab = "general";
            if (section.id === "appearance") appearanceTab = "theme";
            if (section.id === "security") securityTab = "lock";
            if (section.id === "remote") remoteTab = "s3";
            if (section.id === "integrations") integrationsTab = "http";
            mobileNavOpen = false;
          }}
        >
          <AppIcon name={section.icon} size={16} />
          <span>{section.label}</span>
        </button>
      {/each}
    </nav>
    <div class="sidebar-foot">
      <p class="sidebar-hint">{t(lang, "nav.hint")}</p>
    </div>
  </aside>

  {#if mobileNavOpen}
    <button
      class="settings-drawer-backdrop"
      aria-label={t(lang, "nav.closeNav")}
      onclick={() => (mobileNavOpen = false)}
    ></button>
  {/if}

  <div id="settings-content" class="settings-content" data-tauri-drag-region>
    <section class="settings-section-header" data-tauri-drag-region>
      <div class="settings-section-heading-row" data-tauri-drag-region>
        <div class="settings-heading-main">
          <button
            class="settings-nav-toggle"
            class:active={mobileNavOpen}
            onclick={() => (mobileNavOpen = !mobileNavOpen)}
            title={t(lang, "nav.categories")}
            aria-label={t(lang, "nav.toggleNav")}
            aria-controls="settings-primary-nav"
            aria-expanded={mobileNavOpen}
          >
            <AppIcon name="menu" size={15} />
          </button>
          <h2 class="settings-breadcrumb">{activeSection.title}</h2>
        </div>
        <div class="settings-section-actions">
          <span class="settings-count">
            {activeSection.tabs?.length
              ? t(lang, "nav.groups", { count: activeSection.tabs.length })
              : t(lang, "nav.page")}
          </span>
          <button
            class="close-button"
            onclick={onclose}
            title={t(lang, "nav.backHome")}
            aria-label={t(lang, "nav.backHome")}
          >
            <AppIcon name="chevron-left" size={15} />
          </button>
        </div>
      </div>

      {#if activeSection.tabs}
        <nav
          class="settings-subnav"
          aria-label={t(lang, "nav.subCategories", { title: activeSection.title })}
        >
          {#each activeSection.tabs as tab (tab.id)}
            <button
              class="settings-subnav-item"
              class:active={currentTab === tab.id}
              onclick={() => {
                if (active === "general") generalTab = tab.id as GeneralTab;
                if (active === "appearance") appearanceTab = tab.id as AppearanceTab;
                if (active === "security") securityTab = tab.id as SecurityTab;
                if (active === "remote") remoteTab = tab.id as RemoteTab;
                if (active === "integrations") integrationsTab = tab.id as IntegrationsTab;
              }}
            >
              {tab.label}
            </button>
          {/each}
        </nav>
      {:else}
        <div class="settings-subnav settings-subnav--single">
          <span class="settings-section-title">{activeSection.title}</span>
        </div>
      {/if}

      <p class="settings-section-description">{activeSection.description}</p>
    </section>

    {#if active === "general"}
      <GeneralSettingsPanel {onclose} showHeader={false} section={generalTab} />
    {:else if active === "appearance"}
      <AppearanceSettingsPanel {onclose} showHeader={false} section={appearanceTab} />
    {:else if active === "security"}
      <SecuritySettingsPanel {onclose} showHeader={false} section={securityTab} />
    {:else if active === "keyboard"}
      <KeyboardSettingsPanel {onclose} showHeader={false} />
    {:else if active === "database"}
      <DatabaseSettingsPanel {onclose} showHeader={false} />
    {:else if active === "remote"}
      <RemoteSettingsPanel {onclose} showHeader={false} kind={remoteTab} />
    {:else if active === "integrations"}
      {#if integrationsTab === "rpc"}
        <RpcSettingsPanel {onclose} showHeader={false} />
      {:else if integrationsTab === "url"}
        <UrlOverridesSettingsPanel {onclose} showHeader={false} />
      {:else if integrationsTab === "autoType"}
        <AutoTypeSettingsPanel {onclose} showHeader={false} />
      {:else}
        <BridgeSettingsPanel {onclose} showHeader={false} />
      {/if}
    {:else if active === "about"}
      <AboutSettingsPanel {onclose} showHeader={false} {appVersion} />
    {/if}
  </div>
</div>

<style>
  .settings-dialog {
    position: relative;
    display: grid;
    grid-template-columns: 168px minmax(0, 1fr);
    width: 100%;
    height: 100%;
    color: var(--text-primary);
    background: var(--glass-settings-canvas, var(--bg-settings));
  }

  .settings-dialog--standalone {
    border: 0;
    border-radius: 0;
  }

  .settings-sidebar {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-right: 1px solid var(--border-subtle);
    background: var(--glass-sidebar-fill, var(--surface-bg));
    backdrop-filter: var(--glass-filter, none);
  }

  .settings-brand {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 14px 14px 12px;
  }

  .brand-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 30px;
    height: 30px;
    flex: 0 0 auto;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-icon-radius, 7px);
    color: var(--warning-color);
    background: var(--card-bg);
  }

  .brand-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .brand-text strong {
    font-size: 13px;
    font-weight: 590;
    letter-spacing: 0.01em;
  }

  .brand-text small {
    margin-top: 1px;
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    font-variant-numeric: tabular-nums;
  }

  .settings-primary-nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 4px 8px;
  }

  .settings-nav-item {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    height: 32px;
    padding: 0 10px;
    border: 1px solid transparent;
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-secondary);
    background: transparent;
    font-size: var(--settings-control-size, var(--font-size-secondary, 11px));
    text-align: left;
    cursor: pointer;
  }

  .settings-nav-item:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .settings-nav-item.active {
    border-color: var(--glass-selected-border, var(--selection-color));
    color: var(--text-primary);
    background: var(
      --glass-selected-fill,
      color-mix(in srgb, var(--selection-color) 15%, var(--hover-bg))
    );
    box-shadow: var(--glass-card-shadow, none);
  }

  .sidebar-foot {
    margin-top: auto;
    padding: 12px 14px;
    border-top: 1px solid var(--border-subtle);
  }

  .sidebar-hint {
    margin: 0;
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    line-height: 1.5;
  }

  .settings-content {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--bg-settings);
  }

  .settings-section-header {
    flex: 0 0 auto;
    padding: 16px 18px 10px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .settings-section-heading-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .settings-heading-main {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .settings-nav-toggle,
  .settings-drawer-backdrop {
    display: none;
  }

  .settings-breadcrumb {
    margin: 0;
    color: var(--text-primary);
    font-size: var(--settings-page-title-size, 18px);
    font-weight: 590;
  }

  .settings-section-actions {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .settings-count {
    color: var(--text-faint);
    font-size: var(--settings-note-size, var(--font-size-tiny, 10px));
    font-variant-numeric: tabular-nums;
  }

  .settings-subnav {
    display: flex;
    flex-wrap: nowrap;
    gap: 2px;
    min-width: 0;
    max-width: 100%;
    margin-top: 12px;
    overflow-x: auto;
    overscroll-behavior-x: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
  }

  .settings-subnav--single {
    margin-top: 9px;
  }

  .settings-subnav-item {
    flex: 0 0 auto;
    padding: 4px 10px;
    border: 1px solid transparent;
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: transparent;
    font-size: var(--settings-control-size, var(--font-size-secondary, 11px));
    white-space: nowrap;
    cursor: pointer;
  }

  .settings-subnav-item:focus-visible {
    outline-offset: -2px;
  }

  .settings-subnav-item:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .settings-subnav-item.active {
    border-color: var(--glass-selected-border, var(--border-color));
    color: var(--text-primary);
    background: var(--glass-selected-fill, var(--card-bg));
    box-shadow: var(--glass-card-shadow, none);
  }

  .settings-section-title {
    color: var(--text-muted);
    font-size: var(--settings-control-size, var(--font-size-secondary, 11px));
  }

  .settings-section-description {
    margin: 8px 0 0;
    color: var(--text-muted);
    font-size: var(--settings-description-size, var(--font-size-secondary, 11px));
    line-height: 1.5;
  }

  @media (forced-colors: none) {
    :global(:root:is([data-theme="liquid-dark"], [data-theme="liquid-light"])) .settings-content {
      background: transparent;
    }

    :global(:root[data-theme="light"]) .settings-dialog {
      background: linear-gradient(
        135deg,
        color-mix(in srgb, var(--surface-bg) 90%, transparent),
        color-mix(in srgb, var(--bg-settings) 82%, transparent) 65%,
        color-mix(in srgb, var(--bg-app) 78%, transparent)
      );
    }

    :global(:root[data-theme="light"]) .settings-content {
      background: transparent;
    }

    :global(:root[data-theme="light"]) .settings-sidebar {
      background: linear-gradient(
        180deg,
        color-mix(in srgb, var(--surface-bg) 72%, transparent),
        color-mix(in srgb, var(--bg-settings) 58%, transparent)
      );
    }

    :global(:root[data-theme="light"]) .settings-nav-item.active {
      color: var(--card-bg);
      background: var(--selection-color);
      box-shadow: 0 3px 8px color-mix(in srgb, var(--selection-color) 16%, transparent);
    }

    :global(:root[data-theme="light"]) .settings-subnav-item.active {
      color: var(--selection-color);
      border-color: color-mix(in srgb, var(--selection-color) 30%, var(--border-subtle));
      box-shadow: 0 1px 4px color-mix(in srgb, var(--text-primary) 5%, transparent);
    }
  }

  @media (max-width: 720px) {
    .settings-dialog {
      display: block;
      min-width: 0;
      height: 100%;
      overflow: hidden;
    }

    .settings-sidebar {
      position: absolute;
      inset: 0 auto 0 0;
      z-index: 6;
      width: min(82vw, 300px);
      border-right: 1px solid var(--border-color);
      box-shadow: 0 0 24px rgba(0, 0, 0, 0.3);
      visibility: hidden;
      pointer-events: none;
      transform: translateX(-100%);
      transition:
        transform 0.16s ease,
        visibility 0s linear 0.16s;
    }

    .settings-dialog.mobile-nav-open .settings-sidebar {
      visibility: visible;
      pointer-events: auto;
      transform: translateX(0);
      transition-delay: 0s;
    }

    .settings-drawer-backdrop {
      position: absolute;
      inset: 0;
      z-index: 5;
      display: block;
      padding: 0;
      border: 0;
      background: color-mix(in srgb, #000 35%, transparent);
    }

    .settings-content {
      width: 100%;
      height: 100%;
    }

    .settings-section-header {
      padding: 10px 12px 9px;
    }

    .settings-nav-toggle {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      width: 32px;
      height: 32px;
      flex: 0 0 auto;
      padding: 0;
      border: 1px solid var(--border-color);
      border-radius: var(--settings-control-radius, 6px);
      color: var(--text-muted);
      background: var(--card-bg);
      cursor: pointer;
    }

    .settings-nav-toggle:hover,
    .settings-nav-toggle.active {
      color: var(--text-primary);
      background: var(--hover-bg);
    }

    .settings-nav-item {
      min-height: 40px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .settings-sidebar {
      transition: none;
    }
  }
</style>
