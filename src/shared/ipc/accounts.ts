// Cuentas abiertas: estado, cambios y área de juego entre la interfaz y Rust.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Account } from "../accounts/account";
import { isTauri } from "./runtime";

export interface AccountsState {
  accounts: Account[];
  activeId: string | null;
}

export interface GameArea {
  x: number;
  y: number;
  width: number;
  height: number;
}

const ACCOUNTS_EVENT = "accounts-changed";

export async function fetchAccounts(): Promise<AccountsState | null> {
  if (!isTauri()) return null;
  return invoke<AccountsState>("get_accounts");
}

export async function onAccountsChanged(handler: (state: AccountsState) => void): Promise<void> {
  if (isTauri()) {
    await listen<AccountsState>(ACCOUNTS_EVENT, (event) => handler(event.payload));
  }
}

export async function sendSelectAccount(id: string): Promise<void> {
  if (isTauri()) {
    await invoke("select_account", { id });
  }
}

export async function sendMoveAccount(id: string, to: number): Promise<void> {
  if (isTauri()) {
    await invoke("move_account", { id, to });
  }
}

export async function sendGameArea(area: GameArea): Promise<void> {
  if (isTauri()) {
    await invoke("set_game_area", { ...area });
  }
}
