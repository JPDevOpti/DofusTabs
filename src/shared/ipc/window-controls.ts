// Controles de la ventana actual: minimizar, maximizar y cerrar.
import { getCurrentWindow } from "@tauri-apps/api/window";
import { isTauri } from "./runtime";

export async function minimizeWindow(): Promise<void> {
  if (isTauri()) {
    await getCurrentWindow().minimize();
  }
}

export async function toggleMaximizeWindow(): Promise<void> {
  if (isTauri()) {
    await getCurrentWindow().toggleMaximize();
  }
}

export async function closeWindow(): Promise<void> {
  if (isTauri()) {
    await getCurrentWindow().close();
  }
}
