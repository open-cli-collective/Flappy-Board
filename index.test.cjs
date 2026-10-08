const {test}=require('node:test');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const vm=require('node:vm');
const C=require('./core.js');

test('playground examples and rotation respect manual controls',()=>{
  const html=fs.readFileSync(__dirname+'/index.html','utf8');
  const options=Array.from(html.matchAll(/<option value="([^"]+)">/g),m=>m[1]);
  const elements=Object.fromEntries(Array.from(html.matchAll(/id="([^"]+)"/g),m=>[m[1],{value:'',checked:false}]));
  const select=elements.examples;select.options=options;select.selectedIndex=0;
  Object.defineProperty(select,'value',{get(){return options[this.selectedIndex];}});
  const timers=new Map(),shown=[];let nextTimer=0;
  class Board {
    constructor(host,config){this.config=C.config(config);}
    show(input){const message=C.message(input,this.config);shown.push(message);return {accepted:true,finished:Promise.resolve({status:'settled'})};}
    clear(){return {accepted:true};}
    configure(patch){this.config=C.config(patch,this.config);return {accepted:true};}
  }
  vm.runInNewContext(html.match(/<script>([\s\S]*?)<\/script>/)[1],{
    document:{getElementById:id=>elements[id]},window:{},SplitFlapBoard:Board,
    setTimeout(callback,ms){assert.equal(ms,12000);timers.set(++nextTimer,callback);return nextTimer;},
    clearTimeout(id){timers.delete(id);}
  });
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
  select.selectedIndex=2;select.onchange();assert.equal(shown.at(-1).id,'colors');assert.equal(timers.size,1);
  elements.rotate.checked=false;elements.rotate.onchange();assert.equal(timers.size,0);
  for(const control of ['send','clear','configure']){
    elements.rotate.checked=true;elements.rotate.onchange();elements[control].onclick();
    assert.equal(elements.rotate.checked,false);assert.equal(timers.size,0);
  }
});
