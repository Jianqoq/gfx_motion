// Execute Motion's unmodified focus-scoped Enter helper, including its shared WeakSet.
import { writeFileSync } from 'node:fs';
import { loadUpstream } from './load-upstream.mjs';
const { load, revision } = await loadUpstream(process.argv[2], process.argv[3]);
const { enableKeyboardPress } = await load('packages/motion-dom/src/gestures/press/utils/keyboard.ts');
const { isPressing } = await load('packages/motion-dom/src/gestures/press/utils/state.ts');
globalThis.PointerEvent = class extends Event {
  constructor(type, options) { super(type, options); this.isPrimary = options.isPrimary; }
};
const cases = [
  ['up', 'down', 'up', 'up'],
  ['down', 'down', 'down', 'up', 'up'],
  ['down', 'blur', 'up', 'blur', 'focus', 'down', 'up'],
  ['blur', 'blur', 'down', 'up', 'focus', 'down', 'up'],
  ['pointerDown', 'down', 'up', 'pointerUp', 'down', 'up'],
  ['pointerDown', 'down', 'blur', 'focus', 'down', 'pointerUp', 'down', 'up'],
  ['down', 'pointerUp', 'down', 'up'],
  ['down', 'pointerDown', 'blur', 'pointerUp', 'focus', 'down', 'up'],
  ['spaceDown', 'spaceUp', 'otherDown', 'otherUp', 'down', 'spaceUp', 'up'],
  ['spaceDown', 'down', 'otherUp', 'down', 'up', 'spaceUp'],
  [...Array.from({ length: 80 }, () => ['down', 'down', 'up', 'up']).flat(), 'blur', 'focus', 'down', 'blur'],
];
const actions = {
  down: 'EnterDown', up: 'EnterUp', spaceDown: 'OtherDown', spaceUp: 'OtherUp',
  otherDown: 'OtherDown', otherUp: 'OtherUp', blur: 'Blur', focus: 'Focus',
  pointerDown: 'PointerStart', pointerUp: 'PointerEnd',
};
let samples = 0;
let output = `// Generated from unmodified Motion ${revision}; do not edit samples.\nconst CASES: &[&[(Action, Option<PressPhase>, bool)]] = &[\n`;
for (const scenario of cases) {
  const element = new EventTarget();
  let emitted;
  let focused = true;
  for (const [type, phase] of [['pointerdown', 'Start'], ['pointerup', 'End'], ['pointercancel', 'Cancel']]) {
    element.addEventListener(type, () => {
      if (emitted) throw Error('duplicate keyboard phase');
      emitted = phase;
      if (type === 'pointerdown') isPressing.add(element); else isPressing.delete(element);
    });
  }
  enableKeyboardPress(element, {});
  output += '&[\n';
  for (const action of scenario) {
    emitted = undefined;
    if (action === 'focus') {
      if (!focused) enableKeyboardPress(element, {});
      focused = true;
    } else if (action === 'blur') {
      element.dispatchEvent(new Event('blur'));
      focused = false;
    } else if (action === 'pointerDown') {
      isPressing.add(element);
    } else if (action === 'pointerUp') {
      isPressing.delete(element);
    } else {
      const down = action.endsWith('Down') || action === 'down';
      const key = action.startsWith('space') ? ' ' : action.startsWith('other') ? 'Tab' : 'Enter';
      const event = new Event(down ? 'keydown' : 'keyup');
      Object.defineProperty(event, 'key', { value: key });
      element.dispatchEvent(event);
    }
    output += `(Action::${actions[action]}, ${emitted ? `Some(PressPhase::${emitted})` : 'None'}, ${isPressing.has(element)}),\n`;
    samples++;
  }
  output += '],\n';
}
output += '];\n';
writeFileSync(process.argv[4] || new URL('../tests/fixtures/keyboard.rs', import.meta.url), output);
console.log(JSON.stringify({ revision, cases: cases.length, samples }));
