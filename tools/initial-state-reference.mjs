import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {resolve,join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {loadUpstream} from './load-upstream.mjs';
const external=createRequire(pathToFileURL(join(resolve(process.argv[5]),'loader.cjs')));
const {load,revision}=await loadUpstream(process.argv[2],process.argv[3],process.argv[5]);
const React=external('react');const {renderToStaticMarkup}=external('react-dom/server');
const {makeUseVisualState}=await load('packages/framer-motion/src/motion/utils/use-visual-state.ts');
const {MotionContext}=await load('packages/framer-motion/src/context/MotionContext/index.ts');
const useVisualState=makeUseVisualState({scrapeMotionValuesFromProps:props=>props.style,createRenderState:()=>({})});
const variants={closed:{x:-10,opacity:0,width:0},open:{x:100,opacity:.5,width:100}};
let output=`// Unmodified Motion ${revision}; React ${React.version}; initial-state-reference.mjs.\n// initial kind, animate label, inherit, context kind, latest x/opacity/width.\nconst INITIALS:&[(u8,bool,bool,u8,[f64;3])]=&[\n`;let count=0;
const n=value=>/[.e]/i.test(String(value))?String(value):`${value}.0`;
for(let initial=0;initial<4;initial++)for(const label of [false,true])for(const inherit of [false,true])for(let contextKind=0;contextKind<3;contextKind++) {
 const props={style:{x:0,opacity:1,width:40},variants,animate:label?'open':variants.open,inherit};
 if(initial===1)props.initial=false;if(initial===2)props.initial=variants.closed;if(initial===3)props.initial='closed';
 const context=contextKind===0?{}:{animate:'open',initial:contextKind===1?'closed':false};let latest;
 function Probe(){latest=useVisualState(props,true).latestValues;return null;}
 renderToStaticMarkup(React.createElement(MotionContext.Provider,{value:context},React.createElement(Probe)));
 output+=`(${initial},${label},${inherit},${contextKind},[${[latest.x,latest.opacity,latest.width].map(n)}]),\n`;count++;
}
if(!process.argv[4])throw Error('native fixture output path is required');
writeFileSync(process.argv[4],output+'];\n');console.log(`${count} pinned initial-state snapshots`);
