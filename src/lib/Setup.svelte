<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api, formatAuthError, type AccountsState } from "./api";

  let { onConnected }: { onConnected: (state: AccountsState) => void } = $props();

  let site = $state("");
  let email = $state("");
  let token = $state("");
  let label = $state("");
  let showToken = $state(false);
  let busy = $state(false);
  let error = $state("");

  async function connect(e: SubmitEvent) {
    e.preventDefault();
    busy = true;
    error = "";
    try {
      const next = await api.addAccount(site, email, token, label.trim() || null);
      token = "";
      onConnected(next);
    } catch (err) {
      error = formatAuthError(err);
    } finally {
      busy = false;
    }
  }
</script>

<main>
  <form onsubmit={connect}>
    <div class="brand-row">
      <span class="logo" aria-hidden="true">
        <svg viewBox="0 0 24 24">
          <rect x="3" y="12" width="5" height="9" rx="1.5" fill="var(--hours)" />
          <rect x="10" y="7" width="5" height="14" rx="1.5" fill="var(--points)" />
          <rect x="17" y="3" width="4" height="18" rx="1.5" fill="currentColor" opacity="0.22" />
        </svg>
      </span>
      <h1>Jilog</h1>
    </div>
    <p class="lede">Le temps logué face aux story points, sprint par sprint. Connecte ton Jira Cloud pour commencer.</p>

    <label>
      <span>Adresse de ton Jira</span>
      <input bind:value={site} placeholder="mon-equipe.atlassian.net" required autocomplete="url" />
    </label>
    <label>
      <span>E-mail Atlassian</span>
      <input bind:value={email} type="email" placeholder="prenom.nom@entreprise.com" required autocomplete="email" />
    </label>
    <label>
      <span>Token d'API</span>
      <div class="secret-wrap">
        <input bind:value={token} type={showToken ? "text" : "password"} required autocomplete="off" spellcheck="false" />
        <button
          type="button"
          class="toggle-vis"
          onclick={() => (showToken = !showToken)}
          aria-label={showToken ? "Masquer le token" : "Afficher le token"}
        >
          {#if showToken}
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path d="M2 2l12 12M6.7 6.7a2 2 0 0 0 2.6 2.6M4.2 4.8C2.8 5.7 1.8 7 1.5 8c.8 2.4 3.4 4.2 6.5 4.2 1.1 0 2.1-.2 3-.6M9.9 4.1c2 .6 3.7 2 4.6 3.9-.4 1-.9 1.8-1.7 2.5" />
            </svg>
          {:else}
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path d="M1.5 8C2.4 5.5 5 3.8 8 3.8S13.6 5.5 14.5 8c-.9 2.5-3.5 4.2-6.5 4.2S2.4 10.5 1.5 8Z" />
              <circle cx="8" cy="8" r="2" />
            </svg>
          {/if}
        </button>
      </div>
      <span class="hint">
        À créer sur
        <button type="button" class="link" onclick={() => openUrl("https://id.atlassian.com/manage-profile/security/api-tokens")}>
          id.atlassian.com
        </button>. Il est rangé dans le trousseau de ton système, jamais en clair.
      </span>
    </label>
    <label>
      <span>Nom court <span class="opt">(optionnel)</span></span>
      <input bind:value={label} placeholder="ex. Équipe Produit, Client A…" maxlength="40" />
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
    width: min(430px, 100%);
    display: grid;
    gap: 16px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-l);
    padding: 32px 30px 28px;
  }
  .brand-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .logo {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: var(--radius-s);
    background: var(--sunken);
    border: 1px solid var(--line);
  }
  .logo svg {
    width: 20px;
    height: 20px;
  }
  h1 {
    margin: 0;
    font-size: 30px;
    font-weight: 660;
    letter-spacing: -0.03em;
  }
  .lede {
    margin: -6px 0 4px;
    color: var(--ink-2);
    font-size: 13.5px;
  }
  label {
    display: grid;
    gap: 5px;
    font-size: 13px;
    font-weight: 560;
  }
  .opt {
    font-weight: 400;
    color: var(--muted);
  }
  input {
    width: 100%;
    font-size: 14px;
    font-weight: 400;
    padding: 9px 11px;
    border: 1px solid var(--line);
    border-radius: var(--radius-s);
    background: var(--sunken);
    transition: border-color 120ms, background 120ms;
  }
  input:focus {
    outline: none;
    border-color: var(--hours);
    background: var(--surface);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--hours) 16%, transparent);
  }
  .secret-wrap {
    position: relative;
    display: flex;
    align-items: center;
  }
  .secret-wrap input {
    padding-right: 38px;
  }
  .toggle-vis {
    position: absolute;
    right: 6px;
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: var(--radius-s);
    background: transparent;
    color: var(--muted);
  }
  .toggle-vis:hover {
    color: var(--ink);
    background: var(--surface);
  }
  .toggle-vis svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.75;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .hint {
    font-weight: 400;
    font-size: 12px;
    color: var(--muted);
  }
  .link {
    border: 0;
    padding: 0;
    background: none;
    color: var(--hours);
    text-decoration: underline;
    text-underline-offset: 2px;
    font-size: inherit;
  }
  .error {
    margin: 0;
    padding: 9px 12px;
    border-radius: var(--radius-s);
    background: var(--critical-soft);
    color: var(--critical);
    font-size: 13px;
  }
  .primary {
    margin-top: 2px;
    padding: 10px 14px;
    border: 0;
    border-radius: var(--radius-s);
    background: var(--hours);
    color: #fff;
    font-weight: 600;
    transition: filter 120ms;
  }
  .primary:hover:not(:disabled) {
    filter: brightness(1.06);
  }
  .primary:disabled {
    opacity: 0.6;
    cursor: progress;
  }
</style>
