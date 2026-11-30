/** Fixed KeePass advanced recipes; no entry-derived values enter menu data. */
export const ADVANCED_AUTOTYPE_COMMANDS = [
  { id: "autotype-advanced-username", sequence: "{USERNAME}", label: "autoType.commandUsername" },
  {
    id: "autotype-advanced-username-enter",
    sequence: "{USERNAME}{ENTER}",
    label: "autoType.commandUsernameEnter",
  },
  { id: "autotype-advanced-password", sequence: "{PASSWORD}", label: "autoType.commandPassword" },
  {
    id: "autotype-advanced-password-enter",
    sequence: "{PASSWORD}{ENTER}",
    label: "autoType.commandPasswordEnter",
  },
  {
    id: "autotype-advanced-login",
    sequence: "{USERNAME}{TAB}{PASSWORD}",
    label: "autoType.commandLogin",
  },
  {
    id: "autotype-advanced-login-enter",
    sequence: "{USERNAME}{TAB}{PASSWORD}{ENTER}",
    label: "autoType.commandLoginEnter",
  },
  {
    id: "autotype-advanced-login-two-tabs",
    sequence: "{USERNAME}{TAB}{TAB}{PASSWORD}",
    label: "autoType.commandLoginTwoTabs",
  },
  {
    id: "autotype-advanced-login-two-tabs-enter",
    sequence: "{USERNAME}{TAB}{TAB}{PASSWORD}{ENTER}",
    label: "autoType.commandLoginTwoTabsEnter",
  },
] as const;

/** Native OTP actions are dispatched separately from renderer sequences. */
export const ADVANCED_AUTOTYPE_OTP_COMMANDS = [
  { id: "autotype-advanced-hotp", kind: "hotp", label: "autoType.commandHotp" },
  { id: "autotype-advanced-totp", kind: "totp", label: "autoType.commandTotp" },
] as const;

export function advancedAutoTypeOtpKind(id: string): "hotp" | "totp" | undefined {
  return ADVANCED_AUTOTYPE_OTP_COMMANDS.find((command) => command.id === id)?.kind;
}

export function advancedAutoTypeSequence(id: string): string | undefined {
  return ADVANCED_AUTOTYPE_COMMANDS.find((command) => command.id === id)?.sequence;
}
