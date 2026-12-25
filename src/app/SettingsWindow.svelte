<!-- Ventana de configuración: estado local de las opciones y cierre de la ventana. -->
<script lang="ts">
  import SettingsPanel from "../features/settings/SettingsPanel.svelte";
  import { defaultSettings } from "../features/settings/settings-defaults";
  import type { Account } from "../shared/accounts/account";
  import { loadSampleAccounts } from "../shared/accounts/sample-accounts";
  import { fetchAccounts } from "../shared/ipc/accounts";
  import { isTauri } from "../shared/ipc/runtime";
  import { closeSettings, fitSettings } from "../shared/ipc/settings-window";

  let accounts: Account[] = isTauri() ? [] : loadSampleAccounts(window.location.search);

  let settings = $state(defaultSettings(accounts));
  let frame: HTMLDivElement;

  // Cuentas abiertas dentro de Tauri
  async function refresh() {
    const state = await fetchAccounts();
    if (!state) return;
    accounts = state.accounts;
    const known = new Map(settings.accounts.map((account) => [account.id, account]));
    const fresh = defaultSettings(accounts);
    settings.accounts = fresh.accounts.map((account) => {
      const kept = known.get(account.id);
      return kept ? { ...account, inCycle: kept.inCycle, shortcut: kept.shortcut } : account;
    });
    settings.primaryId = fresh.primaryId;
  }

  void refresh();

  // Alto de la ventana según el contenido.
  $effect(() => {
    const observer = new ResizeObserver(() => void fitSettings(frame.offsetHeight));
    observer.observe(frame);
    return () => observer.disconnect();
  });
</script>

<svelte:window onfocus={refresh} />

<div bind:this={frame}>
  <SettingsPanel
    bind:settings
    onreset={() => (settings = defaultSettings(accounts))}
    onclose={closeSettings}
  />
</div>
