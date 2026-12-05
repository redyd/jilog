<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Avatar from "./Avatar.svelte";
  import { fmt, fmtHours, type Flag, type IssueRow } from "./api";

  let { issues, site }: { issues: IssueRow[]; site: string } = $props();

  const FLAGS: Record<Flag, { label: string; tip: string }> = {
    overrun: { label: "Dépassement", tip: "Plus de 2× la médiane d'heures par point" },
    pointsNoTime: { label: "Pas de temps", tip: "Estimé en points, aucun temps logué" },
    timeNoPoints: { label: "Pas estimé", tip: "Du temps logué mais aucun story point" },
  };

  type Key = "key" | "status" | "points" | "hours" | "hoursPerPoint";
  let query = $state("");
  let onlyFlagged = $state(false);
  let sort = $state<{ key: Key; desc: boolean }>({ key: "hours", desc: true });

  const flaggedCount = $derived(issues.filter((i) => i.flags.length).length);
  const rows = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const list = issues.filter(
      (i) =>
        (!onlyFlagged || i.flags.length) &&
        (!q || `${i.key} ${i.summary} ${i.assignee?.name ?? ""}`.toLowerCase().includes(q)),
    );
    const dir = sort.desc ? -1 : 1;
    return list.sort((a, b) => {
      if (sort.key === "key" || sort.key === "status") {
        return a[sort.key].localeCompare(b[sort.key], "fr", { numeric: true, sensitivity: "base" }) * dir;
      }
      const x = a[sort.key] ?? -Infinity;
      const y = b[sort.key] ?? -Infinity;
      return (x < y ? -1 : x > y ? 1 : 0) * dir;
    });
  });

  function sortBy(key: Key) {
    sort = sort.key === key ? { key, desc: !sort.desc } : { key, desc: key !== "key" && key !== "status" };
  }
  const aria = (key: Key) => (sort.key === key ? (sort.desc ? "descending" : "ascending") : "none");
</script>

{#snippet th(key: Key, label: string, right = false)}
  <th aria-sort={aria(key)} class:r={right}>
    <button type="button" onclick={() => sortBy(key)}>
      <span>{label}</span>
      <svg
        class="sort-icon"
        class:on={sort.key === key}
        class:asc={sort.key === key && !sort.desc}
        viewBox="0 0 12 12"
        aria-hidden="true"
      >
        <path d="M3 4.5l3 3 3-3" />
      </svg>
    </button>
  </th>
{/snippet}

<section>
  <header>
    <div>
      <h2>Tickets</h2>
      <p>
        {issues.length} ticket{issues.length > 1 ? "s" : ""}, dont {flaggedCount} à regarder de plus près. Les sous-tâches sont comptées dans leur story.
      </p>
    </div>
    <div class="tools">
      <button
        type="button"
        class="pill-filter"
        class:on={onlyFlagged}
        aria-pressed={onlyFlagged}
        onclick={() => (onlyFlagged = !onlyFlagged)}
      >
        <span>Écarts</span>
        <span class="pill-count num">{flaggedCount}</span>
      </button>

      <div class="search-wrap">
        <svg class="search-icon" viewBox="0 0 16 16" aria-hidden="true">
          <circle cx="7" cy="7" r="4.5" />
          <path d="M10.5 10.5L14 14" />
        </svg>
        <input type="search" bind:value={query} placeholder="Rechercher un ticket…" aria-label="Rechercher un ticket" />
        {#if query}
          <button type="button" class="clear-btn" onclick={() => (query = "")} aria-label="Effacer la recherche">
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 4.5l7 7M11.5 4.5l-7 7" /></svg>
          </button>
        {/if}
      </div>
    </div>
  </header>

  <div class="scroll">
    <table>
      <thead>
        <tr>
          {@render th("key", "Ticket")}
          {@render th("status", "Statut")}
          <th>Assigné</th>
          {@render th("points", "Points", true)}
          {@render th("hours", "Heures", true)}
          {@render th("hoursPerPoint", "H / point", true)}
          <th>Ont logué</th>
          <th>Signaux</th>
        </tr>
      </thead>
      <tbody>
        {#each rows as i (i.key)}
          <tr>
            <td class="ticket">
              <button type="button" class="key" onclick={() => openUrl(`${site}/browse/${i.key}`)} title="Ouvrir {i.key} dans Jira">
                <span>{i.key}</span>
                <svg class="ext" viewBox="0 0 12 12" aria-hidden="true">
                  <path d="M4.5 2.5h5v5M9.5 2.5L4 8" />
                </svg>
              </button>
              <span class="summary" title={i.summary}>{i.summary}</span>
            </td>
            <td><span class="status" class:done={i.done}>{i.status}</span></td>
            <td>
              {#if i.assignee}
                <span class="person"><Avatar person={i.assignee} size={22} />{i.assignee.name}</span>
              {:else}
                <span class="muted">Personne</span>
              {/if}
            </td>
            <td class="r num">{fmt(i.points)}</td>
            <td class="r num strong">{i.hours ? fmtHours(i.hours) : "—"}</td>
            <td class="r num">{fmt(i.hoursPerPoint)}</td>
            <td>
              <span class="stack" title={i.contributors.map((c) => `${c.person.name} : ${fmtHours(c.hours)}`).join("\n")}>
                {#each i.contributors.slice(0, 4) as c (c.person.accountId)}<Avatar person={c.person} size={22} />{/each}
                {#if i.contributors.length > 4}<span class="more">+{i.contributors.length - 4}</span>{/if}
              </span>
            </td>
            <td>
              <span class="flags">
                {#each i.flags as f}
                  <span class="flag {f}" title={FLAGS[f].tip}>
                    {#if f === "overrun"}
                      <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M6 2.2l4.2 7.3H1.8L6 2.2Z" /></svg>
                    {:else if f === "pointsNoTime"}
                      <svg viewBox="0 0 12 12" aria-hidden="true"><circle cx="6" cy="6" r="3.8" /></svg>
                    {:else}
                      <svg viewBox="0 0 12 12" aria-hidden="true">
                        <path d="M4.6 4.4a1.5 1.5 0 0 1 2.8.7c0 1-1.4 1.2-1.4 2.1" />
                        <circle cx="6" cy="9.4" r="0.6" fill="currentColor" stroke="none" />
                      </svg>
                    {/if}
                    {FLAGS[f].label}
                  </span>
                {/each}
              </span>
            </td>
          </tr>
        {:else}
          <tr><td colspan="8" class="empty">Aucun ticket ne correspond.</td></tr>
        {/each}
      </tbody>
    </table>
  </div>
</section>

<style>
  section {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-l);
    padding: 22px 0 6px;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: end;
    gap: 16px;
    padding: 0 22px 14px;
    flex-wrap: wrap;
  }
  h2 {
    margin: 0;
    font-size: 17px;
    font-weight: 620;
    letter-spacing: -0.01em;
  }
  header p {
    margin: 2px 0 0;
    color: var(--muted);
    font-size: 13px;
  }
  .tools {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .pill-filter {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 6px 10px 6px 12px;
    border: 1px solid var(--line);
    border-radius: 999px;
    background: var(--surface);
    color: var(--ink-2);
    font-size: 13px;
    font-weight: 540;
    transition: background 120ms, border-color 120ms, color 120ms;
  }
  .pill-filter:hover {
    background: var(--sunken);
  }
  .pill-filter.on {
    border-color: color-mix(in srgb, var(--warning) 45%, var(--line));
    background: var(--warning-soft);
    color: var(--warning);
  }
  .pill-count {
    font-size: 11.5px;
    font-weight: 640;
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--sunken);
    color: var(--ink-2);
  }
  .pill-filter.on .pill-count {
    background: color-mix(in srgb, var(--warning) 18%, transparent);
    color: var(--warning);
  }
  .search-wrap {
    position: relative;
    display: flex;
    align-items: center;
  }
  .search-icon {
    position: absolute;
    left: 10px;
    width: 14px;
    height: 14px;
    fill: none;
    stroke: var(--muted);
    stroke-width: 1.8;
    stroke-linecap: round;
    pointer-events: none;
  }
  input[type="search"] {
    width: 240px;
    padding: 7px 30px 7px 32px;
    border: 1px solid var(--line);
    border-radius: var(--radius-s);
    background: var(--sunken);
    transition: border-color 120ms, background 120ms;
  }
  input[type="search"]:focus {
    outline: none;
    border-color: var(--hours);
    background: var(--surface);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--hours) 16%, transparent);
  }
  input[type="search"]::-webkit-search-cancel-button {
    display: none;
  }
  .clear-btn {
    position: absolute;
    right: 6px;
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--muted);
  }
  .clear-btn:hover {
    background: var(--line);
    color: var(--ink);
  }
  .clear-btn svg {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
  }
  .scroll {
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    position: sticky;
    top: 0;
    background: var(--surface);
    text-align: left;
    font-size: 12px;
    font-weight: 540;
    color: var(--muted);
    padding: 9px 10px;
    border-bottom: 1px solid var(--line);
    white-space: nowrap;
  }
  th button {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    border: 0;
    background: none;
    padding: 0;
    color: inherit;
    font-weight: inherit;
  }
  .sort-icon {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
    opacity: 0;
    transition: opacity 120ms, transform 140ms;
  }
  .sort-icon.on,
  th button:hover .sort-icon {
    opacity: 1;
  }
  .sort-icon.asc {
    transform: rotate(180deg);
  }
  th:first-child,
  td:first-child {
    padding-left: 22px;
  }
  th:last-child,
  td:last-child {
    padding-right: 22px;
  }
  td {
    padding: 10px 10px;
    border-bottom: 1px solid var(--line);
    vertical-align: middle;
  }
  tbody tr:last-child td {
    border-bottom: 0;
  }
  tbody tr {
    transition: background 90ms;
  }
  tbody tr:hover {
    background: var(--sunken);
  }
  .r {
    text-align: right;
  }
  .strong {
    font-weight: 600;
  }
  .ticket {
    max-width: 420px;
  }
  .key {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    border: 0;
    background: none;
    padding: 0;
    color: var(--hours);
    font-weight: 620;
    margin-bottom: 1px;
  }
  .key:hover span {
    text-decoration: underline;
    text-underline-offset: 2px;
  }
  .ext {
    width: 11px;
    height: 11px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
    opacity: 0;
    transition: opacity 120ms;
  }
  .key:hover .ext {
    opacity: 0.85;
  }
  .summary {
    display: block;
    color: var(--ink-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .status {
    display: inline-block;
    font-size: 12px;
    font-weight: 520;
    padding: 2px 9px;
    border-radius: 999px;
    background: var(--sunken);
    color: var(--ink-2);
    white-space: nowrap;
  }
  .status.done {
    background: var(--good-soft);
    color: var(--good);
  }
  .person {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    white-space: nowrap;
  }
  .muted {
    color: var(--muted);
  }
  .stack {
    display: inline-flex;
    align-items: center;
  }
  .stack > :global(* + *) {
    margin-left: -6px;
  }
  .more {
    font-size: 11.5px;
    color: var(--muted);
    margin-left: 5px !important;
  }
  .flags {
    display: inline-flex;
    gap: 5px;
    flex-wrap: nowrap;
  }
  .flag {
    display: inline-flex;
    gap: 4px;
    align-items: center;
    font-size: 12px;
    font-weight: 580;
    padding: 3px 9px;
    border-radius: 999px;
    white-space: nowrap;
  }
  .flag svg {
    width: 11px;
    height: 11px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .flag.overrun {
    background: var(--critical-soft);
    color: var(--critical);
  }
  .flag.pointsNoTime,
  .flag.timeNoPoints {
    background: var(--warning-soft);
    color: var(--warning);
  }
  .empty {
    text-align: center;
    color: var(--muted);
    padding: 32px;
  }
</style>
