// Modelo de un atajo de teclado, su captura desde el teclado y su texto para la interfaz.
export interface Shortcut {
  code: string;
  ctrl?: boolean;
  alt?: boolean;
  shift?: boolean;
  meta?: boolean;
}

// Nombres de teclas en español
const KEY_LABELS: Record<string, string> = {
  Home: "Inicio",
  End: "Fin",
  PageUp: "Re Pág",
  PageDown: "Av Pág",
  Insert: "Ins",
  Delete: "Supr",
  Backspace: "Retroceso",
  Enter: "Intro",
  NumpadEnter: "Num Intro",
  Space: "Espacio",
  Tab: "Tab",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
};

const MODIFIER_KEYS = new Set(["Control", "Alt", "Shift", "Meta", "AltGraph"]);

function keyLabel(code: string): string {
  if (code in KEY_LABELS) {
    return KEY_LABELS[code];
  }
  const numpad = /^Numpad(\d)$/.exec(code);
  if (numpad) {
    return `Num ${numpad[1]}`;
  }
  return code.replace(/^(Key|Digit)/, "");
}

export function formatShortcut(shortcut: Shortcut): string[] {
  const labels: string[] = [];
  if (shortcut.ctrl) labels.push("Ctrl");
  if (shortcut.alt) labels.push("Alt");
  if (shortcut.shift) labels.push("Shift");
  if (shortcut.meta) labels.push("Win");
  labels.push(keyLabel(shortcut.code));
  return labels;
}

export function shortcutFromEvent(event: KeyboardEvent): Shortcut | null {
  if (MODIFIER_KEYS.has(event.key) || !event.code) {
    return null;
  }
  return {
    code: event.code,
    ctrl: event.ctrlKey,
    alt: event.altKey,
    shift: event.shiftKey,
    meta: event.metaKey,
  };
}
