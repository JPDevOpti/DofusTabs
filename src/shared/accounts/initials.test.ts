// Pruebas de las letras que representan a una cuenta sin icono.
import { describe, expect, it } from "vitest";
import { nameInitials } from "./initials";

describe("nameInitials", () => {
  it("toma las dos primeras letras de un nombre de una palabra", () => {
    expect(nameInitials("Mirelune")).toBe("Mi");
    expect(nameInitials("Kael-Dras")).toBe("Ka");
    expect(nameInitials("X")).toBe("X");
  });

  it("toma la primera letra de la primera y de la última palabra", () => {
    expect(nameInitials("Cuenta 1")).toBe("C1");
    expect(nameInitials("Cuenta 12")).toBe("C1");
    expect(nameInitials("  Ana   de   Brakmar ")).toBe("AB");
  });

  it("no parte letras con tilde ni símbolos compuestos", () => {
    expect(nameInitials("Ñandú")).toBe("Ña");
    expect(nameInitials("𝔇ofus")).toBe("𝔇o");
  });

  it("no devuelve nada para un nombre vacío", () => {
    expect(nameInitials("")).toBe("");
    expect(nameInitials("   ")).toBe("");
  });
});
