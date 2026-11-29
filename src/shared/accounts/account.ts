// Tipo de una cuenta abierta, compartido por la barra, el área de juego y la configuración.
export interface Account {
  id: string;
  name: string;
  className: string;
  primary: boolean;
  inCycle: boolean;
}
