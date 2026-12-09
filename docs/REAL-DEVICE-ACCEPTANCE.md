# Real-device acceptance checklist

These behaviours already pass their synthetic fixtures, so this list is about
proving the OS actually cooperates — not about whether the logic is written.
Run it on a Windows desktop with the debug build
(`src-tauri/target/debug/secpivot-desktop.exe`).

For each row the fixture column names the synthetic evidence that already
passes; a failure here is therefore a platform-integration bug, not a logic bug.

## 1. Window, tray and restore — fixture: `npm run test:window-search`, `test:tray-paths`

| #   | Setting                                                                 | Action                                     | Expected                                                           |
| --- | ----------------------------------------------------------------------- | ------------------------------------------ | ------------------------------------------------------------------ |
| 1.1 | Appearance → Window → `startMinimizedAndLocked` = true                  | Launch the app with no vault open          | Main window starts minimized and locked; no vault content is drawn |
| 1.2 | `minimizeAfterOpeningDatabase` = true                                   | Open a vault                               | Window minimizes after a successful open                           |
| 1.3 | `focusQuickFindOnRestore` = true                                        | Minimize, then restore from the taskbar    | Quick Find receives focus                                          |
| 1.4 | `focusQuickFindOnUntray` = true                                         | Minimize to tray, then click the tray icon | Window shows and Quick Find receives focus                         |
| 1.5 | `minimizeToTray` = true                                                 | Minimize                                   | Window disappears from the taskbar; tray icon remains              |
| 1.6 | `escapeAction` = each of none / lock / minimize / minimizeToTray / exit | Press Esc with no dialog open              | Exactly the configured action happens                              |

## 2. Idle and system lock — fixture: `npm run test:idle-exit`, `test:entry-list-system-lock`

| #   | Action                                                    | Expected                                                     |
| --- | --------------------------------------------------------- | ------------------------------------------------------------ |
| 2.1 | Wait for the configured idle interval                     | Vault locks at the interval, not earlier                     |
| 2.2 | Lock the workstation (Win+L) and unlock                   | Vault is locked on return                                    |
| 2.3 | Switch user or start an RDP session                       | Vault locks on session change                                |
| 2.4 | Suspend and resume the machine                            | Vault locks on resume                                        |
| 2.5 | Start an exit while a save is still running               | Save completes or the exit is refused; no half-written vault |
| 2.6 | Start an exit, then open another vault before it finishes | The exit does not close the new workspace                    |

## 3. Clipboard lifecycle — fixture: `npm run test:clipboard-write`, `test:entry-menu-publication`

| #   | Action                                                           | Expected                                                                               |
| --- | ---------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| 3.1 | Copy a password in the app, then copy that same text in Notepad  | The app does not treat the Notepad copy as its own; the wipe timer still applies to it |
| 3.2 | Copy a password, then minimise and let the timeout pass          | Clipboard is cleared                                                                   |
| 3.3 | Copy a password and quit                                         | Clipboard is cleared on exit                                                           |
| 3.4 | Copy a password, then copy something else before the timer fires | The replacement is not wiped by the old timer                                          |
| 3.5 | Check Windows clipboard history and cloud sync                   | The wiper/exclusion behaviour matches the configured privacy format                    |

## 4. Auto-Type input — fixture: `npm run test:autotype-replay`, `test:autotype-safety-window`, `test:autotype-values-command`

| #   | Action                                                       | Expected                                                                        |
| --- | ------------------------------------------------------------ | ------------------------------------------------------------------------------- |
| 4.1 | Global Auto-Type into Notepad                                | Username, Tab and password are typed in that order                              |
| 4.2 | Auto-Type, then switch the target window mid-replay          | Replay aborts instead of typing into the wrong window                           |
| 4.3 | Auto-Type with the character picker                          | Picker shows, hidden/revealed values behave, cancel leaves the target untouched |
| 4.4 | Auto-Type with a password reference and confirmation enabled | One confirmation per operation, then plaintext output                           |
| 4.5 | HOTP Auto-Type, then cancel                                  | The consumed counter state survives the cancel                                  |
| 4.6 | Auto-Type with a non-US keyboard layout (HKL)                | Characters land correctly; unsupported characters report rather than mistype    |

## 5. Dialogs and files — fixture: `npm run test:vault-credentials`, `test:options-unified`

| #   | Action                                                                   | Expected                                                                     |
| --- | ------------------------------------------------------------------------ | ---------------------------------------------------------------------------- |
| 5.1 | Open a KDBX newer than 4.1                                               | Prompt warns that unknown features are dropped on load and asks for a backup |
| 5.2 | Change the master key                                                    | Dialog matches the configured policy flags; cancel changes nothing           |
| 5.3 | Open with a weak KDF                                                     | Upgrade offer appears with real benchmark numbers                            |
| 5.4 | Keyfile-only open, then save as                                          | Both succeed; the reopened file needs the same keyfile                       |
| 5.5 | Close the window with unsaved changes, with `autoSaveOnClose` on and off | Auto-save path saves; otherwise the save/keep/cancel prompt appears          |
| 5.6 | Tray → exit with unsaved changes                                         | Same prompt behaviour as closing the window                                  |

## What to report back

For any row that fails, the useful evidence is: the row number, the setting
value, what happened instead, and whether the debug build was rebuilt from
current `main`. A failing row here is a genuine platform bug and goes back
into TODO as a concrete defect rather than a verification item.
