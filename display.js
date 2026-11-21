/* The native backend owns content, playback, and dwell timing. */
(()=>{
  'use strict';
  const host=document.getElementById('display'),stage=document.getElementById('stage'),demo=document.getElementById('demo'),credit=document.getElementById('credit'),status=document.getElementById('status');
  const native=window.__TAURI__;
  if(!native){status.textContent='Open this display in the Flappy Board desktop app.';return;}
  const invoke=native.core.invoke,root=document.documentElement,transport=document.getElementById('transport'),pause=document.getElementById('pause'),playbackError=document.getElementById('playback-error');
  const channels=document.getElementById('channels'),controlsError=document.getElementById('controls-error');
  const buttons=['previous','pause','next'].map(id=>document.getElementById(id));
  let board,revision=-1,lastSequence=-1,activeSequence=null,unlisten,paused=false,busy=false,controlsBusy=false,ready=false,hideTimer,disposed=false;
  function fit(){const reserved=credit.hidden?0:Math.max(30,credit.offsetHeight+16);root.style.setProperty('--credit-space',reserved+'px');stage.style.setProperty('--credit-space',reserved+'px');stage.style.setProperty('--scale',Math.min(1,(window.innerHeight-reserved)/Math.max(1,host.offsetHeight)));}
  function hideControls(){clearTimeout(hideTimer);root.classList.remove('controls-visible');}
  function revealControls(){if(disposed)return;clearTimeout(hideTimer);root.classList.add('controls-visible');hideTimer=setTimeout(hideControls,2500);}
  function updateButtons(){buttons.forEach(button=>{button.disabled=!ready;button.setAttribute('aria-disabled',String(busy||!ready));});channels.setAttribute('aria-disabled',String(controlsBusy));transport.setAttribute('aria-busy',String(busy||controlsBusy));}
  async function playback(action){
    if(busy||!ready||disposed)return;
    busy=true;updateButtons();revealControls();
    try{show(await invoke('playback',{action}));playbackError.textContent='';playbackError.hidden=true;}
    catch(error){console.error(error);playbackError.textContent='Playback failed: '+String(error);playbackError.hidden=false;}
    finally{busy=false;updateButtons();revealControls();}
  }
  async function openControls(){
    if(controlsBusy||disposed)return;
    controlsBusy=true;updateButtons();revealControls();
    try{await invoke('open_controls');if(!disposed){controlsError.textContent='';controlsError.hidden=true;}}
    catch(error){console.error(error);if(!disposed){controlsError.textContent='Could not open Channels: '+String(error);controlsError.hidden=false;}}
    finally{controlsBusy=false;if(!disposed){updateButtons();revealControls();}}
  }
  buttons[0].onclick=()=>playback('previous');pause.onclick=()=>playback(paused?'resume':'pause');buttons[2].onclick=()=>playback('next');
  channels.onclick=openControls;
  root.addEventListener('pointerenter',revealControls);
  root.addEventListener('pointermove',revealControls);
  root.addEventListener('pointerleave',hideControls);
  const resize=new ResizeObserver(fit);resize.observe(host);
  window.addEventListener('resize',fit);
  function show(snapshot){
    if(disposed||snapshot.schemaVersion!==1||!Number.isSafeInteger(snapshot.revision)||snapshot.revision<=revision)return;
    if(!board)board=new SplitFlapBoard(host,snapshot.display);
    revision=snapshot.revision;
    paused=snapshot.paused;ready=true;updateButtons();
    pause.textContent=paused?'▶️':'⏸️';pause.setAttribute('aria-label',paused?'Resume playback':'Pause playback');pause.title=paused?'Resume playback':'Pause playback';
    demo.hidden=!snapshot.demo||snapshot.frame===null;
    credit.textContent=snapshot.credit??'';credit.hidden=!credit.textContent||snapshot.frame===null;
    status.textContent=snapshot.paused?'Playback paused':'Playback active';
    if(snapshot.frame===null){activeSequence=null;host.hidden=true;board.clear({type:'instant'});fit();return;}
    const frame=snapshot.frame;
    if(!Number.isSafeInteger(frame.sequence)||frame.sequence<=lastSequence){fit();return;}
    lastSequence=frame.sequence;activeSequence=frame.sequence;host.hidden=false;board.fit();fit();
    const receipt=board.show(frame.message);
    if(!receipt.accepted){console.error('Display rejected a presentation',receipt.errors);return;}
    receipt.finished.then(result=>{
      if(result.status==='settled'&&activeSequence===frame.sequence){
        invoke('transition_complete',{sequence:frame.sequence}).catch(error=>console.error('Display acknowledgment failed',error));
      }
    });
  }
  native.event.listen('board-snapshot',event=>show(event.payload)).then(async stop=>{
    if(disposed){stop();return;}
    unlisten=stop;
    show(await invoke('display_ready'));
  }).catch(error=>{status.textContent='Display connection failed.';console.error(error);});
  window.addEventListener('keydown',event=>{
    if(disposed||event.repeat||event.ctrlKey||event.metaKey||event.altKey)return;
    const key=event.key.toLowerCase();
    if(key==='c'){event.preventDefault();return openControls();}
    const command={f:'enter_fullscreen',q:'quit_app',escape:'leave_fullscreen'}[key];
    if(command){event.preventDefault();invoke(command).catch(error=>console.error(error));}
  });
  window.addEventListener('pagehide',()=>{disposed=true;activeSequence=null;hideControls();unlisten?.();resize.disconnect();board?.destroy();},{once:true});
})();
