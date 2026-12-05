<script lang="ts">
  import { onMount } from "svelte";
  import Setup from "$lib/Setup.svelte";
  import People from "$lib/People.svelte";
  import Trend from "$lib/Trend.svelte";
  import Issues from "$lib/Issues.svelte";
  import BoardPicker from "$lib/BoardPicker.svelte";
  import KpiStrip from "$lib/KpiStrip.svelte";
  import AccountSwitcher from "$lib/AccountSwitcher.svelte";
  import AccountModal from "$lib/AccountModal.svelte";
  import UpdateBanner from "$lib/UpdateBanner.svelte";
  import {
    api,
    fmtDay,
    isAuthError,
    type AccountMeta,
    type AccountsState,
    type Board,
    type Dashboard,
    type SprintInfo,
  } from "$lib/api";
  import { clearAccountStorage, recallFor, rememberFor } from "$lib/storage";
  import { applyTheme, nextTheme, readTheme, THEME_LABELS, type ThemeMode } from "$lib/theme";

  let accountsState = $state<AccountsState | null>(null);
  let boards = $state<Board[]>([]);
  let boardId = $state<number | null>(null);
  let sprints = $state<SprintInfo[]>([]);
  let selected = $state<number[]>([]);
  let datesOnly = $state(false);
  let focus = $state<string | null>(null);
  let dash = $state<Dashboard | null>(null);
  let loading = $state(false);
  let switching = $state(false);
  let error = $state("");
  let authFailed = $state(false);

  let modalOpen = $state(false);
  let reauthTarget = $state<AccountMeta | null>(null);
  let theme = $state<ThemeMode>("system");
  let toast = $state("");
  let toastTimer: ReturnType<typeof setTimeout> | undefined;

  const activeAccount = $derived(
    accountsState?.accounts.find((a) => a.id === accountsState?.activeId) ?? accountsState?.accounts[0] ?? null,
  );
  const site = $derived(activeAccount?.baseUrl ?? null);

  let accountEpoch = 0;
  let boardEpoch = 0;
  let dashRequest = 0;

  function notify(msg: string) {
    toast = msg;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = ""), 2600);
  }

  function fail(e: unknown) {
    if (isAuthError(e)) {
      authFailed = true;
      error = "Identifiants expirés ou refusés par Jira pour ce compte.";
    } else {
      error = String(e);
    }
  }

  function cycleTheme() {
    theme = nextTheme(theme);
    applyTheme(theme);
  }

  onMount(async () => {
    theme = readTheme();
    try {
      accountsState = await api.listAccounts();
      if (activeAccount) {
        startForAccount(activeAccount);
      }
    } catch (e) {
      accountsState = { activeId: null, accounts: [] };
      error = String(e);
    }
  });

  async function startForAccount(account: AccountMeta) {
    const myEpoch = ++accountEpoch;
    boardEpoch++;
    dashRequest++;
    boards = [];
    boardId = null;
    sprints = [];
    selected = [];
    focus = null;
    dash = null;
    error = "";
    authFailed = false;
    datesOnly = recallFor(account.id, "datesOnly", false);

    try {
      const list = await api.listBoards();
      if (myEpoch !== accountEpoch) return;
      boards = list;
      const saved = recallFor<number | null>(account.id, "board", null);
      await pickBoard(boards.some((b) => b.id === saved) ? saved : (boards[0]?.id ?? null), myEpoch);
    } catch (e) {
      if (myEpoch === accountEpoch) fail(e);
    }
  }

  async function pickBoard(id: number | null, expectedEpoch = accountEpoch) {
    const accountId = activeAccount?.id;
    const myBoardEpoch = ++boardEpoch;
    boardId = id;
    sprints = [];
    selected = [];
    focus = null;
    dash = null;
    error = "";
    if (id == null || !accountId) return;
    rememberFor(accountId, "board", id);
    try {
      const list = await api.listSprints(id);
      if (expectedEpoch !== accountEpoch || myBoardEpoch !== boardEpoch) return;
      sprints = list;
      const saved = recallFor<number[]>(accountId, `sprints:${id}`, []).filter((s) => sprints.some((x) => x.id === s));
      selected = saved.length ? saved : sprints.slice(0, 1).map((s) => s.id);
    } catch (e) {
      if (expectedEpoch === accountEpoch && myBoardEpoch === boardEpoch) fail(e);
    }
  }

  function toggleSprint(id: number) {
    selected = selected.includes(id) ? selected.filter((s) => s !== id) : [...selected, id];
    if (activeAccount && boardId != null) {
      rememberFor(activeAccount.id, `sprints:${boardId}`, selected);
    }
  }

  function toggleDatesOnly() {
    if (activeAccount) {
      rememberFor(activeAccount.id, "datesOnly", datesOnly);
    }
  }

  async function load() {
    const ids = [...selected];
    const mine = ++dashRequest;
    const myEpoch = accountEpoch;
    if (!ids.length) {
      dash = null;
      return;
    }
    loading = true;
    error = "";
    try {
      const d = await api.loadDashboard(ids, datesOnly, focus);
      if (mine === dashRequest && myEpoch === accountEpoch) {
        dash = d;
        authFailed = false;
      }
    } catch (e) {
      if (mine === dashRequest && myEpoch === accountEpoch) fail(e);
    } finally {
      if (mine === dashRequest && myEpoch === accountEpoch) loading = false;
    }
  }

  $effect(() => {
    void [selected, datesOnly, focus];
    if (activeAccount && !authFailed) load();
  });

  async function refresh() {
    await api.refresh();
    await load();
    if (!error) notify("Données rafraîchies");
  }

  async function handleSwitch(id: string) {
    switching = true;
    try {
      accountsState = await api.switchAccount(id);
      if (activeAccount) {
        notify(`Compte actif : ${activeAccount.label || activeAccount.displayName}`);
        await startForAccount(activeAccount);
      }
    } catch (e) {
      fail(e);
    } finally {
      switching = false;
    }
  }

  async function handleRename(id: string, label: string | null) {
    accountsState = await api.renameAccount(id, label);
    notify("Nom du compte mis à jour");
  }

  async function handleRemove(id: string) {
    const wasActive = id === activeAccount?.id;
    accountsState = await api.removeAccount(id);
    clearAccountStorage(id);
    notify("Compte supprimé");
    if (wasActive) {
      if (activeAccount) {
        await startForAccount(activeAccount);
      } else {
        accountEpoch++;
        boards = [];
        sprints = [];
        selected = [];
        dash = null;
      }
    }
  }

  function openAddModal() {
    reauthTarget = null;
    modalOpen = true;
  }

  function openReauthModal() {
    reauthTarget = activeAccount;
    modalOpen = true;
  }

  function handleModalSaved(next: AccountsState, message: string) {
    modalOpen = false;
    reauthTarget = null;
    accountsState = next;
    notify(message);
    if (activeAccount) startForAccount(activeAccount);
  }

  const chosen = $derived(sprints.filter((s) => selected.includes(s.id)).sort((a, b) => (a.start ?? "").localeCompare(b.start ?? "")));
  const title = $derived(chosen.length === 1 ? chosen[0].name : `${chosen.length} sprints`);
  const range = $derived(chosen.length ? `du ${fmtDay(chosen[0].start)} au ${chosen.at(-1)!.end ? fmtDay(chosen.at(-1)!.end) : "aujourd'hui"}` : "");
  const focusName = $derived(dash?.people.find((p) => p.person.accountId === focus)?.person.name);
</script>

{#if accountsState !== null && accountsState.accounts.length === 0}
  <Setup
    onConnected={(next) => {
      accountsState = next;
      if (activeAccount) startForAccount(activeAccount);
    }}
  />
{:else if activeAccount && site}
  <div class="app">
    <aside>
      <div class="brand-bar">
        <div class="brand">
          <span class="logo" aria-hidden="true">
            <svg viewBox="0 0 24 24">
              <rect x="3" y="12" width="5" height="9" rx="1.5" fill="var(--hours)" />
              <rect x="10" y="7" width="5" height="14" rx="1.5" fill="var(--points)" />
              <rect x="17" y="3" width="4" height="18" rx="1.5" fill="currentColor" opacity="0.24" />
            </svg>
          </span>
          <span>Jilog</span>
        </div>

        <button type="button" class="theme-btn" onclick={cycleTheme} title={THEME_LABELS[theme]} aria-label={THEME_LABELS[theme]}>
          {#if theme === "light"}
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <circle cx="8" cy="8" r="3" />
              <path d="M8 1.5v1.6M8 12.9v1.6M1.5 8h1.6M12.9 8h1.6M3.4 3.4l1.1 1.1M11.5 11.5l1.1 1.1M12.6 3.4l-1.1 1.1M4.5 11.5l-1.1 1.1" />
            </svg>
          {:else if theme === "dark"}
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path d="M13 9.8A5.4 5.4 0 0 1 6.2 3a5.5 5.5 0 1 0 6.8 6.8Z" />
            </svg>
          {:else}
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <rect x="2" y="3" width="12" height="8.5" rx="1.5" />
              <path d="M5.5 14h5M8 11.5V14" />
            </svg>
          {/if}
        </button>
      </div>

      <div class="field">
        <span class="field-label">Board</span>
        <BoardPicker {boards} value={boardId} onPick={pickBoard} />
      </div>

      <div class="field grow">
        <div class="field-head">
          <span class="field-label">Sprints</span>
          {#if selected.length > 0}
            <span class="sel-badge num">{selected.length}</span>
          {/if}
        </div>
        <ul class="sprints">
          {#each sprints as s (s.id)}
            <li>
              <label class:on={selected.includes(s.id)}>
                <input type="checkbox" checked={selected.includes(s.id)} onchange={() => toggleSprint(s.id)} />
                <span class="sname">{s.name}</span>
                {#if s.state === "active"}<span class="live"><span class="live-dot" aria-hidden="true"></span>en cours</span>{/if}
                <span class="dates">{fmtDay(s.start)} → {s.state === "active" ? "…" : fmtDay(s.end)}</span>
              </label>
            </li>
          {:else}
            <li class="muted">{boardId ? "Aucun sprint actif ou terminé." : "Choisis un board."}</li>
          {/each}
        </ul>
      </div>

      <label class="switch">
        <input type="checkbox" role="switch" bind:checked={datesOnly} onchange={toggleDatesOnly} />
        <span class="track-switch" aria-hidden="true"></span>
        <span class="switch-text">Temps logué pendant le sprint uniquement</span>
      </label>

      <UpdateBanner />

      <footer>
        <AccountSwitcher
          accounts={accountsState?.accounts ?? []}
          activeId={activeAccount.id}
          disabled={switching}
          onSwitch={handleSwitch}
          onAdd={openAddModal}
          onRename={handleRename}
          onRemove={handleRemove}
        />
      </footer>
    </aside>

    <main>
      {#if authFailed}
        <div class="auth-banner" role="alert">
          <div>
            <strong>Session Jira expirée ou refusée</strong>
            <p>Le token enregistré pour <span>{activeAccount.email}</span> ({activeAccount.baseUrl.replace(/^https?:\/\//, "")}) n'est plus accepté par Jira.</p>
          </div>
          <button type="button" class="primary" onclick={openReauthModal}>Mettre à jour le token</button>
        </div>
      {:else if !selected.length}
        <div class="empty">
          {#if error}
            <h1>Jira n'a pas pu répondre</h1>
            <p class="error" role="alert">{error}</p>
          {:else if !boards.length}
            <h1>Aucun board avec des sprints</h1>
            <p>Ton compte ne voit aucun board Scrum. Vérifie que tes projets utilisent des sprints et que ton compte y a accès.</p>
          {:else}
            <h1>Choisis un ou plusieurs sprints</h1>
            <p>Coche-les dans la liste à gauche : Jilog additionne les worklogs et les story points de tous les tickets.</p>
          {/if}
        </div>
      {:else}
        <div class="top">
          <div>
            <h1>{title}</h1>
            <p class="range">{range}{datesOnly ? " · temps logué dans les dates uniquement" : ""}</p>
          </div>
          <div class="actions">
            {#if focusName}
              <button type="button" class="chip" onclick={() => (focus = null)} aria-label="Retirer le filtre {focusName}">
                <span>Vue de {focusName}</span>
                <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3 3l6 6M9 3l-6 6" /></svg>
              </button>
            {/if}
            <button type="button" class="ghost refresh-btn" onclick={refresh} disabled={loading}>
              <svg class:spin={loading} viewBox="0 0 16 16" aria-hidden="true">
                <path d="M13.5 8a5.5 5.5 0 1 1-1.4-3.7M13.5 2.5v2.8h-2.8" />
              </svg>
              <span>{loading ? "Chargement…" : "Rafraîchir"}</span>
            </button>
          </div>
        </div>

        {#if error}<p class="error" role="alert">{error}</p>{/if}

        {#if dash}
          <div class="content" class:stale={loading}>
            <KpiStrip kpi={dash.kpi} />

            {#if dash.kpi.points === 0 && dash.kpi.issueCount > 0}
              <p class="note">Aucun story point trouvé sur ces tickets : vérifie que le champ « Story point estimate » ou « Story Points » est rempli dans Jira.</p>
            {/if}

            <People people={dash.people} {focus} onFocus={(id) => (focus = id)} />
            {#if dash.sprints.length > 1}<Trend sprints={dash.sprints} />{/if}
            <Issues issues={dash.issues} {site} />
          </div>
        {:else if loading}
          <div class="content" aria-busy="true">
            <div class="skeleton" style:height="122px"></div>
            <div class="skeleton" style:height="250px"></div>
            <div class="skeleton" style:height="340px"></div>
          </div>
        {/if}
      {/if}
    </main>
  </div>

  <AccountModal
    open={modalOpen}
    reauthAccount={reauthTarget}
    onClose={() => {
      modalOpen = false;
      reauthTarget = null;
    }}
    onSaved={handleModalSaved}
  />

  {#if toast}
    <div class="toast" role="status" aria-live="polite">{toast}</div>
  {/if}
{/if}

<style>
  .app {
    display: grid;
    grid-template-columns: 296px 1fr;
    height: 100vh;
  }
  aside {
    display: flex;
    flex-direction: column;
    gap: 18px;
    padding: 20px 16px 16px;
    border-right: 1px solid var(--line);
    background: var(--surface);
    min-height: 0;
  }
  .brand-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 2px;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 9px;
    font-size: 20px;
    font-weight: 680;
    letter-spacing: -0.03em;
  }
  .logo {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: var(--radius-s);
    background: var(--sunken);
    border: 1px solid var(--line);
  }
  .logo svg {
    width: 17px;
    height: 17px;
  }
  .theme-btn {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border: 1px solid var(--line);
    border-radius: var(--radius-s);
    background: var(--surface);
    color: var(--ink-2);
    transition: background 120ms, color 120ms;
  }
  .theme-btn:hover {
    background: var(--sunken);
    color: var(--ink);
  }
  .theme-btn svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .field {
    display: grid;
    gap: 6px;
  }
  .field-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 4px;
  }
  .field-label {
    font-size: 12px;
    font-weight: 560;
    color: var(--muted);
    padding: 0 4px;
  }
  .field-head .field-label {
    padding: 0;
  }
  .sel-badge {
    font-size: 11px;
    font-weight: 640;
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--hours-soft);
    color: var(--hours);
  }
  .grow {
    flex: 1;
    min-height: 0;
    grid-template-rows: auto 1fr;
  }
  .sprints {
    list-style: none;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    min-height: 0;
    display: grid;
    align-content: start;
    gap: 2px;
  }
  .sprints label {
    display: grid;
    grid-template-columns: auto 1fr auto;
    column-gap: 10px;
    align-items: center;
    padding: 8px 8px;
    border-radius: var(--radius-s);
    cursor: pointer;
    transition: background 110ms;
  }
  .sprints label:hover {
    background: var(--sunken);
  }
  .sprints label.on {
    background: color-mix(in srgb, var(--hours) 7%, var(--surface));
  }
  .sprints label.on .sname {
    font-weight: 610;
  }
  .sprints input {
    accent-color: var(--hours);
    margin: 0;
  }
  .sname {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .live {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11px;
    font-weight: 600;
    color: var(--good);
  }
  .live-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--good);
  }
  .dates {
    grid-column: 2 / -1;
    font-size: 12px;
    color: var(--muted);
  }
  .muted {
    color: var(--muted);
    padding: 8px 4px;
  }

  .switch {
    position: relative;
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 2px 4px;
    color: var(--ink-2);
    font-size: 12.5px;
    cursor: pointer;
    user-select: none;
  }
  .switch input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
  }
  .track-switch {
    flex: none;
    width: 34px;
    height: 20px;
    border-radius: 999px;
    background: var(--line);
    position: relative;
    transition: background 150ms;
  }
  .track-switch::after {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--surface);
    transition: transform 150ms cubic-bezier(0.16, 1, 0.3, 1);
  }
  .switch input:checked + .track-switch {
    background: var(--hours);
  }
  .switch input:checked + .track-switch::after {
    transform: translateX(14px);
  }
  .switch input:focus-visible + .track-switch {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
  .switch-text {
    line-height: 1.3;
  }

  footer {
    padding-top: 12px;
    border-top: 1px solid var(--line);
  }

  main {
    overflow-y: auto;
    padding: 28px 36px 48px;
  }
  .top {
    display: flex;
    justify-content: space-between;
    align-items: end;
    gap: 16px;
    margin-bottom: 22px;
  }
  h1 {
    margin: 0;
    font-size: 28px;
    font-weight: 650;
    letter-spacing: -0.028em;
    line-height: 1.15;
  }
  .range {
    margin: 4px 0 0;
    color: var(--muted);
    font-size: 13.5px;
  }
  .actions {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: 0;
    background: var(--hours);
    color: #fff;
    border-radius: 999px;
    padding: 6px 12px;
    font-size: 13px;
    font-weight: 560;
  }
  .chip svg {
    width: 11px;
    height: 11px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
  }
  .ghost {
    border: 1px solid var(--line);
    background: var(--surface);
    border-radius: var(--radius-s);
    padding: 7px 12px;
    white-space: nowrap;
    font-weight: 540;
    transition: background 120ms;
  }
  .ghost:hover:not(:disabled) {
    background: var(--sunken);
  }
  .ghost:disabled {
    cursor: progress;
    color: var(--muted);
  }
  .refresh-btn {
    display: inline-flex;
    align-items: center;
    gap: 7px;
  }
  .refresh-btn svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .spin {
    animation: spin 700ms linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .auth-banner {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 20px;
    padding: 20px 24px;
    border-radius: var(--radius-l);
    border: 1px solid color-mix(in srgb, var(--critical) 32%, var(--line));
    background: var(--critical-soft);
    color: var(--ink);
  }
  .auth-banner strong {
    display: block;
    font-size: 15px;
    color: var(--critical);
  }
  .auth-banner p {
    margin: 4px 0 0;
    font-size: 13.5px;
    color: var(--ink-2);
  }
  .auth-banner .primary {
    flex: none;
    border: 0;
    border-radius: var(--radius-s);
    padding: 9px 15px;
    background: var(--critical);
    color: #fff;
    font-weight: 600;
  }

  .content {
    display: grid;
    gap: 20px;
    transition: opacity 150ms;
  }
  .stale {
    opacity: 0.55;
  }
  .note,
  .error {
    margin: 0 0 4px;
    padding: 10px 14px;
    border-radius: var(--radius-m);
    background: var(--sunken);
    color: var(--ink-2);
    font-size: 13.5px;
  }
  .error {
    background: var(--critical-soft);
    color: var(--critical);
    margin-bottom: 16px;
  }
  .empty {
    max-width: 460px;
    margin: 18vh auto 0;
    text-align: center;
  }
  .empty p {
    color: var(--ink-2);
  }
  .skeleton {
    border-radius: var(--radius-l);
    background: var(--surface);
    border: 1px solid var(--line);
    animation: pulse 1.2s ease-in-out infinite alternate;
  }
  @keyframes pulse {
    to {
      opacity: 0.5;
    }
  }

  .toast {
    position: fixed;
    right: 24px;
    bottom: 22px;
    z-index: 40;
    padding: 9px 14px;
    border-radius: var(--radius-m);
    background: var(--hero-bg);
    color: var(--hero-ink);
    font-size: 13px;
    font-weight: 540;
    box-shadow: var(--shadow-md);
    animation: toast-in 180ms cubic-bezier(0.16, 1, 0.3, 1);
  }
  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
