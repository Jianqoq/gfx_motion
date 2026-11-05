// Sample the unmodified pinned PanSession class and constraint exports.
import { writeFileSync } from 'node:fs';
import { loadUpstream } from './load-upstream.mjs';
const { load, revision } = await loadUpstream(process.argv[2], process.argv[3]);
globalThis.window = { addEventListener() {}, removeEventListener() {}, scrollX: 0, scrollY: 0 };
const { PanSession } = await load('packages/motion-dom/src/gestures/pan/PanSession.ts');
const { time } = await load('packages/motion-dom/src/frameloop/sync-time.ts');
const { applyConstraints, calcViewportAxisConstraints } = await load('packages/motion-dom/src/gestures/drag/utils/constraints.ts');
const number = n => Number.isInteger(n) ? n.toFixed(1) : String(n);
const array = info => [info.point.x,info.point.y,info.delta.x,info.delta.y,info.offset.x,info.offset.y,info.velocity.x,info.velocity.y];
const rustArray = info => '['+array(info).map(number).join(',')+']';
const event = (x,y,type='pointermove') => ({pageX:x,pageY:y,pointerType:'mouse',button:0,type});
let output = `// Generated from unmodified Motion ${revision}. Do not edit samples.
use gfx_motion::{gestures::*,layout::Axis};
fn check(info: PanInfo, expected: [f64;8]) {
    let actual = [info.point.x,info.point.y,info.delta.x,info.delta.y,info.offset.x,info.offset.y,info.velocity.x,info.velocity.y];
    for (a,b) in actual.into_iter().zip(expected) { assert!((a-b).abs() < 1e-9 * b.abs().max(1.0), "{a} != {b}"); }
}
#[test] fn pinned_upstream_pan_sessions() {
`;
let samples = 0;
const cases = [
 { moves:[[10,1,0],[20,3,0],[30,8,2],[40,20,8]], end:[45,21,9] },
 { moves:[[10,1,1],[20,2,2],[30,2.2,2.2]], end:[35,2.5,2.5] },
 { moves:[[1000,5,0],[1010,25,0],[1020,45,0]], end:[1021,45,0] },
 { moves:[[1000,5,0],[1000,25,0],[1000,45,0]], end:[1000,45,0] },
 { moves:Array.from({length:65}, (_,i)=>[10+i*10,5+i*2,-i]), end:[661,140,-70] },
 { moves:[[10,1,0]], end:[20,500,400], cancelled:true },
 { moves:[[10,8,0],[40,25,5]], end:[50,0,0], cancelled:true },
 { moves:[], end:[10,30,40] },
];
for (const scenario of cases) {
 let latest, started = false;
 time.set(0);
 const session = new PanSession(event(0,0,'pointerdown'), {
   onStart() { started = true; }, onMove(_,info) { latest = info; },
   onSessionEnd(_,info) { latest = info; }
 });
 output += `{ let ${scenario.moves.length ? 'mut ' : ''}pan = PanSession::new(Point::ZERO,0.0,3.0).unwrap();\n`;
 for (const [t,x,y] of scenario.moves) {
   latest = undefined;
   const before = started;
   time.set(t);
   session.handlePointerMove(event(x,y),{point:{x,y}});
   session.updatePoint();
   output += `let result = pan.update(Point::new(${number(x)},${number(y)}),${number(t)}).unwrap();\n`;
   if (latest) output += `let result = result.unwrap(); assert!(${before?'!':''}result.started); check(result.info,${rustArray(latest)});\n`;
   else output += 'assert!(result.is_none());\n';
   samples++;
 }
 latest = undefined;
 const [t,x,y] = scenario.end;
 time.set(t);
 session.handlePointerUp(event(x,y,scenario.cancelled?'pointercancel':'pointerup'),{point:{x,y}});
 output += `let end = pan.finish(Point::new(${number(x)},${number(y)}),${number(t)},${!!scenario.cancelled}).unwrap(); assert!(${started?'':'!'}end.started);\n`;
 output += latest ? `check(end.info.unwrap(),${rustArray(latest)});\n` : 'assert!(end.info.is_none());\n';
 output += '}\n';
 samples++;
}
output += '}\n#[test] fn pinned_upstream_drag_constraints() {\n';
for (const layout of [{min:20,max:120},{min:-50,max:0},{min:0,max:0}]) {
 for (const container of [{min:0,max:200},{min:30,max:60},{min:-100,max:-10}]) {
  const expected = calcViewportAxisConstraints(layout,container);
  output += `assert_eq!(AxisConstraints::from_viewport(Axis { min:${number(layout.min)}, max:${number(layout.max)} }, Axis { min:${number(container.min)},max:${number(container.max)} }).unwrap(), AxisConstraints { min:Some(${number(expected.min)}),max:Some(${number(expected.max)}) });\n`;
  samples++;
 }
}
for (const bounds of [{min:-10,max:20},{min:10},{max:-20},{}]) {
 for (const x of [-50,-10,0,20,50]) {
  for (const elastic of [{min:0,max:0},{min:.35,max:.35},{min:.2,max:.7}]) {
   const expected = applyConstraints(x,bounds,elastic);
   const option = v => v === undefined ? 'None' : `Some(${number(v)})`;
   output += `assert!((AxisConstraints::new(${option(bounds.min)},${option(bounds.max)}).unwrap().apply(${number(x)},Elastic { min:${number(elastic.min)},max:${number(elastic.max)} }).unwrap() - ${number(expected)}).abs() < 1e-10);\n`;
   samples++;
  }
 }
}
output += '}\n';
writeFileSync(process.argv[4],output);
process.stdout.write(JSON.stringify({revision,samples})+'\n');
