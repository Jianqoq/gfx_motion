// Execute the pinned projection modules without a DOM/layout implementation.
import { writeFileSync } from 'node:fs';
import { loadUpstream } from './load-upstream.mjs';
const { load, revision } = await loadUpstream(process.argv[2], process.argv[3]);
const { NodeStack } = await load('packages/motion-dom/src/projection/shared/stack.ts');
const { calcAxisDelta } = await load('packages/motion-dom/src/projection/geometry/delta-calc.ts');
const { mixValues } = await load('packages/motion-dom/src/projection/animation/mix-values.ts');
const { correctBorderRadius } = await load('packages/motion-dom/src/projection/styles/scale-border-radius.ts');
const { correctBoxShadow } = await load('packages/motion-dom/src/projection/styles/scale-box-shadow.ts');
const { complex } = await load('packages/motion-dom/src/value/types/complex/index.ts');
const n = v => { if (!Number.isFinite(v)) throw Error(`nonfinite golden ${v}`); return String(v).includes('.') || /e/i.test(String(v)) ? String(v) : `${v}.0`; };
let output = `// Generated from unmodified Motion ${revision}; do not edit samples.\n`;
let samples = 0;
output += 'const AXES: &[([f64; 5], [f64; 4])] = &[\n';
for (const [min, max] of [[0, 100], [-50, 50], [200, 200.001]]) {
  for (const [oldMin, oldMax] of [[20, 220], [-20, 30], [0, 0], [min+0.005, max+0.005], [min, min+(max-min)*1.0001]]) {
    for (const origin of [0, 0.5, 1]) {
      const delta = {}; calcAxisDelta(delta, {min,max}, {min:oldMin,max:oldMax}, origin);
      output += `([${[min,max,oldMin,oldMax,origin].map(n)}], [${[delta.translate,delta.scale,delta.origin,delta.originPoint].map(n)}]),\n`; samples++;
    }
  }
}
output += '];\nconst CROSSFADE: &[([f64; 3], [f64; 2])] = &[\n';
for (const [follow, lead] of [[1,1],[0.3,0.8],[0,1],[1,0],[2,-0.2]]) {
  for (const p of [-0.1,0,0.125,0.25,0.5,0.7,0.95,1,1.2]) {
    const result = {}; mixValues(result, {opacity:follow}, {opacity:lead}, p, true, false);
    output += `([${[follow,lead,p].map(n)}], [${[result.opacity,result.opacityExit].map(n)}]),\n`; samples++;
  }
}
const radius = v => `${typeof v === 'string' && v.endsWith('%') ? 'Percent' : 'Pixels'}(${n(parseFloat(v))})`;
output += '];\nconst RADIUS_MIX: &[(Radius, Radius, f64, Radius)] = &[\n';
for (const [follow, lead] of [[0,20],[10,30],['10%','30%'],[10,'20%'],[0,'20%'],['0%',20],[-10,10]]) {
  for (const p of [-0.2,0,0.25,0.5,1,1.2]) {
    const result = {}; mixValues(result, {borderRadius:follow}, {borderRadius:lead}, p, false, false);
    output += `(${radius(follow)}, ${radius(lead)}, ${n(p)}, ${radius(result.borderTopLeftRadius)}),\n`; samples++;
  }
}
output += '];\nconst RADIUS_CORRECTION: &[(Radius, [f64; 2], [f64; 2])] = &[\n';
for (const [w,h] of [[100,50],[0,50],[200,0],[0,0]]) for (const value of [0,10,100,'20%']) {
  const result = correctBorderRadius.correct(value, {target:{x:{min:20,max:20+w},y:{min:10,max:10+h}}});
  const parts = String(result).split(' ').map(parseFloat); if (parts.length === 1) parts.push(parts[0]);
  output += `(${radius(value)}, [${[w,h].map(n)}], [${parts.map(n)}]),\n`; samples++;
}
output += '];\nconst SHADOW: &[([f64; 2], [f64; 4])] = &[\n';
for (const [x,y] of [[0.2,0.5],[1,1],[2,4],[4,0.5],[1.1,1.0002]]) {
  const text = correctBoxShadow.correct('1px 2px 3px 4px #fff', {treeScale:{x:1,y:1},projectionDelta:{x:{scale:x},y:{scale:y}}});
  const values = complex.parse(text).filter(v => typeof v === 'number');
  if (values.length !== 4) throw Error(`shadow parse ${text}`);
  output += `([${[x,y].map(n)}], [${values.map(n)}]),\n`; samples++;
}
output += '];\nconst STACK_PLANS: &[&[StackSample]] = &[\n';
const plans = [
  [['Add',0],['Promote',0],['Add',1],['Promote',1],['Add',0],['Relegate',1],['Remove',0],['Remove',1]],
  [['Add',0],['Add',1],['Add',2],['Promote',2],['Present',1,false],['Relegate',2],['Remove',0],['Promote',2],['Connected',1,false],['Relegate',2]],
  [['Add',0],['Add',1],['Add',2],['Connected',0,false],['Snapshot',1,true],['Connected',1,false],['Add',3],['Promote',3],['Add',4]],
  [['Add',0],['Promote',0],['Add',1],['Promote',1],['Connected',0,false],['Connected',1,false],['Add',2],['Promote',2],['Add',3],['Remove',2],['Remove',1]],
];
for (let seed=0; seed<8; seed++) {
  const plan=[]; let state=seed+41;
  for (let i=0;i<50;i++) { state=(state*1664525+1013904223)>>>0; const id=(state>>>16)%5;
    const kind=['Add','Promote','Remove','Relegate','Connected','Present','Snapshot'][state%7];
    plan.push([kind,id,Boolean(state&128)]);
  }
  plans.push(plan);
}
for (const plan of plans) {
  const stack = new NodeStack();
  const nodes = Array.from({length:5}, (_,id) => ({ id, isPresent:true, instance:{isConnected:true},
    options:{}, scheduleRender(){}, show(){}, hide(){}, updateSnapshot(){}, unmount(){} }));
  output += '&[\n';
  for (const [action,id,value] of plan) {
    const node=nodes[id];
    if (action==='Add') stack.add(node);
    if (action==='Promote') stack.promote(node);
    if (action==='Remove') stack.remove(node);
    if (action==='Relegate') stack.relegate(node);
    if (action==='Connected') node.instance.isConnected=value;
    if (action==='Present') node.isPresent=value;
    if (action==='Snapshot') node.snapshot=value ? {latestValues:{}} : undefined;
    const args=['Connected','Present','Snapshot'].includes(action) ? `${id}, ${value}` : `${id}`;
    output += `(Action::${action}(${args}), &[${stack.members.map(v=>v.id)}], ${stack.lead?.id ?? -1}, ${stack.prevLead?.id ?? -1}),\n`; samples++;
  }
  output += '],\n';
}
output += '];\n';
writeFileSync(process.argv[4] ?? 'tests/fixtures/layout.rs', output);
console.log(`${samples} pinned projection/shared-layout samples`);
