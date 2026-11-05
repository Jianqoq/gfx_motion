// Direct complex-value samples from unmodified pinned Motion source.
import { writeFileSync } from 'node:fs';
import { resolve, dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadUpstream } from './load-upstream.mjs';
const {load, revision} = await loadUpstream(process.argv[2], process.argv[3]);
const {mixComplex} = await load('packages/motion-dom/src/utils/mix/complex.ts');
const {complex} = await load('packages/motion-dom/src/value/types/complex/index.ts');
const pairs = [
 ['0px','100px'], ['-10%','30%'], ['translateX(0px) scale(1)','translateX(100px) scale(2)'],
 ['matrix3d(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1)','matrix3d(2,0,0,0,0,2,0,0,0,0,2,0,10,20,0,1)'],
 ['#fff','#000'], ['#f008','#00ff'], ['#ff000080','rgba(0, 0, 255, 1)'],
 ['hsl(0, 100%, 50%)','hsla(120, 100%, 50%, 0.5)'], ['rgb(100%, 0%, 50%)','rgb(0 100 150 / .5)'],
 ['0px 0px 10px #fff','10px 20px 30px #000'], ['rgba(255,0,0,1) 0px 10px','20px 30px rgba(0,0,255,0.5)'],
 ['translate(1px, 2px, 3px)','translate(10px, 20px)'], ['translate(1px)','translate(10px,20px)'],
 ['M0 0 L10 20 C1 2 3 4 5 6','M10 20 L30 40 C2 3 4 5 6 7'],
 ['calc(var(--gap, 10px) / 5)','calc(var(--gap, 20px) / 10)'],
 ['var(--a, calc(10px + var(--b, 2px)))','var(--c)'], ['none','block'], ['block','none'], ['hidden','visible'], ['visible','hidden'],
 ['none','hidden'], ['block','inline'], ['红色 0px','蓝色 20px'], ['-.5px','.5px'],
 ['blur(0px) brightness(1)','blur(20px) brightness(2)'], ['red','blue'], ['#fff 0px','0px'],
];
let output = '// Generated from unmodified Motion '+revision+'. Do not edit samples.\nuse gfx_motion::complex::{Complex, ComplexMixer};\n#[test]\nfn pinned_upstream_complex_values() {\n';
let count = 0;
for (const [a,b] of pairs) {
  const mixer = mixComplex(a,b);
  output += ` { let mixer = ComplexMixer::new(${JSON.stringify(a)}, ${JSON.stringify(b)}).unwrap();\n`;
  for (const p of [-0.2,0,0.25,0.5,1,1.2]) {
    output += `assert_eq!(mixer.sample(${Number.isInteger(p)?p.toFixed(1):p}).unwrap(), ${JSON.stringify(mixer(p))});\n`;
    count++;
  }
  output += '}\n';
}
output += '}\n#[test]\nfn pinned_upstream_animatable_none() {\n';
for (const value of ['10px 20px 5px #f00','calc(var(--gap) / 5)','calc(20px / 2 + 5px)','translateX(10px) scale(2)','matrix3d(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1)','rgba(30, 60, 90, .5)','var(--opaque, 100px)','M10 20 L30 40']) {
  output += `assert_eq!(Complex::parse(${JSON.stringify(value)}).unwrap().animatable_none(), ${JSON.stringify(complex.getAnimatableNone(value))});\n`;
  count++;
}
output += '}\n';
writeFileSync(process.argv[4] ? resolve(process.argv[4]) : join(dirname(fileURLToPath(import.meta.url)), '../tests/complex_upstream.rs'), output);
process.stdout.write(JSON.stringify({revision, samples:count})+'\n');
