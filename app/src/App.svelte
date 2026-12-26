<script lang="ts">
  import AppDetails from './components/AppDetails.svelte';
  import AppIcon from './components/AppIcon.svelte';
  import AppList from './components/AppList.svelte';
  import Calendar from './components/Calendar.svelte';
  import HistoryChart from './components/HistoryChart.svelte';
  import HistoryTable from './components/HistoryTable.svelte';
  import Icon from './components/Icon.svelte';
  import LivePanel from './components/LivePanel.svelte';
  import Menu from './components/Menu.svelte';
  import NowView from './components/NowView.svelte';
  import PlanMeter from './components/PlanMeter.svelte';
  import SettingsDialog from './components/SettingsDialog.svelte';
  import TitleBar from './components/TitleBar.svelte';
  import { api } from './lib/api';
  import { addDays, dayRange, hourSpan, iso, longDay, mediumDay, resolve, shortDay, type Range } from './lib/dates';
  import { bytes, parts } from './lib/format';
  import { shell, view } from './lib/shell.svelte';
  import { merge } from './lib/livelog';
  import { ticker } from './lib/ticker';
  import type { AppTotal, Details, Filter, History, Live, NetworkTotal, Plan, Report, Tick, Traffic } from './lib/types';
  import { peak, topApp } from './lib/words';

  const PRESETS = [
    ['today', 'Today'],
    ['yesterday', 'Yesterday'],
    ['week', '7 days'],
    ['month', '30 days'],
  ] as const;

  let today = $state(iso(new Date()));
  let range = $state<Range>({ kind: 'today' });
  let selected = $state<string | null>(null);
  // Null is every network.
  let network = $state<string | null>(null);
  let traffic = $state<Traffic>('all');
  let tab = $state<'history' | 'now'>('history');
  // The hour whose apps are listed, on a single day.
  let hour = $state<number | null>(null);
  let hourApps = $state<AppTotal[]>([]);
  let log = $state.raw<Tick[]>([]);
  let networks = $state<NetworkTotal[]>([]);
  let details = $state<Details | null>(null);
  let report = $state<Report | null>(null);
  let history = $state<History | null>(null);
  let live = $state<Live | null>(null);
  let plans = $state<Plan[]>([]);
  let failure = $state('');
  let loading = $state(false);
  let asTable = $state(false);
  let picking = $state(false);
  let editing = $state(false);
  let toast = $state('');

  const span = $derived(resolve(range, today));
  const single = $derived(span.from === span.to);
  // One app's history, or everything.
  const scope = $derived.by(() => {
    if (!report) return null;
    if (!selected || history?.name !== selected) {
      return { days: report.days, hours: report.hours, rx: report.rx, tx: report.tx };
    }
    const sum = (key: 'rx' | 'tx') => history!.days.reduce((n, d) => n + d[key], 0);
    return { days: history.days, hours: history.hours, rx: sum('rx'), tx: sum('tx') };
  });
  const when = $derived(
    range.kind === 'today' ? 'today'
    : range.kind === 'yesterday' ? 'yesterday'
    : range.kind === 'day' ? `on ${longDay(range.day)}`
    : `from ${shortDay(span.from)} to today`,
  );
  const where = $derived(
    (network ? `, ${network}` : '') + (traffic === 'all' ? '' : traffic === 'local' ? ', local only' : ', internet only'),
  );
  const filter = $derived<Filter>({ network, traffic });
  const remark = $derived(
    !report || !scope ? '' : [selected ? '' : topApp(report), peak(scope.days, scope.hours)].filter(Boolean).join(' '),
  );
  const selectedIcon = $derived(report?.apps.find((a) => a.name === selected)?.icon ?? null);
  const hourShown = $derived(single ? hour : null);

  // Only the newest answer counts when several are on their way.
  let asked = 0;
  async function load(from: string, to: string, name: string | null, on: Filter, at: number | null) {
    const ticket = ++asked;
    try {
      const [r, h, d, n, a] = await Promise.all([
        api.getReport(from, to, on),
        name ? api.getAppHistory(name, from, to, on) : null,
        name ? api.getAppDetails(name, from, to, on) : null,
        api.getNetworks(from, to),
        at === null ? [] : api.getHourApps(from, at, on),
      ]);
      if (ticket !== asked) return;
      report = r;
      history = h;
      details = d;
      networks = n;
      hourApps = a;
      failure = r.collector === 'error' ? (r.error ?? 'Unknown error') : '';
    } catch (e) {
      if (ticket === asked) failure = String(e);
    } finally {
      if (ticket === asked) loading = false;
    }
  }
  const reload = () => load(span.from, span.to, selected, filter, hourShown);
  const loadPlan = () => api.getPlans().then((p) => (plans = p), () => (plans = []));

  $effect(() => {
    loading = true;
    reload();
  });

  // Another period or filter starts without an hour picked.
  $effect(() => {
    void [span.from, span.to];
    hour = null;
  });

  let following = false;
  async function getTicks() {
    if (following) return;
    following = true;
    try {
      const more = await api.getTicks(log.at(-1)?.at_ms ?? 0);
      log = merge(log, more);
    } catch {
      // Tried again on the next beat.
    } finally {
      following = false;
    }
  }
  const getLive = () => {
    getTicks();
    return api.getLive().then((l) => (live = l), () => (live = null));
  };
  const beat = ticker(shell.shown, {
    shown: (visible) => (view.shown = visible),
    second: getLive,
    five: () => {
      today = iso(new Date());
      reload();
      loadPlan();
    },
  });

  $effect(() => {
    loadPlan();
    getLive();
    const timer = setInterval(beat, 1000);
    return () => clearInterval(timer);
  });

  let toastTimer: ReturnType<typeof setTimeout>;
  async function save() {
    try {
      toast = `Saved to ${await api.exportCsv(span.from, span.to, filter)}`;
    } catch (e) {
      toast = `Could not save the file: ${e}`;
    }
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = ''), 6000);
  }

  function step(by: number) {
    range = dayRange(addDays(span.from, by), today);
  }
</script>

<svelte:window
  onkeydown={(e) => { if (e.key === 'Escape' && !picking && !editing) selected = null; }}
  onfocus={() => beat(true)}
/>
<svelte:document onvisibilitychange={() => beat()} />

<div class="window">
  <TitleBar onsettings={() => (editing = true)} {tab} ontab={(t) => (tab = t)} />
  <!-- The title bar stays usable while the settings are open. -->
  <div class="content" inert={editing}>
  {#if tab === 'now'}
    <NowView {live} {log} collector={report?.collector ?? null} onapp={(name) => { selected = name; hour = null; tab = 'history'; }} />
  {:else}
  <LivePanel {live} collector={report?.collector ?? null} />

  {#if failure}
    <div class="empty" role="alert">
      <h2>The usage history could not be read</h2>
      <p class="quiet">{failure}</p>
      <p class="quiet">Traflet tries again every few seconds.</p>
    </div>
  {:else if report?.collector === 'never_ran'}
    <div class="empty">
      <h2>Your usage will show up here</h2>
      <p class="quiet">Totals for each app, by hour and by day, from the moment recording starts.</p>
    </div>
  {:else if report && scope}
    <main>
      <div class="left">
        <nav aria-label="Period">
          <div class="presets">
            {#each PRESETS as [kind, label]}
              <button class="btn" aria-pressed={range.kind === kind} onclick={() => (range = { kind })}>{label}</button>
            {/each}
            <div class="pick">
              <button class="btn" aria-pressed={range.kind === 'day'} aria-expanded={picking} onclick={() => (picking = !picking)}>
                <Icon name="calendar" />{range.kind === 'day' ? shortDay(range.day) : 'Pick a day'}
              </button>
              {#if picking}
                <Calendar day={span.to} {today} {filter} onclose={() => (picking = false)} onpick={(d) => { range = dayRange(d, today); picking = false; }} />
              {/if}
            </div>
          </div>
          <div class="filters">
          <Menu
            label="Traffic"
            value={traffic}
            options={[
              { value: 'all', label: 'All traffic' },
              { value: 'internet', label: 'Internet' },
              { value: 'local', label: 'Local' },
            ]}
            onpick={(t) => (traffic = t as Traffic)}
          />
          {#if networks.length || network}
            <Menu
              label="Network"
              value={network}
              options={[
                { value: null, label: 'All networks' },
                ...networks.map((n) => ({ value: n.label, label: n.label })),
                ...(network && !networks.some((n) => n.label === network) ? [{ value: network, label: network }] : []),
              ]}
              onpick={(n) => (network = n)}
            />
          {/if}
          <button class="btn square" title="Save this period as CSV" aria-label="Save this period as CSV" onclick={save}><Icon name="save" /></button>
          </div>
        </nav>

        <div class={['summary', { loading }]}>
          <div class="headline">
            <p class="total"><span>{parts(scope.rx + scope.tx)[0]}</span> {parts(scope.rx + scope.tx)[1]} <small>{when}{where}</small></p>
            <div class="remark">
              {#if selected}
                <button class="scope" title="Show all apps" onclick={() => (selected = null)}>
                  <AppIcon name={selected} icon={selectedIcon} size={18} /><span>{selected}</span><Icon name="close" size={13} />
                </button>
              {/if}
              <p class="quiet">{remark}</p>
            </div>
          </div>
          <dl>
            <div><dt><Icon name="down" color="var(--down)" />Downloaded</dt><dd>{bytes(scope.rx)}</dd></div>
            <div><dt><Icon name="up" color="var(--up)" />Uploaded</dt><dd>{bytes(scope.tx)}</dd></div>
          </dl>
        </div>

        <div class="tools">
          {#if single}
            <button class="btn square" aria-label="Previous day" title="Previous day" onclick={() => step(-1)}><Icon name="left" /></button>
            <span class="quiet">{mediumDay(span.from)}, by hour</span>
            <button class="btn square" aria-label="Next day" title="Next day" disabled={span.from >= today} onclick={() => step(1)}><Icon name="right" /></button>
          {:else}
            <span class="quiet">By day. Click a day to see its hours.</span>
          {/if}
          <button class="btn square table" aria-pressed={asTable} aria-label="Show as table" title="Show as table" onclick={() => (asTable = !asTable)}><Icon name="table" /></button>
        </div>

        <div class={['history', { loading }]}>
          {#if scope.rx + scope.tx === 0}
            <div class="empty"><p class="quiet">{selected ? `${selected} did not use the network` : 'Nothing was recorded'} {when}{where}.</p></div>
          {:else if single && !scope.hours.length}
            <div class="empty"><p class="quiet">Only the total was kept for this day, not the hours.</p></div>
          {:else if asTable}
            <HistoryTable days={scope.days} hours={scope.hours} />
          {:else}
            <HistoryChart days={scope.days} hours={scope.hours} {today} onday={(d) => (range = dayRange(d, today))} hour={hourShown} onhour={(h) => { hour = h; selected = null; }} />
          {/if}
        </div>

        <PlanMeter {plans} {network} {today} onedit={() => (editing = true)} />
      </div>
      {#if selected}
        <AppDetails
          name={selected}
          icon={selectedIcon}
          details={history?.name === selected ? details : null}
          onclose={() => (selected = null)}
          onrenamed={(name) => { selected = name; reload(); }}
          onchanged={reload}
        />
      {:else}
        <AppList
          apps={hourShown === null ? report.apps : hourApps}
          {selected}
          onselect={(name) => (selected = name)}
          hourLabel={hourShown === null ? null : hourSpan(hourShown)}
          onhourclose={() => (hour = null)}
        />
      {/if}
    </main>
  {/if}
  {/if}
  </div>
</div>

{#if editing}
  <SettingsDialog onclose={() => (editing = false)} onsaved={() => { editing = false; network = null; loadPlan(); reload(); }} />
{/if}
<div class={['toast', { show: toast }]} role="status">{toast}</div>

<style>
  .window { display: flex; flex-direction: column; height: 100%; }
  .content { display: flex; flex: 1; flex-direction: column; min-height: 0; }
  main { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) minmax(320px, 37%); }
  .left { display: flex; flex-direction: column; min-height: 0; padding: 12px 24px 16px; }
  nav, .presets, .tools { display: flex; align-items: center; }
  nav { flex-wrap: wrap; gap: 6px; margin-left: -8px; }
  .presets { margin-right: auto; }
  .filters { display: flex; align-items: center; gap: 6px; }
  .presets { gap: 2px; }
  .pick { position: relative; }
  .loading { opacity: 0.6; transition: opacity 150ms 120ms; }

  .summary { display: flex; justify-content: space-between; align-items: flex-end; gap: 24px; margin-top: 12px; }
  .headline { min-width: 0; }
  .total { font: 600 20px/1.1 var(--display); }
  .total span { font-size: 48px; font-weight: 800; letter-spacing: -0.035em; }
  .total small { font: 400 15px var(--text); color: var(--ink-2); margin-left: 4px; }
  .remark { display: flex; align-items: center; gap: 10px; min-height: 30px; margin-top: 4px; }
  .scope { display: flex; flex: 0 1 auto; align-items: center; gap: 7px; min-width: 90px; height: 30px; padding: 0 9px 0 6px; border-radius: 9px; background: var(--picked); font-weight: 600; }
  .scope span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  dl { display: flex; gap: 24px; margin: 0 0 2px; }
  dt { display: flex; align-items: center; gap: 4px; font-size: 13px; color: var(--ink-2); white-space: nowrap; }
  dd { margin: 0; font: 700 19px var(--display); white-space: nowrap; }

  .tools { height: 34px; margin: 10px 0 8px; font-size: 13px; }
  .tools .btn:first-child { margin-left: -10px; }
  .tools .table { margin-left: auto; }
  .btn:disabled { opacity: 0.35; background: none; }
  .history { flex: 1; min-height: 100px; margin-bottom: 12px; }
  .empty { display: flex; flex-direction: column; align-items: center; justify-content: center; flex: 1; height: 100%; padding: 24px; text-align: center; gap: 4px; }
  .empty h2 { font: 700 20px var(--display); }

  .toast { position: fixed; bottom: 20px; left: 50%; max-width: calc(100vw - 40px); padding: 11px 18px; border-radius: 11px; background: var(--button); color: var(--on-button); font-weight: 500; opacity: 0; visibility: hidden; transform: translate(-50%, 8px); transition: 180ms; user-select: text; }
  .toast.show { opacity: 1; visibility: visible; transform: translate(-50%, 0); }

  @media (max-width: 860px) {
    .window { height: auto; min-height: 100%; }
    main { display: block; }
    .content { display: block; flex: none; }
    .history { height: 230px; flex: none; }
  }
</style>
