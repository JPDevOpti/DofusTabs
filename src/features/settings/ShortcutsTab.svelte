<!-- Pestaña Atajos: combinación de cada acción global. -->
<script lang="ts">
  import { SHORTCUT_ACTIONS, type ShortcutActionId } from "../../shared/shortcuts/actions";
  import Card from "./Card.svelte";
  import type { Settings } from "./settings-defaults";
  import SettingRow from "./SettingRow.svelte";
  import ShortcutButton from "./ShortcutButton.svelte";

  let { shortcuts = $bindable() }: { shortcuts: Settings["shortcuts"] } = $props();

  let capturing = $state<ShortcutActionId | null>(null);

  function setCapturing(id: ShortcutActionId, on: boolean) {
    if (on) {
      capturing = id;
    } else if (capturing === id) {
      capturing = null;
    }
  }
</script>

<section aria-label="Atajos">
  <Card>
    {#each SHORTCUT_ACTIONS as action (action.id)}
      <SettingRow
        title={action.label}
        description={capturing === action.id ? "Esc para cancelar" : undefined}
        variant="shortcut"
      >
        <ShortcutButton
          bind:value={shortcuts[action.id]}
          bind:capturing={() => capturing === action.id, (on) => setCapturing(action.id, on)}
          name={`de ${action.label.charAt(0).toLowerCase()}${action.label.slice(1)}`}
        />
      </SettingRow>
    {/each}
  </Card>
  <p>Haz clic en un atajo para cambiarlo. Funcionan con el foco dentro del juego.</p>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  p {
    margin: 0;
    font-size: var(--text-12);
    line-height: 1.5;
    color: var(--color-text-muted);
  }
</style>
