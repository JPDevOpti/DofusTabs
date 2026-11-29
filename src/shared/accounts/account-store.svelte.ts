// Estado de las cuentas abiertas y de la cuenta activa de la ventana principal.
import {
  fetchAccounts,
  onAccountsChanged,
  sendMoveAccount,
  sendSelectAccount,
  type AccountsState,
} from "../ipc/accounts";
import { isTauri } from "../ipc/runtime";
import type { Account } from "./account";
import { moveItem } from "./order";
import { loadSampleAccounts } from "./sample-accounts";

interface AccountStore {
  accounts: Account[];
  activeId: string | null;
}

const initial = isTauri() ? [] : loadSampleAccounts(window.location.search);

export const accountStore = $state<AccountStore>({
  accounts: initial,
  activeId: (initial.find((account) => account.primary) ?? initial[0])?.id ?? null,
});

function apply(state: AccountsState | null): void {
  if (!state) return;
  accountStore.accounts = state.accounts;
  accountStore.activeId = state.activeId;
}

// Cuentas reales dentro de Tauri
async function follow(): Promise<void> {
  await onAccountsChanged(apply);
  apply(await fetchAccounts());
}

void follow();

export function selectAccount(id: string): void {
  accountStore.activeId = id;
  void sendSelectAccount(id);
}

export function moveAccount(id: string, to: number): void {
  const from = accountStore.accounts.findIndex((account) => account.id === id);
  if (from === -1 || from === to || to < 0 || to >= accountStore.accounts.length) return;
  accountStore.accounts = moveItem(accountStore.accounts, from, to);
  void sendMoveAccount(id, to);
}
