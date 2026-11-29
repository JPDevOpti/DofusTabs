<!-- Ventana de novedades: lee el registro de cambios y cierra la ventana. -->
<script lang="ts">
  import source from "../../CHANGELOG.md?raw";
  import ChangelogPanel from "../features/changelog/ChangelogPanel.svelte";
  import { parseChangelog } from "../shared/changelog/changelog";
  import { closeChangelog } from "../shared/ipc/changelog-window";

  const releases = parseChangelog(source);
</script>

<ChangelogPanel {releases} currentVersion={__APP_VERSION__} onclose={closeChangelog} />
