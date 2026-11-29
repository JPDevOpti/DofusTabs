// Detección del entorno: dentro de Tauri o en un navegador normal.
export function isTauri(): boolean {
  return "__TAURI_INTERNALS__" in window;
}
