// Tipo de una cuenta abierta, compartido por la barra, el área de juego y la configuración.
export type Game = "dofus3" | "retro";

export interface Account {
  id: string;
  name: string;
  className: string;
  game: Game;
  primary: boolean;
  inCycle: boolean;
}
