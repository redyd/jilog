<script lang="ts">
  import type { Board } from "./api";

  let { boards, value, onPick }: { boards: Board[]; value: number | null; onPick: (id: number) => void } = $props();

  let open = $state(false);
  let query = $state("");
  let active = $state(0);
  let root: HTMLDivElement;

  const current = $derived(boards.find((b) => b.id === value));
  const shown = $derived(
    boards.filter((b) => `${b.name} ${b.project ?? ""}`.toLowerCase().includes(query.trim().toLowerCase())),
  );

  function toggle() {
    open = !open;
    query = "";
    active = Math.max(0, shown.findIndex((b) => b.id === value));
  }
  function pick(b: Board) {
    open = false;
    if (b.id !== value) onPick(b.id);
  }
  function onKey(e: KeyboardEvent) {
    if (!open) {
      if (e.key === "ArrowDown" || e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        toggle();
      }
      return;
    }
    if (e.key === "Escape") open = false;
    else if (e.key === "ArrowDown") active = Math.min(shown.length - 1, active + 1);
    else if (e.key === "ArrowUp") active = Math.max(0, active - 1);
    else if (e.key === "Enter" && shown[active]) pick(shown[active]);
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onclick={(e) => open && !root.contains(e.target as Node) && (open = false)} />

<div class="picker" bind:this={root} onkeydown={onKey} role="presentation">
  <button class="trigger" class:open aria-haspopup="listbox" aria-expanded={open} onclick={toggle}>
    {#if current}
      <span class="badge">{current.project ?? "#"}</span>
      <span class="label">{current.name}</span>
    {:else}
      <span class="label placeholder">Choisir un board</span>
    {/if}
    <svg class="chevron" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
  </button>

  {#if open}
    <div class="menu">
      {#if boards.length > 6}
        <!-- svelte-ignore a11y_autofocus -->
        <input class="search" bind:value={query} oninput={() => (active = 0)} placeholder="Rechercher un board…" autofocus />
      {/if}
      <ul role="listbox" aria-label="Boards">
        {#each shown as b, i (b.id)}
          <li
            role="option"
            aria-selected={b.id === value}
            class:active={i === active}
            onclick={() => pick(b)}
            onkeydown={() => {}}
            onmouseenter={() => (active = i)}
          >
            <span class="badge">{b.project ?? "#"}</span>
            <span class="label">{b.name}</span>
            {#if b.id === value}
              <svg class="check" viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>
            {/if}
          </li>
        {:else}
          <li class="none">Aucun board ne correspond.</li>
        {/each}
      </ul>
    </div>
  {/if}
</div>

<style>
  .picker {
    position: relative;
  }
  .trigger {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px 8px 8px;
    border: 1px solid var(--line);
    border-radius: var(--radius-m);
    background: var(--surface);
    text-align: left;
    transition: border-color 120ms, box-shadow 120ms;
  }
  .trigger.open:focus-visible {
    outline: none;
  }
  .trigger:hover {
    border-color: color-mix(in srgb, var(--ink) 20%, var(--line));
  }
  .trigger.open {
    border-color: var(--hours);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--hours) 18%, transparent);
  }
  .badge {
    flex: none;
    min-width: 46px;
    padding: 3px 6px;
    border-radius: var(--radius-s);
    background: color-mix(in srgb, var(--hours) 12%, var(--surface));
    color: var(--hours);
    font-size: 11.5px;
    font-weight: 650;
    text-align: center;
    letter-spacing: 0.02em;
  }
  .label {
    flex: 1;
    min-width: 0;
    font-weight: 560;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .placeholder {
    color: var(--muted);
    font-weight: 400;
  }
  svg {
    flex: none;
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .chevron {
    color: var(--muted);
    transition: transform 150ms;
  }
  .open .chevron {
    transform: rotate(180deg);
  }
  .menu {
    position: absolute;
    z-index: 10;
    top: calc(100% + 6px);
    left: 0;
    right: 0;
    padding: 5px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-m);
    box-shadow:
      0 1px 2px rgb(0 0 0 / 0.06),
      0 12px 32px -8px rgb(0 0 0 / 0.22);
    animation: drop 120ms ease-out;
  }
  @keyframes drop {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
  }
  .search {
    width: 100%;
    margin-bottom: 4px;
    padding: 7px 9px;
    border: 0;
    border-bottom: 1px solid var(--line);
    background: none;
    outline: none;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 280px;
    overflow-y: auto;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 8px 7px 5px;
    border-radius: var(--radius-s);
    cursor: pointer;
  }
  li.active {
    background: var(--sunken);
  }
  .check {
    color: var(--hours);
  }
  .none {
    color: var(--muted);
    cursor: default;
    padding: 8px;
  }
</style>
