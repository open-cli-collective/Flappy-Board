const {test}=require('node:test');const assert=require('node:assert/strict');const C=require('./core.js');
const cfg=C.config({columns:4,rows:2});
test('graphemes: joined emoji, accents, flags, CJK',()=>{assert.deepEqual(C.graphemes('👩‍💻é🇯🇵界'),['👩‍💻','é','🇯🇵','界']);assert.equal(C.message({lines:['👩‍💻é🇯🇵界']},cfg).warnings.length,0);});
test('preserves whitespace and case; pads missing positions',()=>{assert.deepEqual(C.message({lines:[' a ']},cfg).base.map(f=>f.text),[' ','a',' ',' ',' ',' ',' ',' ']);});
test('truncates rows and columns at grapheme boundaries',()=>{const m=C.message({lines:['👩‍💻é🇯🇵界Z','ok','extra']},cfg);assert.deepEqual(m.warnings.map(w=>w.code),['ROWS_TRUNCATED','ROW_TRUNCATED']);assert.equal(m.base[3].text,'界');});
test('sparse overrides and effects',()=>{const m=C.message({lines:['ABC'],cells:[{at:{x:1,y:0},value:{color:'#ff0000'}}],effects:[{at:{x:2,y:1},frames:['🤖',' '],intervalMs:500,repeat:2}]},cfg);assert.equal(m.base[1].color,'#ff0000');assert.equal(m.effects[0].index,6);assert.equal(m.effects[0].repeat,2);});
test('colored glyphs preserve text and validate independently of solid panels',()=>{
  const m=C.message({lines:['ABC'],cells:[{at:{x:1,y:0},value:{text:'é',textColor:'#ffcb69'}},{at:{x:2,y:0},value:{text:'✨'}}],effects:[{at:{x:0,y:0},frames:[{text:'A',textColor:'#112233'},'B'],intervalMs:50}]},cfg);
  assert.deepEqual(m.base[0],{text:'A',color:null});assert.deepEqual(m.base[1],{text:'é',color:null,textColor:'#ffcb69'});assert.deepEqual(m.base[2],{text:'✨',color:null});
  assert.deepEqual(m.effects[0].frames[0],{text:'A',color:null,textColor:'#112233'});
  for(const value of [{text:''},{text:'AB'},{text:'\n'},{text:null},{text:{color:'#112233'}},{text:'A',textColor:'amber'},{text:'A',textColor:'#123'},{text:'A',textColor:null},{text:'A',color:'#112233'},{color:'#112233',textColor:'#445566'},{textColor:'#ffcb69'},{text:'A',fontWeight:700}]){
    assert.throws(()=>C.message({cells:[{at:{x:0,y:0},value}]},cfg));
    assert.throws(()=>C.message({effects:[{at:{x:0,y:0},frames:[value,' '],intervalMs:50}]},cfg));
  }
});
test('out of bounds entries warn',()=>{const m=C.message({cells:[{at:{x:9,y:0},value:'A'}],effects:[{at:{x:0,y:9},frames:['A','B'],intervalMs:50}]},cfg);assert.equal(m.warnings.length,2);});
test('invalid input is rejected',()=>{for(const input of [{lines:['a\tb']},{lines:['a\nb']},{transition:{type:'unknown'}},{transition:{durationMs:100,sweepMs:200}},{cells:[{at:{x:0,y:0},value:'AB'}]},{cells:[{at:{x:0,y:0},value:{color:'red'}}]},{effects:[{at:{x:0,y:0},frames:['A','B'],intervalMs:50,transition:{type:'flip',durationMs:100}}]}])assert.throws(()=>C.message(input,cfg));});
test('duplicate effects rejected',()=>{const e={at:{x:1,y:0},frames:['A','B'],intervalMs:50};assert.throws(()=>C.message({effects:[e,e]},cfg));});
test('wave completes at exact configured duration; directions',()=>{const t=C.transition;for(const direction of ['left-to-right','right-to-left','top-to-bottom','bottom-to-top']){const m=C.message({transition:{direction,durationMs:1800,sweepMs:900}},cfg);const timings=Array.from({length:8},(_,i)=>C.timing(i,cfg,m.transition));assert.equal(Math.min(...timings.map(t=>t.delay)),0);assert.equal(Math.max(...timings.map(t=>t.delay+t.duration)),1800);}assert.equal(C.timing(0,cfg,{type:'wave',direction:'right-to-left',sweepMs:900,durationMs:1800}).delay,900);});
test('one-column waves use full duration',()=>{assert.deepEqual(C.timing(0,{columns:1,rows:3},{type:'wave',direction:'left-to-right',durationMs:1000,sweepMs:500}),{delay:0,duration:1000});});
test('initial grid dimensions are required; patches retain dimensions and appearance defaults',()=>{
  assert.equal(C.defaults.columns,undefined);assert.equal(C.defaults.rows,undefined);
  for(const input of [undefined,{}, {columns:22},{rows:6}])assert.throws(()=>C.config(input),/explicit columns and rows/);
  const initial=C.config({columns:3,rows:1});assert.equal(initial.aspectRatio,.525);assert.equal(initial.transition.maxFlips,1);
  const updated=C.config({characterScale:1.5,transition:{durationMs:3000}},initial);
  assert.equal(updated.columns,3);assert.equal(updated.rows,1);assert.equal(updated.characterScale,1.5);assert.equal(updated.transition.sweepMs,900);
});
test('configuration validation and nested merge',()=>{assert.throws(()=>C.config({columns:0},cfg));assert.throws(()=>C.config({rows:32,columns:64}));assert.throws(()=>C.config({typo:true},cfg));const c=C.config({transition:{durationMs:3000}},cfg);assert.equal(c.transition.sweepMs,900);});
test('flap cycle validates bounded unique graphemes and preserves defaults',()=>{
  assert.equal(cfg.transition.maxFlips,1);
  for(const maxFlips of [0,11,1.5,'3',null])assert.throws(()=>C.config({transition:{maxFlips}},cfg),/maxFlips/);
  for(const glyphCycle of ['', 'A', 'ABA', 'A\nB', 'A\tB', null, Array.from({length:257},(_,i)=>String.fromCodePoint(0x4e00+i)).join('')])assert.throws(()=>C.config({transition:{glyphCycle}},cfg),/glyphCycle/);
  const c=C.config({transition:{maxFlips:10,glyphCycle:' 👩‍💻🇯🇵é'}},cfg);
  assert.equal(c.transition.maxFlips,10);assert.equal(C.graphemes(c.transition.glyphCycle).length,4);
  assert.equal(C.config({transition:{durationMs:2500}},c).transition.glyphCycle,c.transition.glyphCycle);
});
test('flap frames follow the finite cycle, wrap, cap, and keep emoji whole',()=>{
  const face=text=>({text,color:null}),transition={maxFlips:10,glyphCycle:' ABCDE👩‍💻🇯🇵'};
  const frames=(from,to,t=transition)=>C.flipFrames(face(from),face(to),t).map(f=>f.text);
  assert.deepEqual(frames('A','D'),['B','C','D']);
  assert.deepEqual(frames('🇯🇵','B'),[' ','A','B']);
  assert.deepEqual(frames('A','D',{...transition,maxFlips:2}),['B','D']);
  assert.deepEqual(frames('A','D',{...transition,maxFlips:1}),['D']);
  assert.deepEqual(frames('E','🇯🇵'),['👩‍💻','🇯🇵']);
  assert.deepEqual(frames('A','🦞'),['🦞']);assert.deepEqual(frames('🦞','A'),['A']);
  assert.deepEqual(C.flipFrames({text:'',color:'#ff0000'},face('A'),transition),[face('A')]);
  assert.equal(C.message({effects:[{at:{x:0,y:0},frames:['A','D'],intervalMs:500,transition:{type:'flip',durationMs:300,maxFlips:3}}]},cfg).effects[0].transition.maxFlips,3);
});
test('intermediate glyphs retain destination ink and same-glyph ink changes keep their destination',()=>{
  const from={text:'A',color:null},to={text:'D',color:null,textColor:'#ffcb69'},transition={maxFlips:3,glyphCycle:' ABCD'};
  assert.deepEqual(C.flipFrames(from,to,transition),['B','C','D'].map(text=>({...to,text})));
  const coloredA={...to,text:'A'};assert.deepEqual(C.flipFrames(from,coloredA,transition),[coloredA]);
  assert.deepEqual(C.flipFrames(coloredA,from,transition),[from]);
});

test('renderer authorizes its shadow style and sizes from untransformed layout',()=>{
  const fs=require('node:fs'),vm=require('node:vm'),stylesheet={},properties={};
  const grid={clientWidth:1000,style:{setProperty(name,value){properties[name]=value;}}};
  class Host {
    attachShadow(){return {querySelector:selector=>selector==='style'?stylesheet:grid};}
    setAttribute(){}
  }
  const window={SplitFlapCore:C,SplitFlapVisuals:{css:'.board{display:grid}'}};
  vm.runInNewContext(fs.readFileSync(__dirname+'/board.js','utf8'),{
    window,document:{querySelector:()=>({nonce:'trusted-style-nonce'})},HTMLElement:Host,
    matchMedia:()=>({matches:false}),ResizeObserver:class{observe(){}},
  });
  window.SplitFlapBoard.prototype.rebuild=()=>{};window.SplitFlapBoard.prototype.style=()=>{};
  assert.throws(()=>new window.SplitFlapBoard(new Host()),/explicit columns and rows/);
  const board=new window.SplitFlapBoard(new Host(),{columns:10,rows:2});
  assert.equal(stylesheet.nonce,'trusted-style-nonce');assert.equal(stylesheet.textContent,'.board{display:grid}');
  board.fit();assert.equal(parseFloat(properties['--cell-width']),1000/(10+9*.13));
});
test('native controls preserve command errors, serialize actions, and show safe provider usage',async()=>{
  const fs=require('node:fs'),vm=require('node:vm');
  class Element {
    constructor(){this.children=[];this.dataset={};}
    append(...children){this.children.push(...children);}
    replaceChildren(...children){this.children=children;}
  }
  const elements=Object.fromEntries(['status','pause','postal','scope','channels','test-actions','test-interruptions','aircraft-history','diagnostics','providers'].map(id=>[id,new Element()]));
  const buttons=[elements.pause,new Element()];buttons[0].dataset.action='pause';buttons[1].dataset.action='next';
  const state={paused:false,postalCode:'00000',channels:[{id:'local_weather',name:'Home weather',kind:'rotation',source:'Open-Meteo',enabled:true,available:false,status:'Waiting for data',detail:'A forecast is not cached yet.',capabilities:{toggle:true,testAction:null,history:false}}],diagnostics:[],providers:[{name:'Weather',url:'https://example.com/weather',attribution:'Weather data',intervalSeconds:1800,requestsUsed:1,maxRequestsPerDay:48},{name:'Invalid',url:'javascript:alert(1)',attribution:'<script>unsafe</script>'},{name:'Aircraft',url:'https://example.com/aircraft',attribution:'Aircraft data',intervalSeconds:30,requestsUsed:2,maxRequestsPerDay:1440}]};
  const calls=[],errors=[];let listener,controlResponse=()=>Promise.resolve();
  vm.runInNewContext(fs.readFileSync(__dirname+'/controls.js','utf8'),{
    console:{error:error=>errors.push(error)},URL,document:{getElementById:id=>elements[id],createElement:()=>new Element(),createTextNode:text=>text,querySelectorAll:selector=>selector==='[data-action]'?buttons:[...buttons,...elements.channels.children.map(label=>label.children[0])]},
    window:{addEventListener(){},__TAURI__:{event:{listen(name,callback){listener=callback;return Promise.resolve(()=>{});}},core:{invoke(name,args){calls.push([name,args]);return name==='control'?controlResponse():Promise.resolve(state);}}}}
  });
  const flush=async()=>{for(let i=0;i<5;i++)await Promise.resolve();};await flush();
  assert.equal(elements.postal.textContent,'00000');assert.equal(elements['test-interruptions'].hidden,true);assert.equal(elements['aircraft-history'].hidden,true);
  const checkbox=elements.channels.children[0].children[0];assert.equal(checkbox.disabled,false);
  assert.equal(elements.channels.children[0].children[1].children[0].textContent,'Home weather');
  assert.equal(elements.channels.children[0].children[1].children[2].textContent,'Waiting for data');
  assert.equal(elements.providers.children[0].children[0].href,'https://example.com/weather');
  assert.equal(elements.providers.children[0].children[3].textContent,'Every 30 min · 1 / 48 requests in the last 24h');
  assert.equal(elements.providers.children[2].children[3].textContent,'Every 30 sec · 2 / 1440 requests in the last 24h');
  assert.equal(elements.providers.children[1].children[0].href,undefined);
  assert.equal(elements.providers.children[1].children[1],' — <script>unsafe</script>');
  checkbox.checked=false;checkbox.onchange();await flush();
  const command=calls.find(call=>call[0]==='control');assert.equal(command[1].action,'toggle');assert.equal(command[1].channelId,'local_weather');assert.equal(command[1].enabled,false);
  state.paused=true;buttons[0].onclick();await flush();assert.equal(elements.pause.dataset.action,'resume');assert.equal(elements.pause.disabled,false);
  let rejectControl;controlResponse=()=>new Promise((resolve,reject)=>rejectControl=reject);
  buttons[1].onclick();assert(buttons.every(button=>button.disabled));
  const count=calls.filter(call=>call[0]==='control').length;buttons[0].onclick();assert.equal(calls.filter(call=>call[0]==='control').length,count);
  listener();await flush();assert(buttons.every(button=>button.disabled),'refresh must keep busy controls disabled');
  rejectControl('Aircraft feed is not enabled.');await flush();
  assert.equal(elements.status.textContent,'Aircraft feed is not enabled.');assert(buttons.every(button=>!button.disabled));
  listener();await flush();assert.equal(elements.status.textContent,'Aircraft feed is not enabled.','background refresh erased command error');
  controlResponse=()=>Promise.resolve();buttons[1].onclick();await flush();
  assert.equal(elements.status.textContent,'Playback paused');assert.deepEqual(errors,['Aircraft feed is not enabled.']);
});
