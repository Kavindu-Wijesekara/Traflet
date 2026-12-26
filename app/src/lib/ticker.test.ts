import { expect, it } from 'vitest';
import { ticker } from './ticker';

function setup() {
  const seen = { second: 0, five: 0, shown: [] as boolean[] };
  let visible = true;
  const step = ticker(async () => visible, {
    second: () => seen.second++,
    five: () => seen.five++,
    shown: (v) => seen.shown.push(v),
  });
  return { seen, step, hide: () => (visible = false), show: () => (visible = true) };
}

it('does the slow work every fifth second', async () => {
  const { seen, step } = setup();
  for (let i = 0; i < 10; i++) await step();
  expect(seen).toMatchObject({ second: 10, five: 2 });
});

it('reads nothing while the window is hidden, and catches up at once', async () => {
  const { seen, step, hide, show } = setup();
  await step();
  hide();
  for (let i = 0; i < 20; i++) await step();
  expect(seen).toMatchObject({ second: 1, five: 0, shown: [false] });
  show();
  await step();
  expect(seen).toMatchObject({ second: 2, five: 1, shown: [false, true] });
});

it('takes a focused window as shown without asking', async () => {
  const { seen, step, hide } = setup();
  hide();
  await step();
  await step(true);
  expect(seen).toMatchObject({ second: 1, five: 1, shown: [false, true] });
});

it('treats a failed check as shown', async () => {
  let second = 0;
  const step = ticker(() => Promise.reject(new Error('no window')), { second: () => second++, five: () => {}, shown: () => {} });
  await step();
  expect(second).toBe(1);
});
