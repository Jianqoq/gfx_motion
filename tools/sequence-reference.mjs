// Execute the pinned compiler, wildcard resolver and keyframe generator without altering source.
import {writeFileSync} from 'node:fs';
import {loadUpstream} from './load-upstream.mjs';
const {load,revision}=await loadUpstream(process.argv[2],process.argv[3]);
const {createAnimationsFromSequence}=await load('packages/framer-motion/src/animation/sequence/create.ts');
const {motionValue}=await load('packages/motion-dom/src/value/index.ts');
const {KeyframeResolver}=await load('packages/motion-dom/src/animation/keyframes/KeyframesResolver.ts');
const {keyframes}=await load('packages/motion-dom/src/animation/generators/keyframes.ts');
const {spring}=await load('packages/motion-dom/src/animation/generators/spring.ts');
globalThis.NodeList=class NodeList {};
const number=n=>Number.isInteger(n)?n.toFixed(1):String(n);
const square=p=>p*p;
const easeName=e=>e==='square'?'Ease::Custom(square)':({linear:'Ease::Linear',easeIn:'Ease::EaseIn',easeOut:'Ease::EaseOut',easeInOut:'Ease::EaseInOut',backOut:'Ease::BackOut'}[e]??`Ease::CubicBezier(${e.map(number).join(',')})`);
const opts=o=>{
 const ease=o.ease===undefined?['easeOut']:Array.isArray(o.ease)&&typeof o.ease[0]!=='number'?o.ease:[o.ease];
 const physics=o.type==='spring'?`Some(SpringOptions {${['stiffness','damping','mass','duration','bounce','velocity'].filter(k=>o[k]!==undefined).map(k=>`${k}:${k==='velocity'?number(o[k]):`Some(${number(k==='duration'?o[k]*1000:o[k])})`}`).join(',')},..Default::default()})`:'None';
 return `SegmentOptions {duration:${number((o.duration??.3)*1000)},times:${o.times?`Some(vec![${o.times.map(number)}])`:'None'},easing:vec![${ease.map(easeName)}],spring:${physics},timing:SegmentTiming {delay:${number((o.delay??0)*1000)},repeat:${o.repeat===Infinity?'None':`Some(${o.repeat??0})`},repeat_delay:${number((o.repeatDelay??0)*1000)},repeat_type:Repeat::${({reverse:'Reverse',mirror:'Mirror'})[o.repeatType]??'Loop'}}}`;
};
const cases=[
 [{track:1,keys:[0,1000],duration:.2,ease:'linear'},{track:1,keys:[1000,0],duration:.05,ease:'linear',at:.05}],
 [{track:1,keys:[0,100],duration:.1,ease:'easeIn'},{track:1,keys:[200,300],duration:.1,ease:'easeOut',at:.2}],
 [{track:1,keys:[0,100],duration:.2,ease:'linear'},{track:1,keys:[100,50],duration:0,ease:'linear',at:.1}],
 [{track:1,keys:[0,100],duration:.2},{track:2,keys:[10,20],duration:.05,at:'<+0.05'}],
 [{track:1,keys:[0,100],duration:.1},'marker',{track:1,keys:[null,200],duration:.1,at:'marker+0.05'}],
 [{name:'marker+0.05',at:.02},{track:1,keys:[0,1],duration:.1,at:'marker+0.05'}],
 [{track:1,keys:[0,100],duration:.1},{track:1,keys:[300],duration:.1,at:'-0.05'}],
 [{track:1,keys:[null,10,null,20],duration:.2,times:[0,.25,.5,1],ease:['easeIn','linear','easeOut']}],
 [{track:1,keys:[0,1],duration:.1,delay:.05,ease:'linear'}],
 [{track:1,keys:[0,1],duration:.1,delay:-.05,ease:'linear'}],
 [{track:1,keys:[0,1],duration:.1,ease:'linear'},{sequence:[{track:1,keys:[null,2],duration:.1,at:0},{track:2,keys:[0,10],duration:.2,at:'<+0.05'}],at:'<+0.05'},{track:3,keys:[0,1],duration:.05}],
 [{parallel:[{track:1,keys:[0,1],duration:.1,ease:'linear'},{track:2,keys:[0,10],duration:.2,ease:'easeIn'}],at:.05},{track:3,keys:[0,1],duration:.1}],
 [{track:1,keys:[0,100],duration:.1,at:'missing'}],
 [{track:1,keys:[0,100],duration:.1},{track:2,keys:[0,1],duration:.1,at:'<-0.2'}],
 [{track:1,keys:[0,100],type:'spring',stiffness:260,damping:24}],
 [{track:1,keys:[100,0],type:'spring',stiffness:260,damping:24,velocity:30},{track:2,keys:[null,10],duration:.1,at:'<+0.05'}],
];
for(const repeatType of ['loop','reverse','mirror'])for(const ease of ['easeIn','square',['easeIn','easeOut']])for(const repeatDelay of [0,.025]){
 cases.push([{track:1,keys:[0,40,100],duration:.1,times:[0,.25,1],ease,repeat:2,repeatType,repeatDelay}]);
}
for(const repeat of [19,20,Infinity])cases.push([{track:1,keys:[0,1],duration:.01,repeat,ease:'linear'}]);
let output=`// Generated from unmodified Motion ${revision}. Do not edit samples.
use gfx_motion::{timeline::*,*};
use std::collections::BTreeMap;
fn square(p:f64)->f64 {p*p}
#[track_caller]fn close(actual:f64,expected:f64){assert!((actual-expected).abs()<expected.abs().max(1.0)*1e-8,"{actual} != {expected}");}
#[test]fn pinned_upstream_sequence_compilation_and_sampling(){\n`;
let samples=0;
for(let index=0;index<cases.length;index++){
 const values=new Map();const initial=new Map();const labels=new Set();
 const subject=id=>{if(!values.has(id)){values.set(id,motionValue(id*3));initial.set(id,id*3);}return values.get(id);};
 const position=at=>{
  if(at===undefined)return'Default::default()';if(typeof at==='number')return`Position::Absolute(${number(at*1000)})`;
  let text=at;
  if(!labels.has(at))text=at.replace(/([+-])([\d.]+)$/,(_,sign,amount)=>sign+String(Number(amount)*1000));
  return`Position::Text(${JSON.stringify(text)}.into())`;
 };
 const transition=entry=>{
  const o={...entry};delete o.track;delete o.keys;delete o.parallel;
  if(o.ease==='square')o.ease=square;
  return o;
 };
 const compile=entries=>entries.map(entry=>{
  if(typeof entry==='string'){labels.add(entry);output+=`sequence.label(${JSON.stringify(entry)},Default::default()).unwrap();\n`;return entry;}
  if(entry.name){const at=position(entry.at);labels.add(entry.name);output+=`sequence.label(${JSON.stringify(entry.name)},${at}).unwrap();\n`;return{name:entry.name,at:entry.at};}
  if(entry.sequence){const at=position(entry.at);output+=`sequence.nested(${at},|sequence|{\n`;const nested=compile(entry.sequence);output+='Ok(())}).unwrap();\n';return{sequence:nested,at:entry.at};}
  if(entry.parallel){
   const owner={};const frames={};const o={at:entry.at};const rust=[];
   for(const item of entry.parallel){const property='track'+item.track;owner[property]=item.track*3;initial.set(item.track,item.track*3);values.set(item.track,{owner,property});frames[property]=item.keys;o[property]=transition(item);rust.push(`ValueSegment {track:${item.track},values:vec![${item.keys.map(v=>v===null?'None':`Some(${number(v)})`)}],options:${opts(item)}}`);}
   output+=`sequence.parallel(vec![${rust}],${position(entry.at)}).unwrap();\n`;return[owner,frames,o];
  }
  const at=position(entry.at);const value=subject(entry.track);
  output+=`sequence.keyframes(${entry.track},vec![${entry.keys.map(v=>v===null?'None':`Some(${number(v)})`)}],${opts(entry)},${at}).unwrap();\n`;
  return[value,entry.keys,transition(entry)];
 });
 output+=`// Case ${index}\n{let mut sequence=Sequence::default();\n`;
 const info={};const definitions=createAnimationsFromSequence(compile(cases[index]),{},undefined,{spring},info);
 output+=`close(sequence.duration(),${number(info.duration*1000)});\n`;
 const initials=[...initial].map(([id,value])=>`(${id},${number(value)})`);
 output+=`let initial=BTreeMap::from([${initials}]);let mut tracks:BTreeMap<_,_>=sequence.compile(&initial).unwrap().into_iter().collect();\n`;
 for(const [id,value]of values){
  const definition=definitions.get(value.owner??value);const property=value.property??'default';const frames=definition.keyframes[property];const option=definition.transition[property];let resolved;
  new KeyframeResolver(frames,keys=>resolved=keys,property,motionValue(initial.get(id))).scheduleResolve();
  const generator=keyframes({...option,keyframes:resolved,duration:option.duration*1000});
  for(const time of [0,1,5,10,25,50,75,100,150,200,250,300,350,500,750,1000,20000]){
   const sample=generator.next(time);output+=`close(tracks.get_mut(&${id}).unwrap().sample(${number(time)}).unwrap().value,${number(sample.value)});\n`;samples++;
  }
 }
 for(const [name,time]of info.labels)output+=`close(sequence.label_time(${JSON.stringify(name)}).unwrap(),${number(time*1000)});\n`;
 output+='}\n';
}
output+='}\n';writeFileSync(process.argv[4],output);process.stdout.write(JSON.stringify({revision,cases:cases.length,samples})+'\n');
