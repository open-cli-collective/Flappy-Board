const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const vm=require('node:vm');
const C=require('./core.js');

test('live display creates its board only after receiving explicit server dimensions',async()=>{
  const html=fs.readFileSync(__dirname+'/live.html','utf8'),elements=Object.fromEntries(['display','status','token','connection'].map(id=>['#'+id,{value:''}]));
  const boards=[],shown=[];let deliver;
  class Board {
    constructor(host,config){this.config=C.config(config);boards.push(this);}
    configure(patch){this.config=C.config(patch,this.config);}
    show(message){shown.push(message);}
  }
  vm.runInNewContext(html.match(/<script>([\s\S]*?)<\/script>/)[1],{
    document:{querySelector:id=>elements[id]},SplitFlapBoard:Board,AbortController,TextDecoder,
    fetch:async()=>({ok:true,body:{getReader:()=>({read:()=>new Promise(resolve=>deliver=resolve)})}})
  });
  const flush=async()=>{for(let i=0;i<5;i++)await Promise.resolve();};await flush();assert.equal(boards.length,0);
  const send=async(type,data)=>{deliver({done:false,value:new TextEncoder().encode(`event: ${type}\ndata: ${JSON.stringify(data)}\n\n`)});await flush();};
  await send('snapshot',{config:{columns:7,rows:3},message:{lines:['READY']}});
  assert.equal(boards.length,1);assert.equal(boards[0].config.columns,7);assert.equal(boards[0].config.rows,3);assert.equal(shown[0].lines[0],'READY');
  await send('config',{characterScale:1.5});assert.equal(boards[0].config.columns,7);assert.equal(boards[0].config.rows,3);
  await send('snapshot',{config:{columns:4,rows:2},message:{lines:['NEW']}});
  assert.equal(boards.length,1);assert.equal(boards[0].config.columns,4);assert.equal(boards[0].config.rows,2);assert.equal(shown.at(-1).lines[0],'NEW');
});

test('playground examples and rotation respect manual controls',async()=>{
  const html=fs.readFileSync(__dirname+'/index.html','utf8');
  const options=Array.from(html.matchAll(/<option value="([^"]+)">/g),m=>m[1]);
  const elements=Object.fromEntries(Array.from(html.matchAll(/id="([^"]+)"/g),m=>[m[1],{value:'',checked:false}]));
  const seconds=elements.rotateSeconds;seconds.value=html.match(/id="rotateSeconds"[^>]*value="([^"]+)"/)[1];
  seconds.setCustomValidity=message=>{seconds.validationMessage=message;};
  seconds.reportValidity=()=>!seconds.validationMessage;
  const select=elements.examples;select.options=options;select.selectedIndex=0;
  Object.defineProperty(select,'value',{get(){return options[this.selectedIndex];}});
  const timers=new Map(),shown=[],delays=[];let nextTimer=0;
  class Board {
    constructor(host,config){this.config=C.config(config);}
    show(input){const message=C.message(input,this.config);shown.push(message);return {accepted:true,finished:Promise.resolve({status:'settled'})};}
    clear(){return {accepted:true};}
    configure(patch){this.config=C.config(patch,this.config);return {accepted:true};}
  }
  vm.runInNewContext(html.match(/<script>([\s\S]*?)<\/script>/)[1],{
    document:{getElementById:id=>elements[id]},window:{},SplitFlapBoard:Board,
    setTimeout(callback,ms){delays.push(ms);timers.set(++nextTimer,callback);return nextTimer;},
    clearTimeout(id){timers.delete(id);}
  });
  const config=JSON.parse(elements.config.value);assert.equal(config.rows,6);assert.equal(config.columns,22);
  const welcome=shown[0];assert.equal(welcome.id,'welcome');assert.deepEqual(welcome.warnings,[]);
  assert.match(welcome.base.map(f=>f.text).join(''),/YOUR OFFICE 🐥.*HAS A FLAPPY.*BOARD \|/);
  assert.equal(welcome.effects[0].transition.type,'flip');assert.equal(welcome.effects[0].transition.durationMs,260);
  elements.rotate.checked=true;elements.rotate.onchange();
  for(const id of ['unicode','colors','finite','welcome']){
    assert.equal(timers.size,1);
    const [timer,callback]=timers.entries().next().value;timers.delete(timer);callback();
    assert.equal(shown.at(-1).id,id);assert.deepEqual(shown.at(-1).warnings,[]);
    if(id==='colors')assert.equal(shown.at(-1).effects[0].transition.type,'flip');
  }
  assert.equal(delays.at(-1),12000);
  seconds.value='5';seconds.onchange();assert.equal(delays.at(-1),5000);assert.equal(timers.size,1);
  for(const invalid of ['', '0', '-1', '1.5', 'abc', '86401']){
    seconds.value=invalid;seconds.onchange();assert.equal(timers.size,0);assert.ok(seconds.validationMessage);
  }
  seconds.value='86400';seconds.onchange();assert.equal(delays.at(-1),86400000);assert.equal(timers.size,1);
  seconds.value='12';seconds.onchange();assert.equal(delays.at(-1),12000);
  select.selectedIndex=2;select.onchange();assert.equal(shown.at(-1).id,'colors');assert.equal(timers.size,1);
  elements.rotate.checked=false;elements.rotate.onchange();assert.equal(timers.size,0);
  select.selectedIndex=3;select.onchange();await Promise.resolve();
  const countdown=shown.at(-1).effects[0];
  assert.deepEqual(Array.from(countdown.frames,f=>f.text),['6','5','4','3','2','1','0']);
  assert.equal(countdown.intervalMs,1000);assert.equal(countdown.repeat,1);
  assert.equal(countdown.index,34);assert.equal(delays.at(-1),6500);
  const [completion,finish]=timers.entries().next().value;timers.delete(completion);finish();
  assert.equal(shown.at(-1).id,'finished');assert.deepEqual(shown.at(-1).warnings,[]);
  assert.match(shown.at(-1).base.map(f=>f.text).join(''),/FINISH IN 0S.*✨ BLAST OFF! 🚀.*🎉/);
  await Promise.resolve();assert.equal(timers.size,0);
  for(const control of ['clear','configure']){
    select.selectedIndex=3;select.onchange();await Promise.resolve();assert.equal(timers.size,1);
    elements[control].onclick();assert.equal(timers.size,0);
  }
  select.selectedIndex=3;select.onchange();await Promise.resolve();
  select.selectedIndex=0;select.onchange();await Promise.resolve();assert.equal(timers.size,0);
  for(const control of ['send','clear','configure']){
    elements.rotate.checked=true;elements.rotate.onchange();elements[control].onclick();
    assert.equal(elements.rotate.checked,false);assert.equal(timers.size,0);
  }
});
