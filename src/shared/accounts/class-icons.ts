// Iconos de las clases del juego, por nombre de clase.
const urls = import.meta.glob<string>("../../assets/class-icons/*.png", {
  eager: true,
  query: "?url",
  import: "default",
});

const icons = new Map(
  Object.entries(urls).map(([path, url]) => [path.slice(path.lastIndexOf("/") + 1, -4), url]),
);

export function classIconUrl(className: string): string | undefined {
  return icons.get(className);
}
