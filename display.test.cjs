const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const vm=require('node:vm');
const html=fs.readFileSync(__dirname+'/display.html','utf8');
const script=fs.readFileSync(__dirname+'/display.js','utf8');
const flush=async()=>{for(let i=0;i<5;i++)await Promise.resolve();};
const snapshot=(revision,sequence,more={})=>({schemaVersion:1,revision,display:{columns:22,rows:6},frame:sequence===null?null:{sequence,message:{id:String(sequence),lines:['TEST']}},paused:false,demo:false,...more});

function display(){
  class Element {
    constructor(){
      this.hidden=true;this.disabled=false;this.offsetHeight=20;this.attributes={};this.listeners={};
      this.properties={};this.style={setProperty:(name,value)=>this.properties[name]=value};
      this.classes=new Set();this.classList={add:name=>this.classes.add(name),remove:name=>this.classes.delete(name)};
    }
    setAttribute(name,value){this.attributes[name]=value;}
    set innerHTML(value){throw new Error('Display errors must use plain text: '+value);}
    addEventListener(name,callback){this.listeners[name]=callback;}
  }
  const elements=Object.fromEntries(Array.from(html.matchAll(/<[^>]*\bid="([^"]+)"[^>]*>/g),match=>{
    const element=new Element();element.disabled=/\sdisabled(?:\s|>)/.test(match[0]);return [match[1],element];
  }));
  elements.display.offsetHeight=600;
  const root=new Element(),calls=[],shown=[],boards=[],handlers={},timers=new Map(),errors=[];
  let listener,ready,current,nextTimer=0,stopped=false,disconnected=false;
  const fixture={elements,root,calls,shown,boards,handlers,timers,errors,response:()=>Promise.resolve(current),openResponse:()=>Promise.resolve()};
  const remember=value=>{if(!current||value.revision>current.revision)current=value;return value;};
  class Board {
    constructor(host,config){boards.push(this);this.config=config;}
    show(message){let resolve;const finished=new Promise(r=>resolve=r);shown.push({message,resolve});return {accepted:true,finished};}
    clear(){calls.push(['clear']);}
    fit(){}
    destroy(){this.destroyed=true;}
  }
  vm.runInNewContext(script,{
    document:{getElementById:id=>elements[id],documentElement:root},SplitFlapBoard:Board,
    console:{error:(...args)=>errors.push(args)},
    ResizeObserver:class{observe(){}disconnect(){disconnected=true;}},
    setTimeout(callback,ms){timers.set(++nextTimer,{callback,ms});return nextTimer;},clearTimeout(id){timers.delete(id);},
    window:{innerHeight:900,addEventListener(name,callback){handlers[name]=callback;},__TAURI__:{
      event:{listen(name,callback){calls.push(['listen',name]);listener=callback;return Promise.resolve(()=>stopped=true);}},
      core:{invoke(name,args){calls.push([name,args]);return name==='display_ready'?new Promise(r=>ready=r):name==='playback'?fixture.response():name==='open_controls'?fixture.openResponse():Promise.resolve();}}
    }}
  });
  return Object.assign(fixture,{
    emit:value=>listener({payload:remember(value)}),ready:value=>ready(remember(value)),
    playbackCalls:()=>calls.filter(call=>call[0]==='playback'),
    finishTimer(){const [id,timer]=timers.entries().next().value;timers.delete(id);timer.callback();},
    stopped:()=>stopped,disconnected:()=>disconnected
  });
}

test('native display listens before readiness, ignores stale snapshots, and acknowledges only settled active frames',async()=>{
  const h=display(),{elements,calls,shown,boards,handlers}=h;
  await Promise.resolve();assert.deepEqual(calls.slice(0,2).map(c=>c[0]),['listen','display_ready']);
  h.emit(snapshot(2,2,{demo:true,credit:'Weather data by Open-Meteo'}));h.ready(snapshot(1,1));await Promise.resolve();
  assert.equal(shown.length,1);assert.equal(elements.demo.hidden,false);assert.equal(boards.length,1);
  assert.equal(elements.credit.hidden,false);assert.equal(elements.credit.textContent,'Weather data by Open-Meteo');
  h.emit(snapshot(3,2,{paused:true,display:{columns:4,rows:2}}));assert.equal(shown.length,1);assert.equal(boards[0].config.columns,22);
  h.emit(snapshot(4,3));shown[0].resolve({status:'settled'});await Promise.resolve();
  assert.equal(calls.filter(c=>c[0]==='transition_complete').length,0);
  shown[1].resolve({status:'settled'});await Promise.resolve();
  assert.equal(calls.filter(c=>c[0]==='transition_complete').length,1);assert.equal(calls.at(-1)[1].sequence,3);
  h.emit(snapshot(5,4));h.emit(snapshot(6,null));shown[2].resolve({status:'settled'});await Promise.resolve();
  assert.equal(elements.display.hidden,true);assert.equal(elements.demo.hidden,true);assert.equal(elements.credit.hidden,true);assert.equal(calls.filter(c=>c[0]==='transition_complete').length,1);
  h.emit(snapshot(7,3));assert.equal(shown.length,3);assert.equal(elements.display.hidden,true);
  for(const [key,command] of [['c','open_controls'],['F','enter_fullscreen'],['Escape','leave_fullscreen'],['q','quit_app']]){
    handlers.keydown({key,preventDefault(){}});assert.equal(calls.at(-1)[0],command);
  }
});

test('hover playback serializes actions and uses only accepted backend pause state',async()=>{
  const h=display(),{elements}=h,buttons=['previous','pause','next'].map(id=>elements[id]);
  await flush();elements.next.onclick();assert.equal(h.playbackCalls().length,0,'not ready');
  h.ready(snapshot(1,1));await flush();
  assert(buttons.every(button=>!button.disabled));assert.equal(elements.pause.textContent,'⏸️');
  let complete;h.response=()=>new Promise(resolve=>complete=resolve);
  elements.pause.onclick();assert.equal(h.playbackCalls().at(-1)[1].action,'pause');
  assert.equal(elements.pause.textContent,'⏸️','must not optimistically toggle');
  assert(buttons.every(button=>button.attributes['aria-disabled']==='true'));assert(buttons.every(button=>!button.disabled),'pending actions preserve keyboard focus');assert.equal(elements.transport.attributes['aria-busy'],'true');
  elements.next.onclick();elements.previous.onclick();assert.equal(h.playbackCalls().length,1);
  h.emit(snapshot(2,1,{paused:true}));
  assert.equal(elements.pause.textContent,'▶️');assert.equal(elements.pause.attributes['aria-label'],'Resume playback');assert.equal(elements.pause.title,'Resume playback');
  assert(buttons.every(button=>button.attributes['aria-disabled']==='true'),'snapshot cannot release pending command');
  h.emit(snapshot(1,1));assert.equal(elements.pause.textContent,'▶️','stale snapshot cannot change pause state');
  complete(snapshot(2,1,{paused:true}));await flush();assert(buttons.every(button=>button.attributes['aria-disabled']==='false'));assert.equal(elements.transport.attributes['aria-busy'],'false');
  h.response=()=>Promise.resolve(snapshot(3,1));await elements.pause.onclick();assert.equal(h.playbackCalls().at(-1)[1].action,'resume');
  assert.equal(elements.pause.textContent,'⏸️','command snapshot updates state before unlocking, even when the event is delayed');
  assert.equal(elements.pause.attributes['aria-label'],'Pause playback');
  h.response=()=>Promise.resolve(snapshot(4,1,{paused:true}));await elements.pause.onclick();assert.equal(h.playbackCalls().at(-1)[1].action,'pause');
  h.emit(snapshot(3,1));assert.equal(elements.pause.textContent,'▶️','late event cannot roll back returned state');
  await elements.previous.onclick();assert.equal(h.playbackCalls().at(-1)[1].action,'previous');
  await elements.next.onclick();assert.equal(h.playbackCalls().at(-1)[1].action,'next');
  assert.equal(h.shown.length,1,'playback controls do not create presentations');
});

test('playback failures are visible plain text, survive snapshots, and allow retry',async()=>{
  const h=display(),{elements}=h;await flush();h.ready(snapshot(1,1));await flush();
  h.response=()=>Promise.reject('<failed>');await elements.next.onclick();
  assert.equal(elements['playback-error'].textContent,'Playback failed: <failed>');assert.equal(elements['playback-error'].hidden,false);
  assert.equal(elements.next.disabled,false);assert(h.root.classes.has('controls-visible'));
  h.emit(snapshot(2,1,{paused:true}));assert.equal(elements['playback-error'].textContent,'Playback failed: <failed>');
  h.response=()=>Promise.resolve(snapshot(3,1));await elements.previous.onclick();
  assert.equal(elements['playback-error'].hidden,true);assert.equal(elements['playback-error'].textContent,'');
  assert.equal(h.errors.length,1);
});

test('Channels click and C share one pending request before readiness, while paused, and with a blank board',async()=>{
  const h=display(),{elements,handlers}=h;await flush();
  assert.match(html,/<button id="channels"[^>]*aria-label="Open Channels \(C\)"[^>]*aria-keyshortcuts="C"[^>]*title="Open Channels \(C\)">Channels<\/button>/);
  assert.equal(elements.channels.disabled,false);
  let complete,prevented=0;h.openResponse=()=>new Promise(resolve=>complete=resolve);
  const opening=elements.channels.onclick();
  handlers.keydown({key:'c',preventDefault(){prevented++;}});elements.channels.onclick();
  assert.equal(h.calls.filter(call=>call[0]==='open_controls').length,1);assert.equal(prevented,1);
  assert.equal(elements.channels.attributes['aria-disabled'],'true');assert.equal(elements.channels.disabled,false,'pending request preserves keyboard focus');
  assert.equal(elements.next.disabled,true);assert.equal(h.boards.length,0,'opening before readiness does not create a presentation');
  h.ready(snapshot(1,null,{paused:true}));await flush();
  assert.equal(elements.channels.attributes['aria-disabled'],'true','snapshot cannot release a pending open');assert.equal(elements.pause.textContent,'▶️');
  complete();await opening;assert.equal(elements.channels.attributes['aria-disabled'],'false');
  h.openResponse=()=>Promise.resolve();await handlers.keydown({key:'C',preventDefault(){prevented++;}});
  assert.equal(elements.pause.textContent,'▶️','opening Channels preserves pause state');
  h.emit(snapshot(2,null));await elements.channels.onclick();
  assert.equal(h.calls.filter(call=>call[0]==='open_controls').length,3);assert.equal(h.playbackCalls().length,0);assert.equal(h.shown.length,0);
  for(const modifier of ['repeat','ctrlKey','metaKey','altKey'])handlers.keydown({key:'c',[modifier]:true,preventDefault(){prevented++;}});
  assert.equal(prevented,2);assert.equal(h.calls.filter(call=>call[0]==='open_controls').length,3);
});

test('Channels failures remain plain text across snapshots and playback, and C can retry',async()=>{
  const h=display(),{elements,handlers}=h;await flush();h.ready(snapshot(1,1));await flush();
  h.response=()=>Promise.reject('Playback unavailable');await elements.next.onclick();
  h.openResponse=()=>Promise.reject('<img src=x onerror=alert(1)>');await elements.channels.onclick();
  assert.equal(elements['controls-error'].textContent,'Could not open Channels: <img src=x onerror=alert(1)>');assert.equal(elements['controls-error'].hidden,false);
  assert.equal(elements['playback-error'].textContent,'Playback failed: Playback unavailable','Channels has independent error feedback');
  assert.equal(elements.channels.attributes['aria-disabled'],'false');assert(h.root.classes.has('controls-visible'));
  h.emit(snapshot(2,1,{paused:true}));h.response=()=>Promise.resolve(snapshot(3,1));await elements.previous.onclick();
  assert.equal(elements['controls-error'].hidden,false);assert.equal(elements['playback-error'].hidden,true);
  const playbackCount=h.playbackCalls().length;h.openResponse=()=>Promise.resolve();await handlers.keydown({key:'c',preventDefault(){}});
  assert.equal(elements['controls-error'].hidden,true);assert.equal(elements['controls-error'].textContent,'');
  assert.equal(h.playbackCalls().length,playbackCount);assert.equal(h.errors.length,2);
});

test('Channels completion and shortcut do nothing after closing the display',async()=>{
  const h=display(),{elements,handlers}=h;await flush();
  let complete;h.openResponse=()=>new Promise(resolve=>complete=resolve);
  const opening=elements.channels.onclick();handlers.pagehide();const callCount=h.calls.length;
  complete();await opening;await elements.channels.onclick();handlers.keydown({key:'c',preventDefault(){}});
  assert.equal(h.calls.length,callCount);assert.equal(h.timers.size,0);assert(!h.root.classes.has('controls-visible'));
});

test('hover resets one inactivity timer, leaves immediately, respects credits, and cleans up',async()=>{
  const h=display(),{root,elements}=h;await flush();h.ready(snapshot(1,1,{credit:'A wrapped attribution'}));await flush();
  assert.equal(root.properties['--credit-space'],'36px');
  elements.credit.offsetHeight=48;h.handlers.resize();assert.equal(root.properties['--credit-space'],'64px');
  assert(!root.classes.has('controls-visible'));
  root.listeners.pointerenter();assert(root.classes.has('controls-visible'));assert.equal(h.timers.size,1);assert.equal([...h.timers.values()][0].ms,2500);
  root.listeners.pointermove();root.listeners.pointermove();assert.equal(h.timers.size,1);
  h.finishTimer();assert(!root.classes.has('controls-visible'));assert.equal(h.timers.size,0);
  root.listeners.pointermove();root.listeners.pointerleave();assert(!root.classes.has('controls-visible'));assert.equal(h.timers.size,0);
  root.listeners.pointermove();h.handlers.pagehide();assert.equal(h.timers.size,0);assert(h.stopped());assert(h.disconnected());assert(h.boards[0].destroyed);
  h.shown[0].resolve({status:'settled'});await flush();assert.equal(h.calls.filter(call=>call[0]==='transition_complete').length,0);
  h.emit(snapshot(2,2));elements.next.onclick();root.listeners.pointermove();
  assert.equal(h.shown.length,1);assert.equal(h.playbackCalls().length,0);assert.equal(h.timers.size,0);
});
