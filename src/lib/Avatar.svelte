<script lang="ts">
  import { initials, type Person } from "./api";
  let { person, size = 28 }: { person: Person; size?: number } = $props();
  let broken = $state(false);
</script>

<span class="avatar" style:width="{size}px" style:height="{size}px" style:font-size="{size * 0.38}px" title={person.name}>
  {#if person.avatar && !broken}
    <img src={person.avatar} alt="" onerror={() => (broken = true)} />
  {:else}
    {initials(person.name)}
  {/if}
</span>

<style>
  .avatar {
    flex: none;
    display: inline-grid;
    place-items: center;
    border-radius: 50%;
    overflow: hidden;
    background: var(--sunken);
    color: var(--ink-2);
    font-weight: 600;
    box-shadow: 0 0 0 2px var(--surface);
  }
  img {
    width: 100%;
    height: 100%;
  }
</style>
