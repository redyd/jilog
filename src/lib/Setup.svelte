<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api } from "./api";

  let { onConnected }: { onConnected: (site: string) => void } = $props();

  let site = $state("");
  let email = $state("");
  let token = $state("");
  let busy = $state(false);
  let error = $state("");

  async function connect(e: SubmitEvent) {
    e.preventDefault();
    busy = true;
    error = "";
    try {
      await api.saveCredentials(site, email, token);
      onConnected((await api.savedSite()) ?? site);
    } catch (err) {
      error = String(err).replace(/^AUTH: /, "") + (String(err).startsWith("AUTH:") ? ". Vérifie l'e-mail et le token." : "");
    } finally {
      busy = false;
    }
  }
</script>

<main>
  <form onsubmit={connect}>
    <h1>Jilog</h1>
    <p class="lede">Le temps logué face aux story points, sprint par sprint. Connecte ton Jira Cloud pour commencer.</p>

    <label>
      Adresse de ton Jira
      <input bind:value={site} placeholder="mon-equipe.atlassian.net" required autocomplete="url" />
    </label>
    <label>
      E-mail Atlassian
      <input bind:value={email} type="email" required autocomplete="email" />
    </label>
    <label>
      Token d'API
      <input bind:value={token} type="password" required autocomplete="off" />
      <span class="hint">
        À créer sur
        <button type="button" class="link" onclick={() => openUrl("https://id.atlassian.com/manage-profile/security/api-tokens")}>
          id.atlassian.com
        </button>. Il est rangé dans le trousseau de ton système, jamais en clair.
      </span>
    </label>

    {#if error}<p class="error" role="alert">{error}</p>{/if}

    <button class="primary" disabled={busy}>{busy ? "Connexion…" : "Se connecter"}</button>
  </form>
</main>

<style>
  main {
    min-height: 100vh;
    display: grid;
    place-items: center;
    padding: 24px;
  }
  form {
    width: min(420px, 100%);
    display: grid;
    gap: 18px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-l);
    padding: 36px 32px 32px;
  }
  h1 {
    margin: 0;
    font-size: 34px;
    font-weight: 650;
    letter-spacing: -0.03em;
  }
  .lede {
    margin: -8px 0 6px;
    color: var(--ink-2);
  }
  label {
    display: grid;
    gap: 6px;
    font-weight: 550;
  }
  input {
    font-weight: 400;
    padding: 10px 12px;
    border: 1px solid var(--line);
    border-radius: var(--radius-s);
    background: var(--sunken);
  }
  .hint {
    font-weight: 400;
    font-size: 12.5px;
    color: var(--muted);
  }
  .link {
    border: 0;
    padding: 0;
    background: none;
    color: var(--hours);
    text-decoration: underline;
    font-size: inherit;
  }
  .error {
    margin: 0;
    color: var(--critical);
  }
  .primary {
    padding: 11px;
    border: 0;
    border-radius: var(--radius-s);
    background: var(--ink);
    color: var(--surface);
    font-weight: 600;
  }
  .primary:disabled {
    opacity: 0.6;
    cursor: progress;
  }
</style>
