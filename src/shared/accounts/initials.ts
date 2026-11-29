// Letras que representan a una cuenta cuando no hay icono de clase.
export function nameInitials(name: string): string {
  const words = name.trim().split(/\s+/).filter(Boolean);
  if (words.length === 0) return "";
  const letters = words.map((word) => [...word]);
  if (letters.length === 1) return letters[0].slice(0, 2).join("");
  return letters[0][0] + letters[letters.length - 1][0];
}
