// Entorno de ejecución: dentro de Tauri o en un navegador normal.
export function isTauri(): boolean {
  return "__TAURI_INTERNALS__" in window;
}

// Vista previa en el navegador
export function previewPage(page: string): void {
  window.location.assign(`${page}${window.location.search}`);
}
