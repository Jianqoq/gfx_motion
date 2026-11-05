// Execute the pinned scroll resolver, including CSS units, reversed ranges and velocity.
import {writeFileSync} from 'node:fs';
import {loadUpstream} from './load-upstream.mjs';
const {load,revision} = await loadUpstream(process.argv[2],process.argv[3]);
const {resolveOffset} = await load('packages/framer-motion/src/render/dom/scroll/offsets/offset.ts');
const {resolveOffsets} = await load('packages/framer-motion/src/render/dom/scroll/offsets/index.ts');
const {createScrollInfo,updateScrollInfo} = await load('packages/framer-motion/src/render/dom/scroll/info.ts');
globalThis.document = {scrollingElement:null,documentElement:{clientWidth:1000,clientHeight:800}};
globalThis.getComputedStyle = element => element.style;
const number = n=>Number.isInteger(n) ? n.toFixed(1) : String(n);
const rustOffset = value => typeof value === 'number' ? `Offset::same(Edge::Fraction(${number(value)}))` : Array.isArray(value) ? `Offset::new(Edge::Fraction(${number(value[0])}),Edge::Fraction(${number(value[1])}))` : `${JSON.stringify(value)}.parse::<Offset>().unwrap()`;
const geometry = (container,target,inset,reversed=false) => `ScrollGeometry {container_length:${number(container)},content_length:800.0,target_length:${number(target)},target_offset:${number(inset)},viewport_width:1000.0,viewport_height:800.0,reversed:${reversed}}`;
let output = `// Generated from unmodified Motion ${revision}. Do not edit samples.
use gfx_motion::scroll::*;
fn close(actual:f64,expected:f64) {assert!((actual-expected).abs() < expected.abs().max(1.0)*1e-10,"{actual} != {expected}");}
#[test] fn pinned_upstream_scroll_intersections() {
`;
let samples = 0;
for (const [container,target,inset] of [[200,400,0],[100,50,37],[0,0,0],[100,100,-20],[0,400,0],[300,0,50]]) {
 for (const offset of [0,.5,1,-.2,1.2,'start','center','end','0.5','50px','-25%','20vw','12.5vh','start end','center center','10px 50%','20vw 10vh',[.2,.8]]) {
  const expected = resolveOffset(offset,container,target,inset);
  output += `close(${rustOffset(offset)}.resolve(${geometry(container,target,inset)}).unwrap(),${number(expected)});\n`;
  samples++;
 }
}
output += '}\n#[test] fn pinned_upstream_scroll_tracking() {\n';
const definitions = [ [[0,0],[1,1]],[[0,1],[1,1]],[[0,0],[1,0]],[[1,0],[0,1]],['start end','end start'],[0,.5,1],['0','0.5','1'],['0px','0px','100px'],['100px','100px','0px'],[],[0],['0px','100px','50px'] ];
for (const offset of definitions) {
 for (const reversed of [false,true]) {
  const info = createScrollInfo();
  const element = {scrollLeft:0,scrollTop:0,scrollWidth:800,scrollHeight:800,clientWidth:200,clientHeight:200,style:{writingMode:'horizontal-tb',direction:reversed?'rtl':'ltr',display:'block',flexDirection:'row',flexWrap:'nowrap'}};
  output += `{ let mut track = ScrollTrack::new(vec![${offset.map(rustOffset).join(',')}]);\n`;
  const positions = [-100,0,25,50,100,200,700];
  const times = [0,16,32,82,133,149,165];
  for (let i=0;i<positions.length;i++) {
   const position = reversed ? -positions[i] : positions[i];
   element.scrollLeft = position;
   updateScrollInfo(element,info,times[i]);
   info.x.targetLength = 400;
   info.x.targetOffset = 37;
   resolveOffsets(info,{offset});
   output += `let info = track.update(${number(times[i])},${number(position)},${geometry(200,400,37,reversed)}).unwrap();\n`;
   for (const [field,value] of [['current',info.x.current],['progress',info.x.progress],['velocity',info.x.velocity],['scroll_length',info.x.scrollLength]]) output += `close(info.${field},${number(value)});\n`;
   output += `assert_eq!(track.offsets(),&[${info.x.offset.map(number).join(',')}]);\n`;
   samples++;
  }
  output += '}\n';
 }
}
output += '}\n#[test] fn pinned_upstream_scroll_containers_without_offsets() {\n';
for (const [container,content] of [[0,0],[200,200],[200,800],[200,1000]]) {
 for (const reversed of [false,true]) {
  const info = createScrollInfo();
  const element = {scrollLeft:0,scrollTop:0,scrollWidth:content,scrollHeight:content,clientWidth:container,clientHeight:container,style:{writingMode:'horizontal-tb',direction:reversed?'rtl':'ltr',display:'block',flexDirection:'row',flexWrap:'nowrap'}};
  output += '{ let mut track = ScrollTrack::default();\n';
  for (const [time,position] of [[0,-20],[16,0],[32,50],[100,1000]]) {
   const reported = reversed ? -position : position;
   element.scrollLeft = reported;
   updateScrollInfo(element,info,time);
   output += `let info = track.update(${number(time)},${number(reported)},ScrollGeometry {container_length:${number(container)},content_length:${number(content)},target_length:${number(content)},target_offset:0.0,viewport_width:1000.0,viewport_height:800.0,reversed:${reversed}}).unwrap();\n`;
   for (const [field,value] of [['current',info.x.current],['progress',info.x.progress],['velocity',info.x.velocity],['scroll_length',info.x.scrollLength]]) output += `close(info.${field},${number(value)});\n`;
   output += `assert_eq!(track.offsets(),&[${info.x.offset.map(number).join(',')}]);\n`;
   samples++;
  }
  output += '}\n';
 }
}
output += '}\n';
writeFileSync(process.argv[4],output);
process.stdout.write(JSON.stringify({revision,samples})+'\n');
