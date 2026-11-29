# DofusTabs

Ventana maestra para jugar Dofus con varias cuentas en Windows: una sola ventana sin marco, con una barra lateral que muestra una ficha por cuenta y una ventana de configuración aparte.

Hecha con **Rust + Tauri 2** y una interfaz en **Svelte + TypeScript**.

## Estado

En Linux con Hyprland la aplicación detecta las ventanas del juego abiertas, muestra una ficha por cuenta, acopla la ventana de la cuenta activa, oculta las demás y cambia de cuenta con un clic o con los atajos globales (F1 anterior, F2 siguiente, F3 principal). En los demás sistemas todavía no detecta los clientes del juego. La configuración aún no se guarda.

## Estructura

```
crates/core               Dominio: reglas que no dependen de Windows, de Linux ni de Tauri
crates/platform-linux     Adaptador de Hyprland
crates/platform-windows   Adaptadores contra la API de Windows
scripts                   Utilidades de desarrollo
src-tauri                 Aplicación: ventanas, comandos y arranque
src/app                   Entrada de cada ventana
src/features              Barra de título, barra lateral, área del juego, configuración
src/shared                Llamadas a Rust, componentes base y tema
```

## Requisitos

- Windows 10 u 11.
- Node.js 22.
- Rust estable.

## Comandos

```bash
npm install
npm run tauri dev      # abre la aplicación en modo desarrollo
npm run tauri build    # genera el ejecutable
npm run dev            # solo la interfaz, en el navegador (http://localhost:1420)
npm run typecheck
npm test
npm run format:check
cargo test --workspace
```

En el navegador, `http://localhost:1420/?empty` muestra el inicio sin cuentas y `http://localhost:1420/settings.html` la configuración.

## Prueba sin el juego

`scripts/simulate-clients.sh` abre tres terminales `alacritty` de clase `dofus-sim` que hacen de clientes del juego, y `scripts/simulate-clients.sh stop` las cierra. Con `DOFUSTABS_CLASS_PREFIX=dofus-sim` la aplicación solo acopla esas terminales; con `DOFUSTABS_NO_SHORTCUTS=1` no registra atajos globales.
