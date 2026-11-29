// Pruebas de la cuenta siguiente en el ciclo.
import { describe, expect, it } from "vitest";
import type { Account } from "./account";
import { nextInCycle } from "./cycle";

function account(id: string, inCycle: boolean): Account {
  return { id, name: id, className: "Yopuka", game: "dofus3", primary: false, inCycle };
}

describe("nextInCycle", () => {
  it("salta las cuentas fuera del ciclo", () => {
    const accounts = [account("a", true), account("b", false), account("c", true)];
    expect(nextInCycle(accounts, "a")?.id).toBe("c");
  });

  it("vuelve al inicio al llegar al final", () => {
    const accounts = [account("a", true), account("b", true), account("c", false)];
    expect(nextInCycle(accounts, "b")?.id).toBe("a");
  });

  it("no devuelve nada si no hay otra cuenta en el ciclo", () => {
    const accounts = [account("a", true), account("b", false)];
    expect(nextInCycle(accounts, "a")).toBeUndefined();
  });

  it("funciona cuando la cuenta activa está fuera del ciclo", () => {
    const accounts = [account("a", true), account("b", false), account("c", true)];
    expect(nextInCycle(accounts, "b")?.id).toBe("c");
  });
});
