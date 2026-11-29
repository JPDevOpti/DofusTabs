<!-- Pestaña Ventana: arranque, tamaño inicial, bandeja y aspecto de la barra. -->
<script lang="ts">
  import Segmented from "../../shared/ui/Segmented.svelte";
  import Switch from "../../shared/ui/Switch.svelte";
  import Card from "./Card.svelte";
  import type { WindowOptions } from "./settings-defaults";
  import SettingRow from "./SettingRow.svelte";

  let { options = $bindable() }: { options: WindowOptions } = $props();

  const SIDES = [
    { value: "left", label: "Izquierda" },
    { value: "right", label: "Derecha" },
  ] as const;
</script>

<section aria-label="Ventana">
  <Card>
    <SettingRow title="Iniciar con Windows" description="Abre DofusTabs al encender el equipo">
      <Switch bind:checked={options.startWithWindows} label="Iniciar con Windows" />
    </SettingRow>
    <SettingRow title="Abrir maximizada" description="Ocupa todo el monitor al iniciar">
      <Switch bind:checked={options.openMaximized} label="Abrir maximizada" />
    </SettingRow>
    <SettingRow title="Seguir en la bandeja al cerrar" description="Los atajos siguen activos">
      <Switch bind:checked={options.keepInTray} label="Seguir en la bandeja al cerrar" />
    </SettingRow>
    <SettingRow title="Lado de la barra" variant="segmented">
      <Segmented
        label="Lado de la barra"
        name="sidebar-side"
        options={SIDES}
        bind:value={options.sidebarSide}
      />
    </SettingRow>
    <SettingRow title="Nombres en la barra" description="Muestra el nombre bajo cada icono">
      <Switch bind:checked={options.showNames} label="Nombres en la barra" />
    </SettingRow>
  </Card>
</section>
