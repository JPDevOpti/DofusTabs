// Apertura y cierre de la ventana de novedades.
import { invoke } from "@tauri-apps/api/core";
import { isTauri, previewPage } from "./runtime";

export async function openChangelog(): Promise<void> {
  if (isTauri()) {
    await invoke("open_changelog");
    return;
  }
  previewPage("changelog.html");
}

export async function closeChangelog(): Promise<void> {
  if (isTauri()) {
    await invoke("close_changelog");
    return;
  }
  previewPage("index.html");
}
