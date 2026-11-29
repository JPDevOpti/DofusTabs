# Cambios de DofusTabs

## 1.1.0 - En desarrollo

Reescritura completa de la app. Comparada con la 1.0, las cuentas dejan de ser ventanas sueltas con un overlay encima y pasan a vivir dentro de una sola ventana.

### Nuevo

- Ventana maestra sin marco: la cuenta activa queda acoplada dentro de DofusTabs.
- Barra lateral con una casilla por cada cuenta abierta y el icono de su clase.
- Versión para Linux (Hyprland), además de Windows.
- Compatibilidad con Dofus Retro, además de Dofus 3.
- Atajo para volver a la cuenta principal: F3.
- Las cuentas nuevas aparecen solas al abrir el juego, sin botón de refrescar.
- Opciones para las cuentas que no estás viendo: modo ahorro y silenciarlas.
- Ventana de novedades al pulsar la versión en la barra lateral.

### Cambios

- Atajos por defecto: F1 para la cuenta anterior y F2 para la siguiente, en lugar de Alt + Shift + Tab y Alt + Tab.
- El orden de las cuentas se cambia arrastrando en la barra lateral, o con Alt + flecha arriba y abajo.
- La configuración se abre en una ventana aparte con pestañas: Atajos, Cuentas, Ventana y Segundo plano.
- Ya no hace falta instalar .NET 8: la app está escrita en Rust y Tauri.

### Eliminado

- Overlay flotante y su modo compacto: lo reemplaza la barra lateral.
- Botón de refrescar la lista de ventanas.

## 1.0.0 - Diciembre de 2025

Primera versión estable, solo para Windows 10 y 11 y con .NET 8.

### Incluía

- Detección de las ventanas de Dofus abiertas, con el nombre y la clase de cada personaje.
- Atajos globales para la ventana siguiente y la anterior (Alt + Tab y Alt + Shift + Tab) y un atajo propio por personaje.
- Overlay flotante siempre visible, con modo completo y modo compacto.
- Orden de los personajes arrastrando, y opción de excluirlos de la rotación.
- Icono en la bandeja del sistema.
- Configuración guardada automáticamente.
