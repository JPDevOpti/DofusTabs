// Estado de las cuentas abiertas y de la cuenta activa de la ventana principal.
import type { Account } from "./account";
import { moveItem } from "./order";
import { loadSampleAccounts } from "./sample-accounts";

interface AccountStore {
  accounts: Account[];
  activeId: string | null;
}

const initial = loadSampleAccounts(window.location.search);

export const accountStore = $state<AccountStore>({
  accounts: initial,
  activeId: (initial.find((account) => account.primary) ?? initial[0])?.id ?? null,
});

export function selectAccount(id: string): void {
  accountStore.activeId = id;
}

export function moveAccount(id: string, to: number): void {
  const from = accountStore.accounts.findIndex((account) => account.id === id);
  accountStore.accounts = moveItem(accountStore.accounts, from, to);
}
