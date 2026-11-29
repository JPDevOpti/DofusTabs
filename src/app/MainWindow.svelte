<!-- Ventana principal: barra de título, barra lateral y área de juego. -->
<script lang="ts">
  import GameHost from "../features/game-host/GameHost.svelte";
  import Sidebar from "../features/sidebar/Sidebar.svelte";
  import Titlebar from "../features/titlebar/Titlebar.svelte";
  import {
    accountStore,
    moveAccount,
    selectAccount,
  } from "../shared/accounts/account-store.svelte";
  import { sendGameArea } from "../shared/ipc/accounts";
  import { openChangelog } from "../shared/ipc/changelog-window";
  import { openSettings } from "../shared/ipc/settings-window";
</script>

<div class="window">
  <Titlebar />
  <div class="body">
    <Sidebar
      accounts={accountStore.accounts}
      activeId={accountStore.activeId}
      onselect={selectAccount}
      onmove={moveAccount}
      onopensettings={openSettings}
      onopenchangelog={openChangelog}
    />
    <GameHost
      accounts={accountStore.accounts}
      activeId={accountStore.activeId}
      onarea={sendGameArea}
    />
  </div>
</div>

<style>
  .window {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow: hidden;
  }

  .body {
    display: flex;
    flex: 1 1 0;
    min-height: 0;
  }
</style>
