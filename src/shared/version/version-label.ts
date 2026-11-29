// Etiqueta corta de una versión.
export function versionLabel(version: string): string {
  const [major, minor] = version.split(".");
  return `v${major}.${minor}`;
}
