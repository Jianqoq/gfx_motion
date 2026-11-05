import {writeFileSync} from 'node:fs';
import {loadUpstream} from './load-upstream.mjs';
const {load,revision} = await loadUpstream(process.argv[2],process.argv[3]);
const {createScrollInfo,updateScrollInfo} = await load('packages/framer-motion/src/render/dom/scroll/info.ts');
globalThis.document = {scrollingElement:null};
globalThis.getComputedStyle = () => ({writingMode:'horizontal-tb',direction:'ltr',display:'block',flexDirection:'row',flexWrap:'nowrap'});
let output = `// Generated from unmodified Motion ${revision}.\n#[test] fn pinned_scroll_progress_clamps_and_handles_empty_ranges() {\n`;
for (const [position,length] of [[0,0],[-20,0],[-20,100],[150,100],[50,100]]) {
 const info = createScrollInfo();
 updateScrollInfo({scrollTop:position,scrollLeft:position,scrollHeight:200+length,scrollWidth:200+length,clientHeight:200,clientWidth:200},info,0);
 output += `assert_eq!(gfx_motion::layout::scroll_progress(${position}.0,${length}.0).unwrap(),${info.x.progress.toFixed(1)});\n`;
}
writeFileSync(process.argv[4],output+'}\n');
