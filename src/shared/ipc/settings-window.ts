// Apertura, cierre y tamaño de la ventana de configuración.
import { invoke } from "@tauri-apps/api/core";
import { isTauri, previewPage } from "./runtime";

export async function openSettings(): Promise<void> {
  if (isTauri()) {
    await invoke("open_settings");
    return;
  }
  previewPage("settings.html");
}

export async function closeSettings(): Promise<void> {
  if (isTauri()) {
    await invoke("close_settings");
    return;
  }
  previewPage("index.html");
}

export async function fitSettings(height: number): Promise<void> {
  if (isTauri()) {
    await invoke("fit_settings", { height });
  }
}
