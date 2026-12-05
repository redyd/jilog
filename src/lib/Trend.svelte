<script lang="ts">
  import { fmt, type SprintStats } from "./api";

  let { sprints }: { sprints: SprintStats[] } = $props();

  const charts = $derived([
    { title: "Heures loguées", unit: " h", color: "var(--hours)", get: (s: SprintStats) => s.hours },
    { title: "Story points terminés", unit: "", color: "var(--points)", get: (s: SprintStats) => s.pointsDone, total: (s: SprintStats) => s.points },
    { title: "Heures par point", unit: " h", color: "var(--ink-2)", get: (s: SprintStats) => s.hoursPerPoint ?? 0 },
  ]);
</script>

<section>
  <header>
    <h2>D'un sprint à l'autre</h2>
    <p>Pour les points, la partie claire est ce qui était engagé mais pas terminé.</p>
  </header>
  <div class="grid">
    {#each charts as c}
      {@const max = Math.max(1e-9, ...sprints.map((s) => c.total?.(s) ?? c.get(s)))}
      <figure>
        <figcaption>{c.title}</figcaption>
        <div class="plot" style:--n={sprints.length}>
          {#each sprints as s (s.id)}
            {@const v = c.get(s)}
            {@const t = c.total?.(s)}
            <div class="col" title="{s.name} : {fmt(v)}{c.unit}{t != null ? ` sur ${fmt(t)} engagés` : ''}">
              <span class="label num">{fmt(v)}</span>
              <div class="stack">
                {#if t != null}<span class="bar ghost" style:height="{(t / max) * 100}%" style:background={c.color}></span>{/if}
                <span class="bar" style:height="{(v / max) * 100}%" style:background={c.color}></span>
              </div>
              <span class="name">{s.name}</span>
            </div>
          {/each}
        </div>
      </figure>
    {/each}
  </div>
</section>

<style>
  section {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-l);
    padding: 22px;
  }
  h2 {
    margin: 0;
    font-size: 17px;
    font-weight: 620;
    letter-spacing: -0.01em;
  }
  header p {
    margin: 2px 0 16px;
    color: var(--muted);
    font-size: 13px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 28px;
  }
  figure {
    margin: 0;
    min-width: 0;
  }
  figcaption {
    font-size: 13px;
    font-weight: 560;
    color: var(--ink-2);
    margin-bottom: 8px;
  }
  .plot {
    display: grid;
    grid-template-columns: repeat(var(--n), minmax(0, 1fr));
    gap: 6px;
    border-bottom: 1px solid var(--line);
  }
  .col {
    display: grid;
    grid-template-rows: auto 120px;
    justify-items: center;
    min-width: 0;
    position: relative;
    padding-top: 4px;
    border-radius: var(--radius-s) var(--radius-s) 0 0;
    transition: background 120ms;
  }
  .col:hover {
    background: var(--sunken);
  }
  .label {
    font-size: 12px;
    font-weight: 560;
    margin-bottom: 4px;
  }
  .stack {
    position: relative;
    width: min(100%, 34px);
    height: 120px;
  }
  .bar {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    border-radius: 5px 5px 0 0;
    min-height: 2px;
    transition: height 300ms cubic-bezier(0.16, 1, 0.3, 1);
  }
  .ghost {
    opacity: 0.25;
  }
  .name {
    position: absolute;
    top: 100%;
    margin-top: 6px;
    max-width: 100%;
    font-size: 11.5px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  figure {
    padding-bottom: 24px;
  }
</style>
