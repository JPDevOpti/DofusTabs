#!/usr/bin/env bash
# Simulación de clientes del juego: abre o cierra tres terminales que DofusTabs toma por cuentas.
set -euo pipefail

CLASS="dofus-sim"
TITLES=(
  "Kael-Dras - Yopuka - Dofus"
  "Mirelune - Aniripsa - Dofus"
  "Tovak - Ocra - Dofus"
)
PATTERN="^[a]lacritty --class ${CLASS} "

# Cierre de las terminales
stop() {
  if pkill -f "${PATTERN}"; then
    echo "Terminales de prueba cerradas."
  else
    echo "No hay terminales de prueba abiertas."
  fi
}

# Apertura de las terminales
start() {
  if ! command -v alacritty >/dev/null; then
    echo "Falta alacritty." >&2
    exit 1
  fi
  if pgrep -f "${PATTERN}" >/dev/null; then
    echo "Las terminales de prueba ya están abiertas. Ciérralas con: $0 stop" >&2
    exit 1
  fi
  for title in "${TITLES[@]}"; do
    setsid -f alacritty --class "${CLASS}" -o window.dynamic_title=false -T "${title}" \
      >/dev/null 2>&1
    echo "Abierta: ${title}"
  done
  echo "Abre DofusTabs con DOFUSTABS_CLASS_PREFIX=${CLASS} para acoplar solo estas terminales."
}

case "${1:-start}" in
  start) start ;;
  stop) stop ;;
  *)
    echo "Uso: $0 [start|stop]" >&2
    exit 1
    ;;
esac
