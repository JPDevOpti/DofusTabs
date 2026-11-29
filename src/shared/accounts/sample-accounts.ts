// Cuentas de ejemplo para la vista previa en el navegador; con ?empty en la URL no hay ninguna.
import type { Account } from "./account";

const SAMPLE_ACCOUNTS: readonly Account[] = [
  {
    id: "kael",
    name: "Kael-Dras",
    className: "Yopuka",
    game: "dofus3",
    primary: true,
    inCycle: true,
  },
  {
    id: "mire",
    name: "Mirelune",
    className: "Aniripsa",
    game: "dofus3",
    primary: false,
    inCycle: true,
  },
  { id: "tovak", name: "Tovak", className: "Ocra", game: "dofus3", primary: false, inCycle: false },
];

export function loadSampleAccounts(search: string): Account[] {
  if (new URLSearchParams(search).has("empty")) {
    return [];
  }
  return SAMPLE_ACCOUNTS.map((account) => ({ ...account }));
}
