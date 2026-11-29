// Acciones con atajo global y sus combinaciones por defecto.
import type { Shortcut } from "./shortcut";

export type ShortcutActionId = "previous" | "next" | "primary" | "pause";

export interface ShortcutAction {
  id: ShortcutActionId;
  label: string;
  defaultShortcut: Shortcut | null;
}

export const SHORTCUT_ACTIONS: readonly ShortcutAction[] = [
  { id: "previous", label: "Cuenta anterior", defaultShortcut: { code: "F1" } },
  { id: "next", label: "Cuenta siguiente", defaultShortcut: { code: "F2" } },
  { id: "primary", label: "Ir a la cuenta principal", defaultShortcut: { code: "F3" } },
  { id: "pause", label: "Pausar los atajos", defaultShortcut: null },
];
