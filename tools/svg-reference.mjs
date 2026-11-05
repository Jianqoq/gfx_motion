import { writeFileSync } from 'node:fs';
import { loadUpstream } from './load-upstream.mjs';
const { load, revision } = await loadUpstream(process.argv[2],process.argv[3]);
const { buildSVGPath } = await load('packages/motion-dom/src/render/svg/utils/path.ts');
const n=v=>String(v).includes('.')||/e/i.test(String(v)) ? String(v) : `${v}.0`;
let output=`// Generated from unmodified Motion ${revision}; do not edit samples.\nconst SAMPLES:&[([f64;3],[f64;3])]=&[\n`;
let samples=0;
for (const length of [0,0.25,0.5,1,2,-0.25,2.5]) for (const spacing of [0,0.25,1,2]) {
 for (const offset of [-1,-0.1,0,0.25,1]) for (const dashCase of [false,true]) {
  const attrs={};buildSVGPath(attrs,length,spacing,offset,dashCase);
  if(attrs.pathLength!==1)throw Error('normalized path length changed');
  const array=attrs[dashCase?'stroke-dasharray':'strokeDasharray'].split(' ').map(Number);
  const phase=Number(attrs[dashCase?'stroke-dashoffset':'strokeDashoffset']);
  output+=`([${[length,spacing,offset].map(n)}],[${[...array,phase].map(n)}]),\n`;samples++;
 }
}
writeFileSync(process.argv[4]??'tests/fixtures/svg.rs',output+'];\n');
console.log(`${samples} pinned SVG path attribute samples`);
