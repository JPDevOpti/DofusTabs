// Cuentas de ejemplo mientras Rust no entrega las reales; con ?empty en la URL no hay ninguna.
import type { Account } from "./account";

const SAMPLE_ACCOUNTS: readonly Account[] = [
  { id: "kael", name: "Kael-Dras", className: "Yopuka", primary: true, inCycle: true },
  { id: "mire", name: "Mirelune", className: "Aniripsa", primary: false, inCycle: true },
  { id: "tovak", name: "Tovak", className: "Ocra", primary: false, inCycle: false },
];

export function loadSampleAccounts(search: string): Account[] {
  if (new URLSearchParams(search).has("empty")) {
    return [];
  }
  return SAMPLE_ACCOUNTS.map((account) => ({ ...account }));
}
