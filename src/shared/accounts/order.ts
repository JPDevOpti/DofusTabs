// Cambio de orden de una lista de cuentas.
export function moveItem<T>(items: readonly T[], from: number, to: number): T[] {
  const moved = [...items];
  const valid = (index: number) => index >= 0 && index < moved.length;
  if (from === to || !valid(from) || !valid(to)) return moved;
  moved.splice(to, 0, ...moved.splice(from, 1));
  return moved;
}
