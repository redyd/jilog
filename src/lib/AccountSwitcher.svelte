<script lang="ts">
  import Avatar from "./Avatar.svelte";
  import { formatHost, type AccountMeta } from "./api";

  let {
    accounts,
    activeId,
    disabled = false,
    onSwitch,
    onAdd,
    onRename,
    onRemove,
  }: {
    accounts: AccountMeta[];
    activeId: string | null;
    disabled?: boolean;
    onSwitch: (id: string) => void;
    onAdd: () => void;
    onRename: (id: string, label: string | null) => Promise<void>;
    onRemove: (id: string) => Promise<void>;
  } = $props();

  let open = $state(false);
  let editingId = $state<string | null>(null);
  let editValue = $state("");
  let confirmingId = $state<string | null>(null);
  let busyId = $state<string | null>(null);
  let root: HTMLDivElement;

  const active = $derived(accounts.find((a) => a.id === activeId) ?? accounts[0] ?? null);
  const titleOf = (a: AccountMeta) => a.label || a.displayName || a.email;
  const asPerson = (a: AccountMeta) => ({ accountId: a.id, name: a.displayName || a.email, avatar: a.avatarUrl });

  function toggle() {
    if (disabled) return;
    open = !open;
    if (!open) resetTransient();
  }

  function resetTransient() {
    editingId = null;
    confirmingId = null;
  }

  function pick(id: string) {
    if (id === activeId) {
      open = false;
      return;
    }
    open = false;
    resetTransient();
    onSwitch(id);
  }

  function startEdit(a: AccountMeta, e: MouseEvent) {
    e.stopPropagation();
    confirmingId = null;
    editingId = a.id;
    editValue = a.label ?? "";
  }

  async function saveEdit(id: string) {
    busyId = id;
    try {
      await onRename(id, editValue.trim() || null);
      editingId = null;
    } finally {
      busyId = null;
    }
  }

  function askRemove(id: string, e: MouseEvent) {
    e.stopPropagation();
    editingId = null;
    confirmingId = confirmingId === id ? null : id;
  }

  async function confirmRemove(id: string, e: MouseEvent) {
    e.stopPropagation();
    busyId = id;
    try {
      await onRemove(id);
      confirmingId = null;
      if (accounts.length <= 1) open = false;
    } finally {
      busyId = null;
    }
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape" && open) {
      if (editingId || confirmingId) {
        resetTransient();
      } else {
        open = false;
      }
      e.preventDefault();
    }
  }
</script>

<svelte:window
  onclick={(e) => {
    if (open && !root.contains(e.target as Node)) {
      open = false;
      resetTransient();
    }
  }}
/>

<div class="switcher" bind:this={root} onkeydown={onKey} role="presentation">
  {#if active}
    <button
      type="button"
      class="trigger"
      class:open
      aria-haspopup="menu"
      aria-expanded={open}
      onclick={toggle}
      {disabled}
      title="{titleOf(active)} — {formatHost(active.baseUrl)}"
    >
      <Avatar person={asPerson(active)} size={32} />
      <span class="meta">
        <span class="name">{titleOf(active)}</span>
        <span class="host">{formatHost(active.baseUrl)}</span>
      </span>
      {#if accounts.length > 1}
        <span class="count num" title="{accounts.length} comptes enregistrés">{accounts.length}</span>
      {/if}
      <svg class="chevron" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
    </button>
  {/if}

  {#if open}
    <div class="menu" role="menu" aria-label="Comptes Jira">
      <div class="menu-head">
        <span>Comptes ({accounts.length})</span>
        <span class="vault" title="Tokens stockés dans le trousseau du système">
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <rect x="3.5" y="7" width="9" height="6.5" rx="1.5" />
            <path d="M5.5 7V5a2.5 2.5 0 0 1 5 0v2" />
          </svg>
          Trousseau
        </span>
      </div>

      <ul class="list">
        {#each accounts as a (a.id)}
          {@const isCurrent = a.id === activeId}
          <li class:current={isCurrent}>
            {#if editingId === a.id}
              <form
                class="rename-row"
                onsubmit={(e) => {
                  e.preventDefault();
                  saveEdit(a.id);
                }}
              >
                <!-- svelte-ignore a11y_autofocus -->
                <input
                  bind:value={editValue}
                  placeholder={a.displayName}
                  maxlength="40"
                  aria-label="Nom court du compte"
                  autofocus
                />
                <button type="submit" class="mini primary" disabled={busyId === a.id}>OK</button>
                <button type="button" class="mini" onclick={() => (editingId = null)}>✕</button>
              </form>
            {:else}
              <div class="item">
                <button type="button" class="pick" role="menuitemradio" aria-checked={isCurrent} onclick={() => pick(a.id)}>
                  <Avatar person={asPerson(a)} size={28} />
                  <span class="meta">
                    <span class="name">{titleOf(a)}</span>
                    <span class="host">{formatHost(a.baseUrl)} · {a.email}</span>
                  </span>
                  {#if isCurrent}
                    <svg class="check" viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>
                  {/if}
                </button>
                <div class="row-actions">
                  <button
                    type="button"
                    class="icon-btn"
                    title="Renommer"
                    aria-label="Renommer {titleOf(a)}"
                    onclick={(e) => startEdit(a, e)}
                  >
                    <svg viewBox="0 0 16 16" aria-hidden="true">
                      <path d="M11.3 2.7l2 2L5.5 12.5 3 13l.5-2.5 7.8-7.8Z" />
                    </svg>
                  </button>
                  <button
                    type="button"
                    class="icon-btn danger"
                    title="Supprimer ce compte"
                    aria-label="Supprimer {titleOf(a)}"
                    onclick={(e) => askRemove(a.id, e)}
                  >
                    <svg viewBox="0 0 16 16" aria-hidden="true">
                      <path d="M3 4.5h10M6 4.5V3h4v1.5M5 4.5l.6 8.5h4.8l.6-8.5" />
                    </svg>
                  </button>
                </div>
              </div>

              {#if confirmingId === a.id}
                <div class="confirm-bar" role="alert">
                  <span>Retirer ce compte et son token ?</span>
                  <div class="confirm-btns">
                    <button type="button" class="mini danger-solid" disabled={busyId === a.id} onclick={(e) => confirmRemove(a.id, e)}>
                      Supprimer
                    </button>
                    <button type="button" class="mini" onclick={() => (confirmingId = null)}>Annuler</button>
                  </div>
                </div>
              {/if}
            {/if}
          </li>
        {/each}
      </ul>

      <div class="menu-foot">
        <button
          type="button"
          class="add-btn"
          onclick={() => {
            open = false;
            resetTransient();
            onAdd();
          }}
        >
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.5v9M3.5 8h9" /></svg>
          Ajouter un compte
        </button>
      </div>
    </div>
  {/if}
</div>

<style>
  .switcher {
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
    transition: border-color 120ms, background 120ms, box-shadow 120ms;
  }
  .trigger:hover:not(:disabled) {
    background: var(--sunken);
    border-color: color-mix(in srgb, var(--ink) 18%, var(--line));
  }
  .trigger.open {
    border-color: var(--hours);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--hours) 16%, transparent);
  }
  .trigger.open:focus-visible {
    outline: none;
  }
  .meta {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 1px;
  }
  .name {
    font-size: 13.5px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .host {
    font-size: 11.5px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .count {
    flex: none;
    font-size: 11px;
    font-weight: 620;
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--sunken);
    color: var(--ink-2);
    border: 1px solid var(--line);
  }
  svg {
    flex: none;
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.75;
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
    z-index: 30;
    bottom: calc(100% + 8px);
    left: 0;
    right: 0;
    min-width: 268px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-m);
    box-shadow: var(--shadow-lg);
    overflow: hidden;
    animation: pop-up 140ms cubic-bezier(0.16, 1, 0.3, 1);
  }
  @keyframes pop-up {
    from {
      opacity: 0;
      transform: translateY(5px);
    }
  }
  .menu-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 9px 12px 7px;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--muted);
    border-bottom: 1px solid var(--line);
  }
  .vault {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--good);
    font-weight: 560;
  }
  .vault svg {
    width: 12px;
    height: 12px;
  }
  .list {
    list-style: none;
    margin: 0;
    padding: 5px;
    max-height: 260px;
    overflow-y: auto;
    display: grid;
    gap: 2px;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 4px;
    border-radius: var(--radius-s);
    transition: background 110ms;
  }
  li.current .item {
    background: color-mix(in srgb, var(--hours) 8%, var(--surface));
  }
  .item:hover {
    background: var(--sunken);
  }
  .pick {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 7px 6px 7px 7px;
    border: 0;
    background: transparent;
    text-align: left;
  }
  .check {
    color: var(--hours);
  }
  .row-actions {
    display: flex;
    gap: 2px;
    padding-right: 4px;
    opacity: 0.45;
    transition: opacity 110ms;
  }
  .item:hover .row-actions,
  .item:focus-within .row-actions {
    opacity: 1;
  }
  .icon-btn {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: 0;
    border-radius: var(--radius-s);
    background: transparent;
    color: var(--muted);
  }
  .icon-btn:hover {
    background: var(--surface);
    color: var(--ink);
  }
  .icon-btn.danger:hover {
    color: var(--critical);
    background: var(--critical-soft);
  }
  .icon-btn svg {
    width: 13px;
    height: 13px;
  }

  .rename-row {
    display: flex;
    gap: 5px;
    padding: 5px;
  }
  .rename-row input {
    flex: 1;
    min-width: 0;
    padding: 5px 8px;
    font-size: 13px;
    border: 1px solid var(--hours);
    border-radius: var(--radius-s);
    background: var(--surface);
  }
  .confirm-bar {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 2px 4px 4px;
    padding: 8px 9px;
    border-radius: var(--radius-s);
    background: var(--critical-soft);
    font-size: 12px;
    color: var(--critical);
  }
  .confirm-btns {
    display: flex;
    gap: 6px;
    justify-content: flex-end;
  }
  .mini {
    border: 1px solid var(--line);
    background: var(--surface);
    color: var(--ink);
    border-radius: var(--radius-s);
    padding: 4px 9px;
    font-size: 12px;
    font-weight: 560;
  }
  .mini.primary {
    border-color: var(--hours);
    background: var(--hours);
    color: #fff;
  }
  .mini.danger-solid {
    border-color: var(--critical);
    background: var(--critical);
    color: #fff;
  }

  .menu-foot {
    padding: 5px;
    border-top: 1px solid var(--line);
  }
  .add-btn {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    padding: 8px 10px;
    border: 0;
    border-radius: var(--radius-s);
    background: transparent;
    color: var(--hours);
    font-size: 13px;
    font-weight: 600;
    transition: background 110ms;
  }
  .add-btn:hover {
    background: color-mix(in srgb, var(--hours) 10%, var(--surface));
  }
</style>
