// Pruebas de la lectura del registro de cambios.
import { describe, expect, it } from "vitest";
import pkg from "../../../package.json" with { type: "json" };
import source from "../../../CHANGELOG.md?raw";
import { parseChangelog } from "./changelog";

const SAMPLE = `# Cambios

Texto de introducción.

## 1.1.0 - En desarrollo

Primera línea del resumen.
Segunda línea del resumen.

### Nuevo

- Ventana maestra
- Barra lateral

### Eliminado

- Overlay flotante

## 1.0.0

### Incluía

- Atajos globales
`;

describe("parseChangelog", () => {
  it("separa cada versión con su etiqueta de fecha", () => {
    const releases = parseChangelog(SAMPLE);
    expect(releases.map((release) => release.version)).toEqual(["1.1.0", "1.0.0"]);
    expect(releases.map((release) => release.date)).toEqual(["En desarrollo", ""]);
  });

  it("une en el resumen el texto anterior a la primera sección", () => {
    const [latest, oldest] = parseChangelog(SAMPLE);
    expect(latest.summary).toBe("Primera línea del resumen. Segunda línea del resumen.");
    expect(oldest.summary).toBe("");
  });

  it("agrupa las viñetas bajo su sección", () => {
    const [latest, oldest] = parseChangelog(SAMPLE);
    expect(latest.sections).toEqual([
      { title: "Nuevo", items: ["Ventana maestra", "Barra lateral"] },
      { title: "Eliminado", items: ["Overlay flotante"] },
    ]);
    expect(oldest.sections).toEqual([{ title: "Incluía", items: ["Atajos globales"] }]);
  });

  it("no devuelve versiones si el texto no tiene ninguna", () => {
    expect(parseChangelog("# Cambios\n\nSin versiones.\n- Viñeta suelta\n")).toEqual([]);
  });
});

describe("CHANGELOG.md", () => {
  it("empieza por la versión de package.json", () => {
    expect(parseChangelog(source)[0]?.version).toBe(pkg.version);
  });
});
