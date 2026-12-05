<script lang="ts">
  import { fmt, fmtHours, type Kpi } from "./api";

  let { kpi }: { kpi: Kpi } = $props();

  const completionPct = $derived(kpi.points > 0 ? Math.round((kpi.pointsDone / kpi.points) * 100) : 0);
  const missingPct = $derived(kpi.pointsWithoutTime == null ? null : Math.round(kpi.pointsWithoutTime * 100));
</script>

<section class="kpis" aria-label="Indicateurs clés">
  <div class="hero">
    <span class="hero-value num">
      {kpi.hoursPerPoint == null ? "—" : fmt(kpi.hoursPerPoint)}<small>h</small>
    </span>
    <span class="hero-label">par story point, en moyenne</span>
  </div>

  <div class="stat">
    <span class="value num">{fmtHours(kpi.hours)}</span>
    <span class="label">loguées sur {kpi.issueCount} ticket{kpi.issueCount > 1 ? "s" : ""}</span>
  </div>

  <div class="stat">
    <div class="value-row">
      <span class="value num">{fmt(kpi.pointsDone)} <span class="of">/ {fmt(kpi.points)}</span></span>
      {#if kpi.points > 0}
        <span class="pct num">{completionPct} %</span>
      {/if}
    </div>
    <span class="label">story points terminés</span>
    <span class="meter" role="progressbar" aria-valuenow={completionPct} aria-valuemin={0} aria-valuemax={100}>
      <span style:width="{Math.min(100, completionPct)}%"></span>
    </span>
  </div>

  <div class="stat">
    <span class="value num" class:warn={missingPct != null && missingPct >= 25}>
      {missingPct == null ? "—" : `${missingPct} %`}
    </span>
    <span class="label">des tickets estimés n'ont aucun temps logué</span>
  </div>
</section>

<style>
  .kpis {
    display: grid;
    grid-template-columns: 1.32fr 1fr 1.08fr 1fr;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-l);
    overflow: hidden;
  }
  .kpis > div {
    display: grid;
    align-content: end;
    gap: 3px;
    padding: 22px 24px;
  }
  .kpis > div + div {
    border-left: 1px solid var(--line);
  }
  .hero {
    background: var(--hero-bg);
    color: var(--hero-ink);
  }
  .hero-value {
    font-size: 54px;
    font-weight: 650;
    letter-spacing: -0.035em;
    line-height: 1;
  }
  .hero-value small {
    font-size: 22px;
    font-weight: 520;
    margin-left: 4px;
    letter-spacing: 0;
    color: var(--hero-accent);
  }
  .hero-label {
    margin-top: 3px;
    font-size: 13px;
    color: var(--hero-muted);
  }
  .value-row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
  }
  .value {
    font-size: 28px;
    font-weight: 630;
    letter-spacing: -0.025em;
    line-height: 1.15;
  }
  .value.warn {
    color: var(--warning);
  }
  .of {
    font-size: 17px;
    color: var(--muted);
    font-weight: 500;
  }
  .pct {
    font-size: 12px;
    font-weight: 600;
    color: var(--points);
    background: var(--points-soft);
    padding: 2px 7px;
    border-radius: 999px;
  }
  .label {
    color: var(--ink-2);
    font-size: 13px;
  }
  .meter {
    height: 6px;
    margin-top: 8px;
    border-radius: 999px;
    background: var(--points-soft);
    overflow: hidden;
  }
  .meter span {
    display: block;
    height: 100%;
    background: var(--points);
    border-radius: 999px;
    transition: width 320ms cubic-bezier(0.16, 1, 0.3, 1);
  }
</style>
