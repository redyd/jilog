<script lang="ts">
  import { onMount } from "svelte";
  import Setup from "$lib/Setup.svelte";
  import People from "$lib/People.svelte";
  import Trend from "$lib/Trend.svelte";
  import Issues from "$lib/Issues.svelte";
  import BoardPicker from "$lib/BoardPicker.svelte";
  import { api, fmt, fmtDay, fmtHours, isAuthError, type Board, type Dashboard, type SprintInfo } from "$lib/api";

  // Per-machine convenience only: the app works fine if storage is empty or blocked.
  const remember = (k: string, v: unknown) => {
    try {
      localStorage.setItem(k, JSON.stringify(v));
    } catch {}
  };
  const recall = <T,>(k: string, fallback: T): T => {
    try {
      return JSON.parse(localStorage.getItem(k) ?? "") ?? fallback;
    } catch {
      return fallback;
    }
  };

  let site = $state<string | null | undefined>(undefined);
  let boards = $state<Board[]>([]);
  let boardId = $state<number | null>(null);
  let sprints = $state<SprintInfo[]>([]);
  let selected = $state<number[]>([]);
  let datesOnly = $state(recall("datesOnly", false));
  let focus = $state<string | null>(null);
  let dash = $state<Dashboard | null>(null);
  let loading = $state(false);
  let error = $state("");

  function fail(e: unknown) {
    if (isAuthError(e)) site = null;
    else error = String(e);
  }

  onMount(async () => {
    site = await api.savedSite();
    if (site) start();
  });

  async function start() {
    try {
      boards = await api.listBoards();
      const saved = recall<number | null>("board", null);
      await pickBoard(boards.some((b) => b.id === saved) ? saved : (boards[0]?.id ?? null));
    } catch (e) {
      fail(e);
    }
  }

  async function pickBoard(id: number | null) {
    boardId = id;
    sprints = [];
    selected = [];
    dash = null;
    error = "";
    if (id == null) return;
    remember("board", id);
    try {
      sprints = await api.listSprints(id);
      const saved = recall<number[]>(`sprints:${id}`, []).filter((s) => sprints.some((x) => x.id === s));
      selected = saved.length ? saved : sprints.slice(0, 1).map((s) => s.id);
    } catch (e) {
      fail(e);
    }
  }

  function toggleSprint(id: number) {
    selected = selected.includes(id) ? selected.filter((s) => s !== id) : [...selected, id];
    remember(`sprints:${boardId}`, selected);
  }

  let request = 0;
  async function load() {
    const ids = [...selected];
    const mine = ++request;
    if (!ids.length) {
      dash = null;
      return;
    }
    loading = true;
    error = "";
    try {
      const d = await api.loadDashboard(ids, datesOnly, focus);
      if (mine === request) dash = d;
    } catch (e) {
      if (mine === request) fail(e);
    } finally {
      if (mine === request) loading = false;
    }
  }

  $effect(() => {
    // Re-runs whenever the selection, the date toggle or the focused person changes.
    void [selected, datesOnly, focus];
    if (site) load();
  });

  async function refresh() {
    await api.refresh();
    load();
  }

  async function signOut() {
    await api.forgetCredentials();
    site = null;
    boards = [];
    dash = null;
  }

  const chosen = $derived(sprints.filter((s) => selected.includes(s.id)).sort((a, b) => (a.start ?? "").localeCompare(b.start ?? "")));
  const title = $derived(chosen.length === 1 ? chosen[0].name : `${chosen.length} sprints`);
  const range = $derived(chosen.length ? `du ${fmtDay(chosen[0].start)} au ${chosen.at(-1)!.end ? fmtDay(chosen.at(-1)!.end) : "aujourd'hui"}` : "");
  const focusName = $derived(dash?.people.find((p) => p.person.accountId === focus)?.person.name);
</script>

{#if site === null}
  <Setup
    onConnected={(s) => {
      site = s;
      start();
    }}
  />
{:else if site}
  <div class="app">
    <aside>
      <div class="brand">Jilog</div>

      <div class="field">
        <span>Board</span>
        <BoardPicker {boards} value={boardId} onPick={pickBoard} />
      </div>

      <div class="field grow">
        <span>Sprints</span>
        <ul class="sprints">
          {#each sprints as s (s.id)}
            <li>
              <label class:on={selected.includes(s.id)}>
                <input type="checkbox" checked={selected.includes(s.id)} onchange={() => toggleSprint(s.id)} />
                <span class="sname">{s.name}</span>
                {#if s.state === "active"}<span class="live">en cours</span>{/if}
                <span class="dates">{fmtDay(s.start)} → {s.state === "active" ? "…" : fmtDay(s.end)}</span>
              </label>
            </li>
          {:else}
            <li class="muted">{boardId ? "Aucun sprint actif ou terminé." : "Choisis un board."}</li>
          {/each}
        </ul>
      </div>

      <label class="switch">
        <input type="checkbox" role="switch" bind:checked={datesOnly} onchange={() => remember("datesOnly", datesOnly)} />
        <span>Seulement le temps logué pendant les dates du sprint</span>
      </label>

      <footer>
        <span class="site" title={site}>{site.replace(/^https?:\/\//, "")}</span>
        <button class="ghost" onclick={signOut}>Changer de compte</button>
      </footer>
    </aside>

    <main>
      {#if !selected.length}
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
            <p class="range">{range}{datesOnly ? ", temps logué dans les dates uniquement" : ""}</p>
          </div>
          <div class="actions">
            {#if focusName}
              <button class="chip" onclick={() => (focus = null)} aria-label="Retirer le filtre {focusName}">Vue de {focusName} <span aria-hidden="true">✕</span></button>
            {/if}
            <button class="ghost" onclick={refresh} disabled={loading}>{loading ? "Chargement…" : "Rafraîchir"}</button>
          </div>
        </div>

        {#if error}<p class="error" role="alert">{error}</p>{/if}

        {#if dash}
          {@const k = dash.kpi}
          <div class="content" class:stale={loading}>
            <section class="kpis">
              <div class="hero">
                <span class="hero-value num">{k.hoursPerPoint == null ? "—" : fmt(k.hoursPerPoint)}<small>h</small></span>
                <span class="hero-label">par story point, en moyenne</span>
              </div>
              <div class="stat">
                <span class="value num">{fmtHours(k.hours)}</span>
                <span class="label">loguées sur {k.issueCount} tickets</span>
              </div>
              <div class="stat">
                <span class="value num">{fmt(k.pointsDone)} <span class="of">/ {fmt(k.points)}</span></span>
                <span class="label">story points terminés</span>
                <span class="meter"><span style:width="{k.points ? (k.pointsDone / k.points) * 100 : 0}%"></span></span>
              </div>
              <div class="stat">
                <span class="value num">{k.pointsWithoutTime == null ? "—" : `${Math.round(k.pointsWithoutTime * 100)} %`}</span>
                <span class="label">des tickets estimés n'ont aucun temps logué</span>
              </div>
            </section>

            {#if k.points === 0 && k.issueCount > 0}
              <p class="note">Aucun story point trouvé sur ces tickets : vérifie que le champ « Story point estimate » ou « Story Points » est rempli dans Jira.</p>
            {/if}

            <People people={dash.people} {focus} onFocus={(id) => (focus = id)} />
            {#if dash.sprints.length > 1}<Trend sprints={dash.sprints} />{/if}
            <Issues issues={dash.issues} {site} />
          </div>
        {:else if loading}
          <div class="content" aria-busy="true">
            <div class="skeleton" style:height="128px"></div>
            <div class="skeleton" style:height="260px"></div>
            <div class="skeleton" style:height="360px"></div>
          </div>
        {/if}
      {/if}
    </main>
  </div>
{/if}

<style>
  .app {
    display: grid;
    grid-template-columns: 290px 1fr;
    height: 100vh;
  }
  aside {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 22px 18px 16px;
    border-right: 1px solid var(--line);
    background: var(--surface);
    min-height: 0;
  }
  .brand {
    font-size: 22px;
    font-weight: 680;
    letter-spacing: -0.035em;
    padding: 0 4px;
  }
  .field {
    display: grid;
    gap: 6px;
  }
  .field > span {
    font-size: 12px;
    color: var(--muted);
    padding: 0 4px;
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
  }
  .sprints label {
    display: grid;
    grid-template-columns: auto 1fr auto;
    column-gap: 10px;
    align-items: center;
    padding: 8px 6px;
    border-radius: var(--radius-s);
    cursor: pointer;
  }
  .sprints label:hover {
    background: var(--sunken);
  }
  .sprints label.on .sname {
    font-weight: 600;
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
    font-size: 11px;
    font-weight: 600;
    color: var(--good);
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
    display: flex;
    gap: 10px;
    align-items: start;
    color: var(--ink-2);
    font-size: 13px;
    cursor: pointer;
  }
  .switch input {
    accent-color: var(--hours);
    margin-top: 3px;
  }
  footer {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    padding-top: 14px;
    border-top: 1px solid var(--line);
    font-size: 12px;
  }
  .site {
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ghost {
    border: 1px solid var(--line);
    background: var(--surface);
    border-radius: var(--radius-s);
    padding: 6px 12px;
    white-space: nowrap;
  }
  .ghost:hover {
    background: var(--sunken);
  }
  .ghost:disabled {
    cursor: progress;
    color: var(--muted);
  }

  main {
    overflow-y: auto;
    padding: 30px 36px 48px;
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
    font-size: 30px;
    font-weight: 650;
    letter-spacing: -0.03em;
    line-height: 1.15;
  }
  .range {
    margin: 4px 0 0;
    color: var(--muted);
  }
  .actions {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .chip {
    border: 0;
    background: var(--hours);
    color: #fff;
    border-radius: 999px;
    padding: 6px 12px;
    font-weight: 560;
  }
  .content {
    display: grid;
    gap: 20px;
    transition: opacity 150ms;
  }
  .stale {
    opacity: 0.55;
  }
  .kpis {
    display: grid;
    grid-template-columns: 1.3fr 1fr 1fr 1fr;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-l);
  }
  .kpis > div {
    display: grid;
    align-content: end;
    gap: 2px;
    padding: 22px 24px;
  }
  .kpis > div + div {
    border-left: 1px solid var(--line);
  }
  .hero {
    background: var(--ink);
    color: var(--surface);
    border-radius: calc(var(--radius-l) - 1px) 0 0 calc(var(--radius-l) - 1px);
  }
  .hero-value {
    font-size: 56px;
    font-weight: 640;
    letter-spacing: -0.04em;
    line-height: 1;
  }
  .hero-value small {
    font-size: 24px;
    font-weight: 500;
    margin-left: 4px;
    letter-spacing: 0;
  }
  .hero-label {
    opacity: 0.7;
  }
  .value {
    font-size: 28px;
    font-weight: 620;
    letter-spacing: -0.025em;
  }
  .of {
    font-size: 18px;
    color: var(--muted);
    font-weight: 500;
  }
  .label {
    color: var(--ink-2);
    font-size: 13px;
  }
  .meter {
    height: 6px;
    margin-top: 8px;
    border-radius: 3px;
    background: var(--hours-soft);
    overflow: hidden;
  }
  .meter span {
    display: block;
    height: 100%;
    background: var(--points);
  }
  .note,
  .error {
    margin: 0 0 4px;
    padding: 10px 14px;
    border-radius: var(--radius-m);
    background: var(--sunken);
    color: var(--ink-2);
  }
  .error {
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
</style>
