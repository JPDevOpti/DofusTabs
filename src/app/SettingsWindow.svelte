<!-- Ventana de configuración: estado local de las opciones y cierre de la ventana. -->
<script lang="ts">
  import SettingsPanel from "../features/settings/SettingsPanel.svelte";
  import { defaultSettings } from "../features/settings/settings-defaults";
  import { loadSampleAccounts } from "../shared/accounts/sample-accounts";
  import { closeSettings, fitSettings } from "../shared/ipc/settings-window";

  const accounts = loadSampleAccounts(window.location.search);

  let settings = $state(defaultSettings(accounts));
  let frame: HTMLDivElement;

  // Alto de la ventana según el contenido.
  $effect(() => {
    const observer = new ResizeObserver(() => void fitSettings(frame.offsetHeight));
    observer.observe(frame);
    return () => observer.disconnect();
  });
</script>

<div bind:this={frame}>
  <SettingsPanel
    bind:settings
    onreset={() => (settings = defaultSettings(accounts))}
    onclose={closeSettings}
  />
</div>
