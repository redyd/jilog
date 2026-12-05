<script lang="ts">
  import { onMount } from "svelte";
  import { check, type Update } from "@tauri-apps/plugin-updater";
  import { relaunch } from "@tauri-apps/plugin-process";

  let update = $state<Update | null>(null);
  let dismissed = $state(false);
  let installing = $state(false);
  let progress = $state<number | null>(null);
  let error = $state("");

  onMount(() => {
    const timer = setTimeout(async () => {
      try {
        const found = await check();
        if (found) update = found;
      } catch {
        // Offline, rate-limited, or dev build without a matching release: stay silent.
      }
    }, 2500);
    return () => clearTimeout(timer);
  });

  async function install() {
    if (!update || installing) return;
    installing = true;
    error = "";
    progress = 0;
    let downloaded = 0;
    let total = 0;
    try {
      await update.downloadAndInstall((event) => {
        if (event.event === "Started") {
          total = event.data.contentLength ?? 0;
        } else if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          if (total > 0) progress = Math.min(100, Math.round((downloaded / total) * 100));
        } else if (event.event === "Finished") {
          progress = 100;
        }
      });
      await relaunch();
    } catch (e) {
      error = `Échec de la mise à jour : ${e}`;
      installing = false;
      progress = null;
    }
  }
</script>

{#if update && !dismissed}
  <div class="update-card" role="status">
    <div class="row">
      <div class="info">
        <span class="title">Mise à jour v{update.version}</span>
        {#if error}
          <span class="err">{error}</span>
        {:else if installing}
          <span class="sub">{progress != null ? `Téléchargement… ${progress} %` : "Installation…"}</span>
        {:else}
          <span class="sub">Nouvelle version disponible</span>
        {/if}
      </div>
      {#if !installing}
        <button type="button" class="close" onclick={() => (dismissed = true)} aria-label="Ignorer la mise à jour">
          <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3 3l6 6M9 3l-6 6" /></svg>
        </button>
      {/if}
    </div>

    {#if installing}
      <div class="bar"><span style:width="{progress ?? 0}%"></span></div>
    {:else}
      <button type="button" class="install-btn" onclick={install}>Installer et redémarrer</button>
    {/if}
  </div>
{/if}

<style>
  .update-card {
    display: grid;
    gap: 8px;
    padding: 10px 11px;
    border-radius: var(--radius-m);
    border: 1px solid color-mix(in srgb, var(--hours) 32%, var(--line));
    background: color-mix(in srgb, var(--hours) 8%, var(--surface));
  }
  .row {
    display: flex;
    justify-content: space-between;
    align-items: start;
    gap: 8px;
  }
  .info {
    display: grid;
    gap: 1px;
    min-width: 0;
  }
  .title {
    font-size: 12.5px;
    font-weight: 640;
    color: var(--ink);
  }
  .sub {
    font-size: 11.5px;
    color: var(--ink-2);
  }
  .err {
    font-size: 11.5px;
    color: var(--critical);
  }
  .close {
    flex: none;
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border: 0;
    border-radius: var(--radius-s);
    background: transparent;
    color: var(--muted);
  }
  .close:hover {
    background: var(--sunken);
    color: var(--ink);
  }
  .close svg {
    width: 11px;
    height: 11px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
  }
  .install-btn {
    width: 100%;
    padding: 6px 10px;
    border: 0;
    border-radius: var(--radius-s);
    background: var(--hours);
    color: #fff;
    font-size: 12.5px;
    font-weight: 600;
    transition: filter 120ms;
  }
  .install-btn:hover {
    filter: brightness(1.06);
  }
  .bar {
    height: 5px;
    border-radius: 999px;
    background: var(--hours-soft);
    overflow: hidden;
  }
  .bar span {
    display: block;
    height: 100%;
    background: var(--hours);
    border-radius: 999px;
    transition: width 180ms ease-out;
  }
</style>
