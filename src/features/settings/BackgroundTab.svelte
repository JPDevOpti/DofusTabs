<!-- Pestaña Segundo plano: comportamiento de las cuentas que no se están viendo. -->
<script lang="ts">
  import Switch from "../../shared/ui/Switch.svelte";
  import Card from "./Card.svelte";
  import type { BackgroundOptions } from "./settings-defaults";
  import SettingRow from "./SettingRow.svelte";

  let { options = $bindable() }: { options: BackgroundOptions } = $props();
</script>

<section aria-label="Cuentas en segundo plano">
  <Card>
    <SettingRow
      title="Enfocar la cuenta al abrirla"
      description="Cambia a cada cliente nuevo que detecte"
    >
      <Switch bind:checked={options.focusOnOpen} label="Enfocar la cuenta al abrirla" />
    </SettingRow>
    <SettingRow
      title="Modo ahorro"
      description="Baja la prioridad de las cuentas que no estás viendo"
    >
      <Switch bind:checked={options.powerSaving} label="Modo ahorro" />
    </SettingRow>
    <SettingRow title="Silenciar las que no estás viendo" description="Solo suena la cuenta activa">
      <Switch
        bind:checked={options.muteBackground}
        label="Silenciar las cuentas que no estás viendo"
      />
    </SettingRow>
  </Card>
</section>
