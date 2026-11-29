// Forma de la configuración y sus valores por defecto.
import type { Account } from "../../shared/accounts/account";
import { SHORTCUT_ACTIONS, type ShortcutActionId } from "../../shared/shortcuts/actions";
import type { Shortcut } from "../../shared/shortcuts/shortcut";

export interface AccountSettings {
  id: string;
  name: string;
  className: string;
  inCycle: boolean;
  shortcut: Shortcut | null;
}

export interface WindowOptions {
  startWithWindows: boolean;
  openMaximized: boolean;
  keepInTray: boolean;
  sidebarSide: "left" | "right";
  showNames: boolean;
}

export interface BackgroundOptions {
  focusOnOpen: boolean;
  powerSaving: boolean;
  muteBackground: boolean;
}

export interface Settings {
  shortcuts: Record<ShortcutActionId, Shortcut | null>;
  accounts: AccountSettings[];
  primaryId: string | null;
  window: WindowOptions;
  background: BackgroundOptions;
}

export function defaultSettings(accounts: readonly Account[]): Settings {
  const shortcuts = {} as Settings["shortcuts"];
  for (const action of SHORTCUT_ACTIONS) {
    shortcuts[action.id] = action.defaultShortcut;
  }
  return {
    shortcuts,
    accounts: accounts.map(({ id, name, className, inCycle }) => ({
      id,
      name,
      className,
      inCycle,
      shortcut: null,
    })),
    primaryId: accounts.find((account) => account.primary)?.id ?? null,
    window: {
      startWithWindows: false,
      openMaximized: true,
      keepInTray: true,
      sidebarSide: "left",
      showNames: true,
    },
    background: {
      focusOnOpen: true,
      powerSaving: true,
      muteBackground: false,
    },
  };
}
