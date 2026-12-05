<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api, formatAuthError, type AccountMeta, type AccountsState } from "./api";

  let {
    open,
    reauthAccount = null,
    onClose,
    onSaved,
  }: {
    open: boolean;
    reauthAccount?: AccountMeta | null;
    onClose: () => void;
    onSaved: (state: AccountsState, message: string) => void;
  } = $props();

  let dialog: HTMLDialogElement | undefined = $state();
  let site = $state("");
  let email = $state("");
  let token = $state("");
  let label = $state("");
  let showToken = $state(false);
  let busy = $state(false);
  let error = $state("");
  let pressedOutside = false;

  $effect(() => {
    if (!dialog) return;
    if (open && !dialog.open) {
      site = reauthAccount ? reauthAccount.baseUrl.replace(/^https?:\/\//, "") : "";
      email = reauthAccount?.email ?? "";
      label = reauthAccount?.label ?? "";
      token = "";
      showToken = false;
      error = "";
      dialog.showModal();
    } else if (!open && dialog.open) {
      dialog.close();
    }
  });

  function isOutside(e: PointerEvent) {
    if (!dialog) return false;
    const r = dialog.getBoundingClientRect();
    return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
  }

  function handlePointerDown(e: PointerEvent) {
    pressedOutside = isOutside(e);
  }

  function handlePointerUp(e: PointerEvent) {
    if (pressedOutside && isOutside(e) && !busy) {
      dialog?.close();
    }
    pressedOutside = false;
  }

  function handleClose() {
    if (dialog) dialog.returnValue = "";
    onClose();
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    busy = true;
    error = "";
    try {
      const next = await api.addAccount(site, email, token, label.trim() || null);
      const msg = reauthAccount ? "Token mis à jour" : "Compte ajouté";
      token = "";
      onSaved(next, msg);
    } catch (err) {
      error = formatAuthError(err);
    } finally {
      busy = false;
    }
  }
</script>

<dialog
  bind:this={dialog}
  aria-labelledby="account-modal-title"
  onclose={handleClose}
  onpointerdown={handlePointerDown}
  onpointerup={handlePointerUp}
>
  <form onsubmit={submit}>
    <header class="modal-head">
      <div>
        <h1 id="account-modal-title">{reauthAccount ? "Mettre à jour le token" : "Ajouter un compte Jira"}</h1>
        <p class="sub">
          {#if reauthAccount}
            Saisis un nouveau token d'API pour reconnecter <strong>{reauthAccount.email}</strong>.
          {:else}
            Le token est stocké uniquement dans le trousseau de ton système, jamais en clair.
          {/if}
        </p>
      </div>
      <button type="button" class="icon-close" onclick={() => dialog?.close()} disabled={busy} aria-label="Fermer">
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg>
      </button>
    </header>

    <div class="fields">
      <label>
        <span>Adresse de ton Jira</span>
        <!-- svelte-ignore a11y_autofocus -->
        <input
          bind:value={site}
          placeholder="mon-equipe.atlassian.net"
          required
          readonly={Boolean(reauthAccount)}
          autocomplete="url"
          autofocus={!reauthAccount}
        />
      </label>

      <label>
        <span>E-mail Atlassian</span>
        <input
          bind:value={email}
          type="email"
          placeholder="prenom.nom@entreprise.com"
          required
          readonly={Boolean(reauthAccount)}
          autocomplete="email"
        />
      </label>

      <label>
        <span>Token d'API</span>
        <div class="secret-wrap">
          <!-- svelte-ignore a11y_autofocus -->
          <input
            bind:value={token}
            type={showToken ? "text" : "password"}
            required
            autocomplete="off"
            spellcheck="false"
            autofocus={Boolean(reauthAccount)}
          />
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
          </button>
        </span>
      </label>

      <label>
        <span>Nom court <span class="opt">(optionnel)</span></span>
        <input bind:value={label} placeholder="ex. Client A, Perso, Équipe Core…" maxlength="40" />
      </label>
    </div>

    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}

    <div class="actions">
      <button type="button" class="ghost" onclick={() => dialog?.close()} disabled={busy}>Annuler</button>
      <button type="submit" class="primary" disabled={busy}>
        {busy ? "Vérification…" : reauthAccount ? "Mettre à jour" : "Ajouter et activer"}
      </button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    padding: 0;
    border: 1px solid var(--line);
    border-radius: var(--radius-l);
    background: var(--surface);
    color: var(--ink);
    width: min(450px, calc(100vw - 32px));
    box-shadow: var(--shadow-lg);
    overflow: hidden;
  }
  dialog:modal {
    overscroll-behavior: contain;
  }
  dialog::backdrop {
    background: rgb(10 12 18 / 0.48);
    backdrop-filter: blur(3px);
    overflow: hidden;
    overscroll-behavior: contain;
  }
  dialog[open] {
    animation: modal-in 160ms cubic-bezier(0.16, 1, 0.3, 1);
  }
  @keyframes modal-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.985);
    }
  }
  form {
    display: grid;
    gap: 18px;
    padding: 24px 24px 22px;
  }
  .modal-head {
    display: flex;
    justify-content: space-between;
    align-items: start;
    gap: 12px;
  }
  h1 {
    margin: 0;
    font-size: 19px;
    font-weight: 650;
    letter-spacing: -0.02em;
    line-height: 1.25;
  }
  .sub {
    margin: 4px 0 0;
    font-size: 13px;
    color: var(--ink-2);
  }
  .icon-close {
    flex: none;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border: 0;
    border-radius: var(--radius-s);
    background: transparent;
    color: var(--muted);
    transition: background 120ms, color 120ms;
  }
  .icon-close:hover {
    background: var(--sunken);
    color: var(--ink);
  }
  .icon-close svg,
  .toggle-vis svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.75;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .fields {
    display: grid;
    gap: 14px;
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
  input[readonly] {
    opacity: 0.72;
    cursor: not-allowed;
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
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    padding-top: 4px;
  }
  .ghost {
    border: 1px solid var(--line);
    background: var(--surface);
    border-radius: var(--radius-s);
    padding: 8px 14px;
    font-weight: 540;
    transition: background 120ms;
  }
  .ghost:hover {
    background: var(--sunken);
  }
  .primary {
    border: 0;
    border-radius: var(--radius-s);
    padding: 8px 16px;
    background: var(--hours);
    color: #fff;
    font-weight: 600;
    transition: filter 120ms;
  }
  .primary:hover:not(:disabled) {
    filter: brightness(1.06);
  }
  .primary:disabled,
  .ghost:disabled {
    opacity: 0.6;
    cursor: progress;
  }
</style>
