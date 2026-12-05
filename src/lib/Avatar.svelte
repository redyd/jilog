<script lang="ts">
  import { initials, type Person } from "./api";

  let { person, size = 28 }: { person: Person; size?: number } = $props();

  let brokenUrl = $state<string | null>(null);
  const showImage = $derived(Boolean(person.avatar) && brokenUrl !== person.avatar);

  // Subtle deterministic hue for initials fallback so people/accounts remain easy to distinguish.
  const hue = $derived.by(() => {
    let h = 0;
    for (let i = 0; i < person.name.length; i++) {
      h = (h * 31 + person.name.charCodeAt(i)) % 360;
    }
    return h;
  });
</script>

<span
  class="avatar"
  class:fallback={!showImage}
  style:width="{size}px"
  style:height="{size}px"
  style:font-size="{Math.round(size * 0.38)}px"
  style:--h={hue}
  title={person.name}
>
  {#if showImage && person.avatar}
    <img src={person.avatar} alt="" onerror={() => (brokenUrl = person.avatar)} />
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
    font-weight: 620;
    box-shadow: 0 0 0 2px var(--surface);
  }
  .avatar.fallback {
    background: color-mix(in srgb, hsl(var(--h) 58% 52%) 15%, var(--sunken));
    color: color-mix(in srgb, hsl(var(--h) 55% 42%) 75%, var(--ink));
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
