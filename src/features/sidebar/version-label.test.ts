// Pruebas de la etiqueta de versión.
import { expect, it } from "vitest";
import { versionLabel } from "./version-label";

it("reduce la versión a mayor y menor", () => {
  expect(versionLabel("1.1.0")).toBe("v1.1");
});
