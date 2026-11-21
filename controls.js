(()=>{
  'use strict';
  const el=id=>document.getElementById(id),status=el('status'),native=window.__TAURI__;
  if(!native){status.textContent='Open controls from the Flappy Board desktop app.';return;}
  const invoke=native.core.invoke,buttons=Array.from(document.querySelectorAll('[data-action]'));
  let busy=false,request=0,unlisten,actionError=null,disposed=false,controlsReady=false,channelToggles=[],testButtons=[];
  const historyDate=el('history-date'),historyLoad=el('history-load'),historyExport=el('history-export'),historyMore=el('history-more');
  let historyAvailable=false,historyInitialized=false,historyRequest=0,historyLoading=false,historyExporting=false,history=null,historyVisible=0;
  const validDate=value=>/^\d{4}-\d{2}-\d{2}$/.test(value)&&Number.isFinite(new Date(value+'T00:00:00Z').getTime())&&new Date(value+'T00:00:00Z').toISOString().slice(0,10)===value;
  const shown=entry=>entry.shownAtMs!==null&&entry.shownAtMs!==undefined;
  const text=value=>typeof value==='string'&&value.trim()?value.trim():null;
  function time(value,timezone){
    if(!Number.isSafeInteger(value)||!Number.isFinite(new Date(value).getTime()))return 'Unknown';
    const date=new Date(value);
    try{return new Intl.DateTimeFormat(undefined,{month:'short',day:'numeric',hour:'2-digit',minute:'2-digit',second:'2-digit',timeZoneName:'short',timeZone:text(timezone)??'UTC'}).format(date);}
    catch{return date.toISOString();}
  }
  function route(observation){
    const value=observation?.listedRoute;
    return 'LISTED route: '+(value?(text(value.origin)??'Unknown')+' → '+(text(value.destination)??'Unknown'):'Unknown');
  }
  function historyButtons(){
    if(!historyDate)return;
    historyDate.disabled=disposed||!historyAvailable||historyExporting;
    historyLoad.disabled=disposed||!historyAvailable||historyLoading||historyExporting||!validDate(historyDate.value);
    historyExport.disabled=disposed||!historyAvailable||historyLoading||historyExporting||!history||history.date!==historyDate.value;
    historyMore.disabled=disposed||!historyAvailable||historyLoading||historyExporting;
  }
  function historySummary(){
    el('history-summary').textContent=history?`${history.totalCount} qualifying entries · ${history.shownCount} shown · ${history.notShownCount} not shown · ${historyVisible} listed, newest first`:'';
    historyMore.hidden=!history||historyVisible>=history.entries.length;
    if(history)historyMore.textContent='Load '+Math.min(50,history.entries.length-historyVisible)+' more';
  }
  function addText(parent,tag,value,className=''){
    const node=document.createElement(tag);node.textContent=value;node.className=className;parent.append(node);return node;
  }
  function cardText(card){
    if(!Array.isArray(card?.parts)||!card.parts.length)return 'No saved card.';
    return card.parts.map((part,index)=>(card.parts.length>1?'Part '+(index+1)+'\n':'')+(Array.isArray(part?.lines)?part.lines.join('\n'):'No saved card.')).join('\n\n');
  }
  function historyEntry(entry){
    const item=document.createElement('li'),details=document.createElement('details'),summary=document.createElement('summary'),observation=entry.observation??{};
    item.className='history-entry';
    addText(summary,'strong',text(observation.callsign)??text(observation.registration)??text(observation.eventId)??'Unknown aircraft');
    addText(summary,'span',shown(entry)?'Shown':'Not shown','history-marker');
    addText(summary,'small','First seen '+time(entry.firstSeenAtMs,observation.timezone));
    addText(summary,'small',route(observation));
    details.append(summary);item.append(details);
    let expanded=false;
    details.ontoggle=()=>{
      if(!details.open||expanded)return;
      expanded=true;
      addText(details,'p','Last seen '+time(entry.lastSeenAtMs,observation.timezone));
      addText(details,'h3','Latest saved observation');
      addText(details,'p','Observed '+time(observation.observedAtMs,observation.timezone)+' · '+route(observation));
      addText(details,'pre',cardText(entry.card));
      if(shown(entry)){
        const displayed=entry.shownObservation??{};
        addText(details,'h3','Shown on board');
        addText(details,'p',time(entry.shownAtMs,displayed.timezone??observation.timezone)+' · '+route(displayed));
        addText(details,'pre',cardText(entry.shownCard));
      }
      const raw=document.createElement('details');raw.className='history-raw';
      addText(raw,'summary','Full entry data (JSON)');
      raw.ontoggle=()=>{if(raw.open&&!raw.querySelector('pre'))addText(raw,'pre',JSON.stringify(entry,null,2));};
      details.append(raw);
    };
    return item;
  }
  function moreHistory(){
    if(disposed||!historyAvailable||!history||history.date!==historyDate.value)return;
    const end=Math.min(historyVisible+50,history.entries.length);
    el('history-entries').append(...history.entries.slice(historyVisible,end).map(historyEntry));
    historyVisible=end;historySummary();
  }
  function changeHistoryDate(){
    if(disposed||!historyAvailable)return;
    historyInitialized=true;
    ++historyRequest;historyLoading=false;history=null;historyVisible=0;
    el('history-entries').replaceChildren();historySummary();historyButtons();
    el('history-status').textContent=validDate(historyDate.value)?'Load this day to view saved history.':'Choose a valid day.';
  }
  async function loadHistory(){
    if(disposed||!historyAvailable||historyLoading||historyExporting)return;
    const date=historyDate.value,current=++historyRequest;
    history=null;historyVisible=0;el('history-entries').replaceChildren();historySummary();
    if(!validDate(date)){el('history-status').textContent='Choose a valid day.';historyButtons();return;}
    historyLoading=true;historyButtons();el('history-status').textContent='Loading saved history…';
    try{
      const result=await invoke('aircraft_history',{date});
      if(disposed||current!==historyRequest||date!==historyDate.value)return;
      if(result?.formatVersion!==1||result.date!==date||!Array.isArray(result.entries)||!result.entries.every(entry=>entry&&typeof entry==='object'&&!Array.isArray(entry)&&(entry.shownAtMs==null||Number.isSafeInteger(entry.shownAtMs))))throw new Error('Invalid history data for this day.');
      const shownCount=result.entries.filter(shown).length;
      if(result.totalCount!==result.entries.length||result.shownCount!==shownCount||result.notShownCount!==result.entries.length-shownCount)throw new Error('History counts do not match its entries.');
      history={...result,entries:[...result.entries].sort((a,b)=>(Number.isSafeInteger(b.firstSeenAtMs)?b.firstSeenAtMs:0)-(Number.isSafeInteger(a.firstSeenAtMs)?a.firstSeenAtMs:0))};
      moreHistory();el('history-status').textContent=history.entries.length?'Loaded saved history.':'No qualifying aircraft entries were saved for this day.';
    }catch(error){
      if(disposed||current!==historyRequest||date!==historyDate.value)return;
      history=null;historyVisible=0;el('history-entries').replaceChildren();historySummary();
      console.error(error);el('history-status').textContent='Could not load history: '+String(error);
    }finally{
      if(!disposed&&current===historyRequest){historyLoading=false;historyButtons();}
    }
  }
  async function exportHistory(){
    if(disposed||!historyAvailable||historyLoading||historyExporting||!history||history.date!==historyDate.value)return;
    const date=history.date,current=historyRequest;
    historyExporting=true;historyButtons();el('history-status').textContent='Exporting JSON…';
    try{
      const path=await invoke('export_aircraft_history',{date});
      if(disposed||current!==historyRequest||date!==historyDate.value)return;
      if(typeof path!=='string'||!path.trim())throw new Error('No export path was returned.');
      el('history-status').textContent='JSON saved to '+path;
    }catch(error){
      if(disposed||current!==historyRequest||date!==historyDate.value)return;
      console.error(error);el('history-status').textContent='Could not export history: '+String(error);
    }finally{historyExporting=false;if(!disposed)historyButtons();}
  }
  function initializeHistory(date){
    if(!historyDate||!historyAvailable||historyInitialized||disposed||!validDate(date))return;
    historyInitialized=true;historyDate.value=date;loadHistory();
  }
  if(historyDate){historyDate.oninput=historyDate.onchange=changeHistoryDate;historyLoad.onclick=loadHistory;historyExport.onclick=exportHistory;historyMore.onclick=moreHistory;historyButtons();el('history-status').textContent='Choose a day to load saved history.';}
  function controlButtons(){
    [...buttons,...testButtons].forEach(button=>button.disabled=disposed||busy||!controlsReady);
    channelToggles.forEach(({checkbox,toggle})=>checkbox.disabled=disposed||busy||!toggle);
  }
  function renderChannels(channels){
    const previousTests=new Map(testButtons.map(button=>[button.dataset.channelId,button]));
    channelToggles=[];testButtons=[];
    el('channels').replaceChildren(...channels.map(channel=>{
      const label=document.createElement('label'),checkbox=document.createElement('input'),copy=document.createElement('span');
      label.className='channel';copy.className='channel-copy';checkbox.type='checkbox';checkbox.checked=channel.enabled;
      channelToggles.push({checkbox,toggle:channel.capabilities?.toggle===true});
      addText(copy,'strong',channel.name??'');
      addText(copy,'small',channel.source??'');
      addText(copy,'small',channel.status??'','channel-status');
      addText(copy,'small',channel.detail??'');
      checkbox.onchange=()=>{if(!checkbox.disabled)return control('toggle',channel.id,checkbox.checked);};
      label.append(checkbox,copy);
      const action=channel.capabilities?.testAction;
      if(text(action)){
        const button=previousTests.get(channel.id)??document.createElement('button');
        button.dataset.channelId=channel.id;button.dataset.action=action;button.textContent='Test '+(channel.name??'');
        button.onclick=()=>{if(!button.disabled)return control(action);};testButtons.push(button);
      }
      return label;
    }));
    const actions=el('test-actions');
    if(actions.children.length!==testButtons.length||testButtons.some((button,index)=>actions.children[index]!==button))actions.replaceChildren(...testButtons);
    el('test-interruptions').hidden=!testButtons.length;
    const available=channels.some(channel=>channel.capabilities?.history===true);
    if(historyAvailable&&!available){
      ++historyRequest;historyLoading=false;history=null;historyVisible=0;
      el('history-entries').replaceChildren();historySummary();
      el('history-status').textContent='Choose a day to load saved history.';
    }
    historyAvailable=available;el('aircraft-history').hidden=!available;historyButtons();
    controlButtons();
  }
  async function refresh(){
    if(disposed)return;
    const current=++request;let state;
    try{state=await invoke('control_state');}
    catch(error){if(!disposed&&current===request)controlButtons();throw error;}
    if(disposed||current!==request)return;
    status.textContent=actionError??(state.paused?'Playback paused':'Playback active');
    el('pause').textContent=state.paused?'Resume':'Pause';el('pause').dataset.action=state.paused?'resume':'pause';
    controlsReady=true;
    el('postal').textContent=state.postalCode;
    renderChannels(state.channels??[]);
    el('diagnostics').replaceChildren(...(state.diagnostics.length?state.diagnostics:['No issues reported.']).map(message=>{
      const item=document.createElement('li');item.textContent=message;return item;
    }));
    el('providers').replaceChildren(...(state.providers??[]).map(provider=>{
      const item=document.createElement('li'),link=document.createElement('a');
      link.textContent=provider.name;
      try{const url=new URL(provider.url);if(url.protocol==='https:'){link.href=url.href;link.target='_blank';link.rel='noopener noreferrer';}}catch{}
      item.append(link,document.createTextNode(' — '+provider.attribution));
      if(Number.isFinite(provider.intervalSeconds)&&provider.intervalSeconds>0&&Number.isSafeInteger(provider.requestsUsed)&&Number.isSafeInteger(provider.maxRequestsPerDay)){
        const usage=document.createElement('small'),seconds=provider.intervalSeconds;
        usage.textContent='Every '+(seconds<60?seconds+' sec':seconds/60+' min')+' · '+provider.requestsUsed+' / '+provider.maxRequestsPerDay+' requests in the last 24h';
        item.append(document.createElement('br'),usage);
      }
      return item;
    }));
    initializeHistory(state.historyDate);
  }
  async function control(action,channelId=null,enabled=null){
    if(busy||disposed)return;
    busy=true;controlButtons();
    try{await invoke('control',{action,channelId,enabled});actionError=null;}
    catch(error){console.error(error);actionError=String(error);status.textContent=actionError;}
    finally{busy=false;if(!disposed)refresh().catch(error=>{console.error(error);status.textContent=actionError??'Could not refresh controls.';controlButtons();});}
  }
  buttons.forEach(button=>button.onclick=()=>control(button.dataset.action));
  native.event.listen('board-snapshot',()=>refresh().catch(error=>console.error(error))).then(stop=>{
    if(disposed){stop();return;}
    unlisten=stop;return refresh();
  }).catch(error=>{if(!disposed){status.textContent='Controls connection failed.';console.error(error);}});
  window.addEventListener('pagehide',()=>{disposed=true;++request;++historyRequest;unlisten?.();},{once:true});
})();
