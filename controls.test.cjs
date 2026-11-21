const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const vm=require('node:vm');
const html=fs.readFileSync(__dirname+'/controls.html','utf8');
const script=fs.readFileSync(__dirname+'/controls.js','utf8');
const flush=async()=>{for(let i=0;i<10;i++)await Promise.resolve();};
const deferred=()=>{let resolve,reject;const promise=new Promise((yes,no)=>{resolve=yes;reject=no;});return {promise,resolve,reject};};
const channel=(extra={})=>({id:'aircraft',name:'Aircraft',kind:'interrupt',source:'ADSB.lol / VRS',enabled:true,available:true,status:'Ready',detail:'Nearby aircraft observations.',capabilities:{toggle:true,testAction:'test_aircraft',history:true},...extra});
const entry=(index=0,extra={})=>({
  firstSeenAtMs:Date.UTC(2026,9,12,16,index),lastSeenAtMs:Date.UTC(2026,9,12,16,index,30),
  observation:{eventId:'aircraft:'+index,observedAtMs:Date.UTC(2026,9,12,16,index,30),timezone:'America/New_York',callsign:'TEST'+index,registration:null,aircraftType:'B738',source:'ADSB.lol',category:'A3',latitude:42,longitude:-71,distanceNm:12.5,altitudeFt:32000,altitudeDatum:'barometric',groundspeedKnots:400,trackDegrees:90,listedRoute:{origin:'BOS',destination:'LAX'}},
  card:{parts:[{lines:['LATEST CARD '+index]}]},shownAtMs:null,shownObservation:null,shownCard:null,...extra
});
const day=(date,entries=[])=>({formatVersion:1,date,entries,totalCount:entries.length,shownCount:entries.filter(value=>value.shownAtMs!=null).length,notShownCount:entries.filter(value=>value.shownAtMs==null).length});

function controls(options={}){
  class Element {
    constructor(tag='div'){this.tagName=tag;this.children=[];this.dataset={};this.disabled=false;this.hidden=false;this.value='';this.open=false;this._text='';}
    set textContent(value){this.children=[];this._text=String(value);}
    get textContent(){return this._text+this.children.map(child=>typeof child==='string'?child:child.textContent).join('');}
    set innerHTML(value){throw new Error('Provider content must never use innerHTML: '+value);}
    append(...children){this.children.push(...children);}
    replaceChildren(...children){this.children=[...children];this._text='';this.replacements=(this.replacements??0)+1;}
    querySelector(selector){return this.querySelectorAll(selector)[0]??null;}
    querySelectorAll(selector){return this.children.flatMap(child=>typeof child==='string'?[]:[...(child.tagName===selector?[child]:[]),...child.querySelectorAll(selector)]);}
  }
  const elements=Object.fromEntries(Array.from(html.matchAll(/<([a-z]+)\b([^>]*\bid="([^"]+)"[^>]*)>/g),match=>{
    const node=new Element(match[1]);node.disabled=/\bdisabled\b/.test(match[2]);node.hidden=/\bhidden\b/.test(match[2]);return [match[3],node];
  }));
  const buttons=Array.from(html.matchAll(/<button([^>]*data-action="([^"]+)"[^>]*)>/g),match=>{
    const id=match[1].match(/id="([^"]+)"/),node=id?elements[id[1]]:new Element('button');node.dataset.action=match[2];node.disabled=true;return node;
  });
  const state={paused:false,postalCode:'00000',historyDate:'2026-10-12',channels:[channel()],diagnostics:[],providers:[],...options.state};
  const calls=[],errors=[],handlers={};let listener,stopped=false;
  const h={elements,buttons,state,calls,errors,handlers,
    historyResponse:options.history??(date=>Promise.resolve(day(date))),
    exportResponse:options.export??(date=>Promise.resolve('/saved/history/'+date+'.json')),
    controlResponse:()=>Promise.resolve(),stateResponse:()=>Promise.resolve(state)};
  vm.runInNewContext(script,{
    URL,Intl,Date,console:{error:error=>errors.push(error)},
    document:{getElementById:id=>elements[id],createElement:tag=>new Element(tag),createTextNode:text=>String(text),querySelectorAll:selector=>{
      if(selector==='[data-action]')return buttons;
      if(selector==='[data-action],#channels input')return [...buttons,...elements.channels.querySelectorAll('input')];
      throw new Error('Unexpected control selector: '+selector);
    }},
    window:{addEventListener(name,callback){handlers[name]=callback;},__TAURI__:{
      event:{listen(name,callback){listener=callback;return Promise.resolve(()=>stopped=true);}},
      core:{invoke(name,args){calls.push([name,args]);
        if(name==='control_state')return h.stateResponse();
        if(name==='control')return h.controlResponse(args);
        if(name==='aircraft_history')return h.historyResponse(args.date);
        if(name==='export_aircraft_history')return h.exportResponse(args.date);
        throw new Error('Unexpected command: '+name);
      }}
    }}
  });
  return Object.assign(h,{
    emit:()=>listener(),stopped:()=>stopped,commandCalls:name=>calls.filter(call=>call[0]===name),
    selectDate(date){elements['history-date'].value=date;elements['history-date'].oninput();},
    load:()=>elements['history-load'].onclick(),export:()=>elements['history-export'].onclick(),
    toggles:()=>elements.channels.querySelectorAll('input'),testButtons:()=>elements['test-actions'].children,
    entries:()=>elements['history-entries'].children,
    expand(index){const details=elements['history-entries'].children[index].children[0];details.open=true;details.ontoggle();return details;}
  });
}

test('channels use backend names, sources, statuses and capabilities without channel-specific UI rules',async()=>{
  const h=controls({state:{channels:[
    channel({id:'unrelated_internal_id',name:'Unbuilt <feed>',kind:'rotation',source:'<Source & company>',enabled:false,available:false,status:'Not implemented',detail:'An adapter has not been added.',capabilities:{toggle:false,testAction:null,history:false}}),
    channel({id:'custom_feed_17',name:'Ocean <img src=x onerror=alert(1)>',source:'Custom observations',available:false,status:'Waiting for data',detail:'The first response has not arrived.',capabilities:{toggle:true,testAction:'sample_custom_17',history:false}})
  ]}});await flush();
  assert.equal(h.elements.channels.children.length,2,'unsupported channels stay visible');
  assert.equal(h.elements.channels.children[0].textContent,'Unbuilt <feed><Source & company>Not implementedAn adapter has not been added.');
  assert.match(h.elements.channels.children[1].textContent,/Ocean <img src=x onerror=alert\(1\)>Custom observationsWaiting for dataThe first response has not arrived\./);
  assert.doesNotMatch(h.elements.channels.textContent,/unrelated internal id|custom feed 17|Unavailable/);
  assert.equal(h.toggles()[0].disabled,true);assert.equal(h.toggles()[0].checked,false);
  assert.equal(h.toggles()[1].disabled,false);assert.equal(h.toggles()[1].checked,true);
  h.toggles()[0].checked=true;await h.toggles()[0].onchange();assert.equal(h.commandCalls('control').length,0);
  h.toggles()[1].checked=false;await h.toggles()[1].onchange();await flush();
  assert.equal(h.commandCalls('control')[0][1].action,'toggle');assert.equal(h.commandCalls('control')[0][1].channelId,'custom_feed_17');assert.equal(h.commandCalls('control')[0][1].enabled,false);
  assert.equal(h.elements['test-interruptions'].hidden,false);assert.equal(h.testButtons().length,1);
  assert.equal(h.testButtons()[0].textContent,'Test Ocean <img src=x onerror=alert(1)>');
  await h.testButtons()[0].onclick();await flush();
  assert.equal(h.commandCalls('control')[1][1].action,'sample_custom_17');assert.equal(h.commandCalls('control')[1][1].channelId,null);
  assert.equal(h.elements['aircraft-history'].hidden,true);assert.equal(h.commandCalls('aircraft_history').length,0);
  assert.match(html,/Configured feeds and their current capabilities/);assert.doesNotMatch(html,/data-action="test_aircraft"|data-action="test_space"/);
});

test('busy state and failed refreshes never enable unsupported toggles or lose dynamic test actions',async()=>{
  const pending=deferred();
  const h=controls({state:{channels:[
    channel({id:'supported',name:'Supported',capabilities:{toggle:true,testAction:'backend_sample',history:false}}),
    channel({id:'unsupported',name:'Unsupported',capabilities:{toggle:false,testAction:null,history:false}})
  ]}});await flush();
  h.controlResponse=()=>pending.promise;
  const action=h.testButtons()[0].onclick();
  assert(h.buttons.every(button=>button.disabled));assert(h.testButtons().every(button=>button.disabled));assert(h.toggles().every(input=>input.disabled));
  h.state.channels[0].status='Waiting for data';h.emit();await flush();
  assert.match(h.elements.channels.children[0].textContent,/Waiting for data/);
  assert(h.testButtons().every(button=>button.disabled));assert(h.toggles().every(input=>input.disabled));
  h.stateResponse=()=>Promise.reject('Refresh failed');pending.reject('Action failed');await action;await flush();
  assert.equal(h.elements.status.textContent,'Action failed');
  assert(h.buttons.every(button=>!button.disabled));assert.equal(h.testButtons()[0].disabled,false);
  assert.equal(h.toggles()[0].disabled,false);assert.equal(h.toggles()[1].disabled,true);
  await h.toggles()[1].onchange();assert.equal(h.commandCalls('control').length,1);
  h.stateResponse=()=>Promise.resolve(h.state);h.state.channels[0].capabilities={toggle:false,testAction:null,history:false};
  h.emit();await flush();
  assert(h.toggles().every(input=>input.disabled));assert.equal(h.testButtons().length,0);assert.equal(h.elements['test-interruptions'].hidden,true);
});

test('unchanged test capabilities retain their button nodes across snapshots and label changes',async()=>{
  const h=controls();await flush();
  const button=h.testButtons()[0],replacements=h.elements['test-actions'].replacements;
  h.emit();await flush();
  assert.equal(h.testButtons()[0],button);assert.equal(h.elements['test-actions'].replacements,replacements,'the focused button is not detached');
  h.state.channels[0].name='Renamed aircraft';h.emit();await flush();
  assert.equal(h.testButtons()[0],button);assert.equal(button.textContent,'Test Renamed aircraft');
  assert.equal(h.elements['test-actions'].replacements,replacements);
});

test('a newer failed snapshot cannot strand controls disabled after an action completes',async()=>{
  const pending=deferred(),stale=deferred();let refreshes=0;
  const h=controls({state:{channels:[channel(),channel({id:'unsupported',capabilities:{toggle:false,testAction:null,history:false}})]}});await flush();
  h.controlResponse=()=>pending.promise;const action=h.buttons.find(button=>button.dataset.action==='next').onclick();
  h.stateResponse=()=>++refreshes===1?stale.promise:Promise.reject('Newer refresh failed');
  pending.resolve();await action;
  assert(h.buttons.every(button=>button.disabled));
  h.emit();await flush();
  assert(h.buttons.every(button=>!button.disabled));assert.equal(h.testButtons()[0].disabled,false);
  assert.equal(h.toggles()[0].disabled,false);assert.equal(h.toggles()[1].disabled,true);
  stale.resolve(h.state);await flush();
  assert(h.buttons.every(button=>!button.disabled));assert.equal(h.toggles()[1].disabled,true);
});

test('history is capability-gated even for disabled channels and ignores loads after capability removal',async()=>{
  const loading=deferred();const h=controls({state:{channels:[channel({capabilities:{toggle:false,testAction:null}})]},history:()=>loading.promise});await flush();
  assert.equal(h.elements['aircraft-history'].hidden,true);assert.equal(h.elements['test-interruptions'].hidden,true);
  assert.equal(h.elements['history-date'].disabled,true);assert.equal(h.elements['history-load'].disabled,true);assert.equal(h.elements['history-export'].disabled,true);
  h.selectDate('2026-10-12');await h.load();await h.export();
  assert.equal(h.commandCalls('aircraft_history').length,0);assert.equal(h.commandCalls('export_aircraft_history').length,0);
  h.state.channels=[channel({id:'archived_disabled_feed',enabled:false,capabilities:{toggle:false,testAction:null,history:true}})];h.emit();await flush();
  assert.equal(h.elements['aircraft-history'].hidden,false);assert.equal(h.elements['history-date'].disabled,false);assert.equal(h.elements['history-load'].disabled,true);
  assert.equal(h.commandCalls('aircraft_history').length,1,'an archive remains accessible when its feed is disabled');
  h.state.channels=[channel({capabilities:undefined})];h.emit();await flush();
  assert.equal(h.toggles()[0].disabled,true);assert.equal(h.testButtons().length,0);assert.equal(h.elements['aircraft-history'].hidden,true);
  loading.resolve(day('2026-10-12',[entry()]));await flush();
  assert.equal(h.entries().length,0);assert.equal(h.elements['history-export'].disabled,true);
  await h.load();await h.export();assert.equal(h.commandCalls('aircraft_history').length,1);assert.equal(h.commandCalls('export_aircraft_history').length,0);
});

test('history uses the backend local date, loads once, and preserves manual selection across snapshots',async()=>{
  const h=controls({history:date=>Promise.resolve(day(date,[entry()]))});await flush();
  assert.equal(h.elements['history-date'].value,'2026-10-12');
  assert.equal(h.commandCalls('aircraft_history').length,1);assert.equal(h.commandCalls('aircraft_history')[0][1].date,'2026-10-12');
  assert.match(h.elements['history-summary'].textContent,/1 qualifying entries · 0 shown · 1 not shown/);
  assert.equal(h.elements['history-export'].disabled,false);
  h.emit();h.emit();await flush();assert.equal(h.commandCalls('aircraft_history').length,1);
  h.selectDate('2026-10-11');assert.equal(h.entries().length,0);assert.equal(h.elements['history-export'].disabled,true);
  h.state.historyDate='2026-10-13';h.emit();await flush();assert.equal(h.elements['history-date'].value,'2026-10-11');
  assert.equal(h.commandCalls('aircraft_history').length,1);
  await h.load();assert.equal(h.commandCalls('aircraft_history').length,2);assert.equal(h.commandCalls('aircraft_history')[1][1].date,'2026-10-11');
  await h.load();assert.equal(h.commandCalls('aircraft_history').length,3,'manual load refreshes the selected day');
});

test('history waits for a valid backend date with a usable picker, then loads the default once',async()=>{
  const h=controls({state:{historyDate:null}});await flush();
  assert.equal(h.elements['history-date'].value,'');assert.equal(h.elements['history-date'].disabled,false);
  assert.equal(h.elements['history-load'].disabled,true);assert.equal(h.elements['history-export'].disabled,true);
  h.emit();await flush();assert.equal(h.commandCalls('aircraft_history').length,0);
  h.state.historyDate='2026-10-12';h.emit();await flush();
  assert.equal(h.elements['history-date'].value,'2026-10-12');
  assert.equal(h.commandCalls('aircraft_history').length,1);assert.equal(h.commandCalls('aircraft_history')[0][1].date,'2026-10-12');
  h.state.historyDate='2026-10-13';h.emit();await flush();
  assert.equal(h.elements['history-date'].value,'2026-10-12');assert.equal(h.commandCalls('aircraft_history').length,1);
});

test('a manual history date chosen before location resolves is preserved and can be loaded',async()=>{
  const h=controls({state:{historyDate:null}});await flush();
  h.selectDate('2026-10-11');assert.equal(h.elements['history-load'].disabled,false);
  await h.load();assert.equal(h.commandCalls('aircraft_history').length,1);
  assert.equal(h.commandCalls('aircraft_history')[0][1].date,'2026-10-11');
  h.state.historyDate='2026-10-12';h.emit();await flush();
  assert.equal(h.elements['history-date'].value,'2026-10-11');assert.equal(h.commandCalls('aircraft_history').length,1);
  assert.equal(h.elements['history-export'].disabled,false);assert.equal(h.elements['history-status'].textContent,'No qualifying aircraft entries were saved for this day.');
});

test('stale history responses and failures cannot replace the selected day or release its pending load',async()=>{
  const first=deferred(),second=deferred(),third=deferred();
  const h=controls({history:date=>date==='2026-10-12'?first.promise:date==='2026-10-11'?second.promise:third.promise});await flush();
  h.selectDate('2026-10-11');const loadingSecond=h.load();
  first.resolve(day('2026-10-12',[entry(12)]));await flush();
  assert.equal(h.entries().length,0);assert.equal(h.elements['history-load'].disabled,true);assert.equal(h.elements['history-export'].disabled,true);
  second.resolve(day('2026-10-11',[entry(11)]));await loadingSecond;
  assert.match(h.entries()[0].textContent,/TEST11/);assert.equal(h.elements['history-load'].disabled,false);
  h.selectDate('2026-10-10');const loadingThird=h.load();
  h.selectDate('2026-10-09');h.historyResponse=date=>Promise.resolve(day(date,[entry(9)]));await h.load();
  third.reject('<stale failure>');await loadingThird;
  assert.match(h.entries()[0].textContent,/TEST9/);assert.equal(h.elements['history-date'].value,'2026-10-09');
  assert.equal(h.elements['history-status'].textContent,'Loaded saved history.');assert.equal(h.errors.length,0);
});

test('invalid dates and failed or malformed loads cannot export stale history, and retry recovers',async()=>{
  const h=controls({history:date=>Promise.resolve(day(date,[entry()]))});await flush();
  for(const date of ['', '2026-02-30','2026-13-01','12/10/2026','2026-1-2']){
    h.selectDate(date);await h.load();await h.export();
    assert.equal(h.elements['history-load'].disabled,true);assert.equal(h.elements['history-export'].disabled,true);
  }
  assert.equal(h.commandCalls('aircraft_history').length,1);assert.equal(h.commandCalls('export_aircraft_history').length,0);
  h.selectDate('2026-10-10');h.historyResponse=()=>Promise.reject('<load failed>');await h.load();
  assert.equal(h.elements['history-status'].textContent,'Could not load history: <load failed>');assert.equal(h.elements['history-load'].disabled,false);
  await h.export();assert.equal(h.commandCalls('export_aircraft_history').length,0);
  for(const bad of [{...day('2026-10-10'),formatVersion:2},day('2026-10-09'),{...day('2026-10-10'),totalCount:1},{...day('2026-10-10'),entries:[null]}]){
    h.historyResponse=()=>Promise.resolve(bad);await h.load();assert.equal(h.entries().length,0);assert.equal(h.elements['history-export'].disabled,true);
  }
  h.historyResponse=date=>Promise.resolve(day(date));await h.load();
  assert.equal(h.elements['history-status'].textContent,'No qualifying aircraft entries were saved for this day.');assert.equal(h.elements['history-export'].disabled,false);
});

test('history pages all entries and safely reveals complete observed and shown records only on expansion',async()=>{
  const entries=Array.from({length:101},(_,index)=>entry(index));
  entries[100]=entry(100,{firstSeenAtMs:Date.UTC(2026,9,12,23),lastSeenAtMs:'invalid',
    observation:{...entry().observation,callsign:'<img src=x onerror=alert(1)>',observedAtMs:Infinity,timezone:'Not/AZone',listedRoute:null},
    card:{parts:[{lines:['<LATEST>','SECOND LINE']},{lines:['PART TWO']}]},shownAtMs:0,
    shownObservation:{...entry().observation,listedRoute:{origin:'<BOS>',destination:'LAX'}},shownCard:{parts:[{lines:['ACTUALLY SHOWN']}]}});
  const h=controls({history:date=>Promise.resolve(day(date,entries))});await flush();
  assert.equal(h.entries().length,50);assert.match(h.entries()[0].textContent,/<img src=x onerror=alert\(1\)>Shown/);
  assert.match(h.entries()[0].textContent,/LISTED route: Unknown/);assert.equal(h.entries()[0].querySelectorAll('pre').length,0);
  const details=h.expand(0);
  assert.match(details.textContent,/Last seen Unknown/);assert.match(details.textContent,/Observed Unknown/);
  assert.match(details.textContent,/Part 1\n<LATEST>\nSECOND LINE\n\nPart 2\nPART TWO/);
  assert.match(details.textContent,/Shown on board.*LISTED route: <BOS> → LAXACTUALLY SHOWN/);
  const raw=details.querySelectorAll('details')[0];raw.open=true;raw.ontoggle();
  assert.equal(raw.querySelector('pre').textContent,JSON.stringify(entries[100],null,2));
  details.ontoggle();raw.ontoggle();assert.equal(details.querySelectorAll('pre').length,3,'opening again does not duplicate full entry data');
  assert.match(h.entries()[1].textContent,/Not shown/);
  h.elements['history-more'].onclick();assert.equal(h.entries().length,100);assert.equal(h.elements['history-more'].textContent,'Load 1 more');
  h.elements['history-more'].onclick();assert.equal(h.entries().length,101);assert.equal(h.elements['history-more'].hidden,true);
  assert.match(h.elements['history-summary'].textContent,/101 qualifying entries · 1 shown · 100 not shown · 101 listed/);
  await h.load();assert.equal(h.entries().length,50);assert.equal(h.entries()[0].querySelectorAll('pre').length,0);
});

test('native JSON export serializes requests, reports paths as text, and stays independent of playback',async()=>{
  const exporting=deferred();const h=controls({history:date=>Promise.resolve(day(date,[entry()])),export:()=>exporting.promise});await flush();
  const pending=h.export();await h.export();assert.equal(h.commandCalls('export_aircraft_history').length,1);
  assert.equal(h.commandCalls('export_aircraft_history')[0][1].date,'2026-10-12');
  assert.equal(h.elements['history-date'].disabled,true);assert.equal(h.elements['history-load'].disabled,true);assert.equal(h.elements['history-export'].disabled,true);
  assert(h.buttons.every(button=>!button.disabled));
  const next=h.buttons.find(button=>button.dataset.action==='next');await next.onclick();await flush();
  assert.equal(h.elements['history-export'].disabled,true,'playback refresh cannot release export');
  assert.equal(h.commandCalls('aircraft_history').length,1,'playback does not reload history');
  exporting.resolve('/saved/<literal>/2026-10-12.json');await pending;
  assert.equal(h.elements['history-status'].textContent,'JSON saved to /saved/<literal>/2026-10-12.json');assert.equal(h.elements['history-date'].disabled,false);
  h.exportResponse=()=>Promise.reject('<export failed>');await h.export();
  assert.equal(h.elements['history-status'].textContent,'Could not export history: <export failed>');assert.equal(h.elements['history-export'].disabled,false);
  h.emit();await flush();assert.match(h.elements['history-status'].textContent,/<export failed>/);
  const stale=deferred();h.exportResponse=()=>stale.promise;const staleExport=h.export();h.selectDate('2026-10-11');stale.resolve('/saved/2026-10-12.json');await staleExport;
  assert.equal(h.elements['history-status'].textContent,'Load this day to view saved history.');assert.equal(h.elements['history-export'].disabled,true);
});

test('pending history survives playback failures and ignores completion after closing controls',async()=>{
  const loading=deferred();const h=controls({history:()=>loading.promise});await flush();
  h.controlResponse=()=>Promise.reject('Playback failed');h.stateResponse=()=>Promise.reject('Refresh failed');
  await h.buttons.find(button=>button.dataset.action==='next').onclick();await flush();
  assert.equal(h.elements['history-load'].disabled,true);assert.equal(h.elements['history-export'].disabled,true);assert.equal(h.elements['history-date'].disabled,false);
  assert.equal(h.elements['history-status'].textContent,'Loading saved history…');assert(h.buttons.every(button=>!button.disabled));
  h.handlers.pagehide();assert(h.stopped());const calls=h.calls.length;
  loading.resolve(day('2026-10-12',[entry()]));await flush();h.emit();await h.load();await h.export();
  assert.equal(h.calls.length,calls);assert.equal(h.entries().length,0);assert.equal(h.elements['history-export'].disabled,true);
});
