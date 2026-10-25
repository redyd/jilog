<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Avatar from "./Avatar.svelte";
  import { fmt, fmtHours, type Flag, type IssueRow } from "./api";

  let { issues, site }: { issues: IssueRow[]; site: string } = $props();

  const FLAGS: Record<Flag, { icon: string; label: string; tip: string }> = {
    overrun: { icon: "▲", label: "Dépassement", tip: "Plus de 2× la médiane d'heures par point" },
    pointsNoTime: { icon: "○", label: "Pas de temps", tip: "Estimé en points, aucun temps logué" },
    timeNoPoints: { icon: "?", label: "Pas estimé", tip: "Du temps logué mais aucun story point" },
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
    <button onclick={() => sortBy(key)}>
      {label}<span class="arrow" class:on={sort.key === key}>{sort.key === key && !sort.desc ? "↑" : "↓"}</span>
    </button>
  </th>
{/snippet}

<section>
  <header>
    <div>
      <h2>Tickets</h2>
      <p>{issues.length} tickets, dont {flaggedCount} à regarder de plus près. Les sous-tâches sont comptées dans leur story.</p>
    </div>
    <div class="tools">
      <label class="check">
        <input type="checkbox" bind:checked={onlyFlagged} /> Seulement les écarts
      </label>
      <input type="search" bind:value={query} placeholder="Rechercher…" aria-label="Rechercher" />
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
              <button class="key" onclick={() => openUrl(`${site}/browse/${i.key}`)} title="Ouvrir dans Jira">{i.key}</button>
              <span class="summary" title={i.summary}>{i.summary}</span>
            </td>
            <td><span class="status" class:done={i.done}>{i.status}</span></td>
            <td>{#if i.assignee}<span class="person"><Avatar person={i.assignee} size={22} />{i.assignee.name}</span>{:else}<span class="muted">Personne</span>{/if}</td>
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
              {#each i.flags as f}
                <span class="flag {f}" title={FLAGS[f].tip}><span aria-hidden="true">{FLAGS[f].icon}</span> {FLAGS[f].label}</span>
              {/each}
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
    gap: 14px;
    align-items: center;
  }
  .check {
    display: flex;
    gap: 6px;
    align-items: center;
    color: var(--ink-2);
    white-space: nowrap;
  }
  input[type="search"] {
    width: 260px;
    padding: 8px 11px;
    border: 1px solid var(--line);
    border-radius: var(--radius-s);
    background: var(--sunken);
  }
  .scroll {
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    text-align: left;
    font-size: 12px;
    font-weight: 500;
    color: var(--muted);
    padding: 8px 10px;
    border-bottom: 1px solid var(--line);
    white-space: nowrap;
  }
  th button {
    border: 0;
    background: none;
    padding: 0;
    color: inherit;
    font-weight: inherit;
  }
  .arrow {
    margin-left: 4px;
    opacity: 0;
  }
  .arrow.on,
  th button:hover .arrow {
    opacity: 1;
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
    padding: 9px 10px;
    border-bottom: 1px solid var(--line);
    vertical-align: middle;
  }
  tbody tr:last-child td {
    border-bottom: 0;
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
    border: 0;
    background: none;
    padding: 0;
    color: var(--hours);
    font-weight: 600;
    margin-right: 8px;
  }
  .key:hover {
    text-decoration: underline;
  }
  .summary {
    display: block;
    color: var(--ink-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .status {
    font-size: 12px;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--sunken);
    color: var(--ink-2);
    white-space: nowrap;
  }
  .status.done {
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
    margin-left: 4px !important;
  }
  .flag {
    display: inline-flex;
    gap: 4px;
    align-items: center;
    font-size: 12px;
    font-weight: 560;
    padding: 2px 8px;
    border-radius: 999px;
    border: 1px solid currentColor;
    white-space: nowrap;
    margin-right: 4px;
  }
  .flag.overrun {
    color: var(--critical);
  }
  .flag.pointsNoTime,
  .flag.timeNoPoints {
    color: var(--warning);
  }
  .empty {
    text-align: center;
    color: var(--muted);
    padding: 28px;
  }
</style>
