// Cálculo de la cuenta siguiente en el ciclo de cambio de cuentas.
import type { Account } from "./account";

export function nextInCycle(
  accounts: readonly Account[],
  activeId: string | null,
): Account | undefined {
  const start = accounts.findIndex((account) => account.id === activeId);
  for (let step = 1; step <= accounts.length; step += 1) {
    const candidate = accounts[(start + step) % accounts.length];
    if (candidate.inCycle && candidate.id !== activeId) {
      return candidate;
    }
  }
  return undefined;
}
