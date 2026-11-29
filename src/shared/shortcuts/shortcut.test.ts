// Pruebas del texto de los atajos.
import { describe, expect, it } from "vitest";
import { formatShortcut } from "./shortcut";

describe("formatShortcut", () => {
  it("devuelve una etiqueta por tecla de la combinación", () => {
    expect(formatShortcut({ code: "F4", ctrl: true, shift: true })).toEqual([
      "Ctrl",
      "Shift",
      "F4",
    ]);
  });

  it("muestra la tecla Home como Inicio", () => {
    expect(formatShortcut({ code: "Home" })).toEqual(["Inicio"]);
  });
});
