# DofusTabs

Ventana maestra para jugar Dofus con varias cuentas en Windows: una sola ventana sin marco, con una barra lateral que muestra una ficha por cuenta y una ventana de configuración aparte.

Hecha con **Rust + Tauri 2** y una interfaz en **Svelte + TypeScript**.

## Estado

La aplicación es solo para Windows. Detecta las ventanas del juego abiertas, muestra una ficha por cuenta, acopla la ventana de la cuenta activa, oculta las demás y cambia de cuenta con un clic o con los atajos globales (F1 anterior, F2 siguiente, F3 principal). Todavía no se ha probado con el juego abierto y la configuración aún no se guarda.

## Estructura

```
crates/core               Dominio: reglas que no dependen de Windows ni de Tauri
crates/platform-windows   Adaptadores contra la API de Windows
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

## Interruptores de desarrollo

Con `DOFUSTABS_CLASS_PREFIX=<prefijo>` la aplicación solo toma las ventanas del juego cuyo ejecutable empieza por ese prefijo; con `DOFUSTABS_NO_SHORTCUTS=1` no registra atajos globales.
