// Etiqueta corta de la versión que se muestra en la barra lateral.
export function versionLabel(version: string): string {
  const [major, minor] = version.split(".");
  return `v${major}.${minor}`;
}
