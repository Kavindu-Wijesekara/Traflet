<script lang="ts">
  import { shell } from '../lib/shell.svelte';
  import Icon from './Icon.svelte';

  let { onsettings, tab, ontab }: {
    onsettings: () => void;
    tab: 'history' | 'now';
    ontab: (tab: 'history' | 'now') => void;
  } = $props();
  let maximized = $state(false);

  const look = () => shell.isMaximized().then((m) => (maximized = m), () => {});
  look();
</script>

<svelte:window onresize={look} />

<!-- Tauri moves the window from here, and maximizes on a double click. Buttons
     and inputs inside are left out of that. -->
<header data-tauri-drag-region="deep">
  <span class="name">
    <span class="mark"><Icon name="down" size={13} color="var(--down)" /><Icon name="up" size={13} color="var(--up)" /></span>
    Traflet
  </span>
  <nav aria-label="View">
    <button class="btn" aria-pressed={tab === 'history'} onclick={() => ontab('history')}>History</button>
    <button class="btn" aria-pressed={tab === 'now'} onclick={() => ontab('now')}>Now</button>
  </nav>
  <button class="btn square" title="Settings" aria-label="Settings" onclick={onsettings}><Icon name="gear" /></button>
  <span class="rule"></span>
  <button class="btn square" title="Minimize" aria-label="Minimize" onclick={shell.minimize}><Icon name="minimize" /></button>
  <button class="btn square" title={maximized ? 'Restore' : 'Maximize'} aria-label={maximized ? 'Restore' : 'Maximize'} onclick={shell.toggleMaximize}>
    <Icon name={maximized ? 'restore' : 'maximize'} />
  </button>
  <button class="btn square close" title="Close" aria-label="Close" onclick={shell.close}><Icon name="close" /></button>
</header>

<style>
  header { position: sticky; top: 0; z-index: 20; display: flex; flex: none; align-items: center; gap: 4px; height: 40px; padding: 0 6px 0 16px; background: var(--sky); }
  .name { display: flex; align-items: center; gap: 8px; margin-right: auto; font: 700 14px var(--display); }
  .mark { display: flex; }
  nav { display: flex; gap: 2px; margin-right: auto; }
  nav .btn { height: 28px; }
  nav .btn[aria-pressed='true'] { background: var(--surface); font-weight: 600; }
  .btn { height: 30px; }
  .btn.square { width: 34px; }
  .btn:hover { background: color-mix(in srgb, var(--ink) 10%, transparent); }
  .btn.close:hover { background: var(--critical); color: #fff; }
  .rule { width: 1px; height: 16px; margin: 0 4px; background: var(--line-strong); }
</style>
