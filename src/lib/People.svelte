<script lang="ts">
  import Avatar from "./Avatar.svelte";
  import { fmt, fmtHours, type PersonStats } from "./api";

  let { people, focus, onFocus }: { people: PersonStats[]; focus: string | null; onFocus: (id: string | null) => void } = $props();

  // From the unfiltered people list, so it stays the team's figure while focusing someone.
  const teamPoints = $derived(people.reduce((n, p) => n + p.points, 0));
  const teamRatio = $derived(teamPoints ? people.reduce((n, p) => n + p.hours, 0) / teamPoints : null);

  const maxHours = $derived(Math.max(1, ...people.map((p) => p.hours)));
  const maxRatio = $derived(Math.max(teamRatio ?? 0, ...people.map((p) => p.hoursPerPoint ?? 0)) * 1.1 || 1);
  const pct = (v: number, max: number) => `${(v / max) * 100}%`;
</script>

<section>
  <header>
    <h2>Par personne</h2>
    <p>Heures loguées par l'auteur du worklog. Points des tickets qui lui sont assignés. Clique sur une personne pour filtrer.</p>
  </header>

  <div class="head" aria-hidden="true">
    <span></span><span>Heures loguées</span><span class="r">Points</span><span>Heures par point</span>
  </div>

  {#each people as p (p.person.accountId)}
    {@const active = focus === p.person.accountId}
    <button
      class="row"
      class:active
      class:dimmed={focus && !active}
      aria-pressed={active}
      onclick={() => onFocus(active ? null : p.person.accountId)}
    >
      <span class="who">
        <Avatar person={p.person} />
        <span>
          <span class="name">{p.person.name}</span>
          <span class="sub">{p.issueCount} ticket{p.issueCount > 1 ? "s" : ""}</span>
        </span>
      </span>

      <span class="bar-cell">
        <span class="track"><span class="bar" style:width={pct(p.hours, maxHours)}></span></span>
        <span class="num value">{fmtHours(p.hours)}</span>
      </span>

      <span class="num value r">{fmt(p.points)}</span>

      <span class="strip-cell">
        {#if p.hoursPerPoint != null}
          <span class="strip">
            {#if teamRatio != null}<span class="team" style:left={pct(teamRatio, maxRatio)}></span>{/if}
            <span class="dot" style:left={pct(p.hoursPerPoint, maxRatio)}></span>
          </span>
          <span class="num value">{fmt(p.hoursPerPoint)} h</span>
        {:else}
          <span class="none">aucun point assigné</span>
        {/if}
      </span>
    </button>
  {/each}

  {#if teamRatio != null}
    <p class="legend"><span class="team-key"></span> moyenne de l'équipe : {fmt(teamRatio)} h par point</p>
  {/if}
</section>

<style>
  section {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-l);
    padding: 22px 22px 16px;
  }
  header {
    margin-bottom: 14px;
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
  .head,
  .row {
    display: grid;
    grid-template-columns: minmax(170px, 1.1fr) minmax(160px, 1.6fr) 64px minmax(170px, 1.3fr);
    gap: 20px;
    align-items: center;
  }
  .head {
    padding: 0 10px 6px;
    font-size: 12px;
    color: var(--muted);
    border-bottom: 1px solid var(--line);
  }
  .r {
    text-align: right;
  }
  .row {
    width: 100%;
    text-align: left;
    background: none;
    border: 0;
    border-radius: var(--radius-m);
    padding: 9px 10px;
    transition: background 120ms, opacity 120ms;
  }
  .row:hover {
    background: var(--sunken);
  }
  .row.active {
    background: color-mix(in srgb, var(--hours) 9%, var(--surface));
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--hours) 30%, transparent);
  }
  .row.active :global(.avatar) {
    box-shadow:
      0 0 0 2px var(--surface),
      0 0 0 4px var(--hours);
  }
  .row.active .name {
    font-weight: 650;
  }
  .row.dimmed {
    opacity: 0.45;
  }
  .who {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .who > span:last-child {
    display: grid;
    min-width: 0;
  }
  .name {
    font-weight: 560;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .sub {
    font-size: 12px;
    color: var(--muted);
  }
  .bar-cell,
  .strip-cell {
    display: grid;
    grid-template-columns: 1fr 58px;
    gap: 10px;
    align-items: center;
  }
  .value {
    font-weight: 560;
    text-align: right;
  }
  .track {
    height: 10px;
    border-radius: 999px;
    background: var(--sunken);
    overflow: hidden;
  }
  .bar {
    display: block;
    height: 100%;
    min-width: 2px;
    background: var(--hours);
    border-radius: 999px;
    transition: width 300ms cubic-bezier(0.16, 1, 0.3, 1);
  }
  .strip {
    position: relative;
    height: 22px;
    background: linear-gradient(var(--line), var(--line)) center / 100% 1px no-repeat;
  }
  .team {
    position: absolute;
    top: 2px;
    bottom: 2px;
    width: 0;
    border-left: 2px dashed var(--muted);
    transition: left 280ms cubic-bezier(0.16, 1, 0.3, 1);
  }
  .dot {
    position: absolute;
    top: 50%;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--points);
    box-shadow: 0 0 0 2px var(--surface);
    transform: translate(-50%, -50%);
    transition: left 280ms cubic-bezier(0.16, 1, 0.3, 1), transform 140ms;
  }
  .row:hover .dot {
    transform: translate(-50%, -50%) scale(1.18);
  }
  .none {
    grid-column: 1 / -1;
    font-size: 12.5px;
    color: var(--muted);
  }
  .legend {
    margin: 10px 10px 0;
    font-size: 12px;
    color: var(--muted);
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .team-key {
    height: 12px;
    border-left: 2px dashed var(--muted);
  }
</style>
