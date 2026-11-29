<!-- Pantalla de inicio sin cuentas: estado, indicaciones y atajos por defecto. -->
<script lang="ts">
  import { SHORTCUT_ACTIONS } from "../../shared/shortcuts/actions";
  import { formatShortcut } from "../../shared/shortcuts/shortcut";
  import Keycap from "../../shared/ui/Keycap.svelte";
</script>

<div class="start">
  <div class="intro">
    <div class="status">
      <span class="dot" aria-hidden="true"></span>
      <span class="status-label">Buscando ventanas del juego</span>
    </div>
    <h1>Abre un cliente de Dofus</h1>
    <p>
      Cada ventana del juego que abras se acopla aquí y aparece en la barra de la izquierda. No hay
      nada que configurar para empezar.
    </p>
  </div>

  <div class="shortcuts">
    {#each SHORTCUT_ACTIONS as action (action.id)}
      {#if action.defaultShortcut}
        <div class="row">
          <span>{action.label}</span>
          <span class="keys">
            {#each formatShortcut(action.defaultShortcut) as key (key)}
              <Keycap label={key} />
            {/each}
          </span>
        </div>
      {/if}
    {/each}
  </div>
</div>

<style>
  .start {
    display: flex;
    flex-direction: column;
    gap: 32px;
    width: 100%;
    max-width: 440px;
  }

  .intro {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .status {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .dot {
    display: block;
    width: 8px;
    height: 8px;
    border-radius: 4px;
    background: var(--color-accent);
  }

  .status-label {
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: 500;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--color-text-muted);
  }

  h1 {
    margin: 0;
    font-size: var(--text-28);
    font-weight: 600;
    letter-spacing: -0.015em;
    line-height: 1.2;
    text-wrap: balance;
  }

  p {
    margin: 0;
    font-size: var(--text-14);
    line-height: 1.55;
    color: var(--color-text-muted);
    text-wrap: pretty;
  }

  /* Atajos por defecto */
  .shortcuts {
    display: flex;
    flex-direction: column;
    border-top: 1px solid var(--color-line-08);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 48px;
    border-bottom: 1px solid var(--color-line-08);
    font-size: var(--text-14);
    color: var(--color-text-muted);
  }

  .keys {
    display: flex;
    gap: 4px;
  }
</style>
