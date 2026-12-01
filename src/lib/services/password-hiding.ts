import { get } from "svelte/store";
import { appSettings } from "$lib/services/settings";
import { vault } from "$lib/services/vault";
import { PasswordHidingWorkspace } from "$lib/utils/password-hiding";

let installed = false;

/** One main-renderer lifetime observer, retained across navigation to settings.
 * It observes only session IDs and stores only the visibility boolean. */
export function initializePasswordHiding(): void {
  if (installed) return;
  installed = true;
  const workspace = new PasswordHidingWorkspace();
  vault.tabs.subscribe((sessions) => {
    const preference = get(appSettings).security;
    if (
      workspace.observe(
        sessions.map((session) => session.sessionId),
        preference.rememberHidingPasswordsMain,
      )
    ) {
      appSettings.updateSecurity("hidePasswordsMain", true);
    }
  });
}
