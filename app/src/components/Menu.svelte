<script lang="ts" generics="T extends string | null">
  import { tick } from 'svelte';
  import Icon from './Icon.svelte';

  let { label, value, options, onpick }: {
    label: string;
    value: T;
    options: { value: T; label: string }[];
    onpick: (value: T) => void;
  } = $props();

  let open = $state(false);
  // Opens toward the left unless that would run off the window.
  let rightward = $state(false);
  let list: HTMLUListElement | undefined = $state();
  let root: HTMLDivElement;
  let trigger: HTMLButtonElement;
  const current = $derived(options.find((o) => o.value === value)?.label ?? '');
  const items = () => [...root.querySelectorAll<HTMLButtonElement>('[role=option]')];

  async function show() {
    open = true;
    rightward = false;
    await tick();
    if (list && list.getBoundingClientRect().left < 8) rightward = true;
    (items().find((i) => i.ariaSelected === 'true') ?? items()[0])?.focus();
  }
  function close() {
    open = false;
    trigger.focus();
  }
  function keys(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      // Only the menu: Escape also clears the chosen app.
      e.stopPropagation();
      close();
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      const all = items();
      const at = all.indexOf(document.activeElement as HTMLButtonElement);
      all[(at + (e.key === 'ArrowDown' ? 1 : -1) + all.length) % all.length]?.focus();
    }
  }
</script>

<svelte:window onpointerdown={(e) => { if (open && !root.contains(e.target as Node)) open = false; }} />

<div class="menu" bind:this={root} onfocusout={(e) => { if (e.relatedTarget && !root.contains(e.relatedTarget as Node)) open = false; }}>
  <button bind:this={trigger} class="btn trigger" aria-haspopup="listbox" aria-expanded={open} aria-label={`${label}: ${current}`} title={label} onclick={() => (open ? (open = false) : show())}>
    <span>{current}</span><i aria-hidden="true"><Icon name="right" size={13} /></i>
  </button>
  {#if open}
    <ul bind:this={list} class={{ rightward }} role="listbox" aria-label={label} tabindex="-1" onkeydown={keys}>
      {#each options as o (o.value)}
        <li role="presentation">
          <button role="option" aria-selected={o.value === value} onclick={() => { onpick(o.value); close(); }}>
            <span>{o.label}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .menu { position: relative; }
  .trigger { max-width: 190px; }
  .trigger span, [role='option'] span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  i { display: flex; flex: none; color: var(--ink-2); transform: rotate(90deg); }
  .trigger[aria-expanded='true'] { background: var(--picked); }
  .trigger[aria-expanded='true'] i { transform: rotate(-90deg); }
  ul { position: absolute; top: calc(100% + 6px); right: 0; z-index: 20; min-width: max(100%, 180px); max-width: 260px; max-height: 280px; overflow-y: auto; margin: 0; padding: 6px; border-radius: 13px; background: var(--raised); box-shadow: var(--lift); list-style: none; }
  ul.rightward { right: auto; left: 0; }
  [role='option'] { display: flex; width: 100%; padding: 8px 12px; border-radius: 9px; text-align: left; font-weight: 500; }
  [role='option']:hover, [role='option']:focus-visible { background: var(--hover); outline-offset: -2px; }
  [role='option'][aria-selected='true'] { background: var(--picked); font-weight: 600; }
</style>
