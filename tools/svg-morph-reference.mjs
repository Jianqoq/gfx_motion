import {writeFileSync} from 'node:fs';
import {loadUpstream} from './load-upstream.mjs';
const {load,revision}=await loadUpstream(process.argv[2],process.argv[3]);
const {mixComplex}=await load('packages/motion-dom/src/utils/mix/complex.ts');
const paths=['','M0 0L10 10','M0 0L10 10L20 20','M10 10L20 20Z','M0 0Q10 20 30 40','M2 3C4 5 6 7 8 9Z'];
const n=v=>/[.e]/i.test(String(v))?String(v):`${v}.0`;
let out=`// Native Bezier templates, mixed by unmodified Motion ${revision}.\nconst MORPHS:&[(&str,&str,f64,&str)]=&[\n`;let count=0;
for(const from of paths)for(const to of paths) {
 const mix=mixComplex(from,to);
 for(const p of [-0.2,0,Number.EPSILON,0.25,0.5,0.75,1,1.2]) {
  out+=`(${JSON.stringify(from)},${JSON.stringify(to)},${n(p)},${JSON.stringify(mix(p))}),\n`;count++;
 }
}
writeFileSync(process.argv[4],out+'];\n');console.log(`${count} pinned native SVG morph samples`);
