const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
const src=html.slice(html.indexOf('function normalizeMathText('),html.indexOf('function isMathSite('));
const ctx=vm.createContext({});vm.runInContext(src,ctx);
for(const [q,answer] of [['Calculate (3/4+1/2)*8','10'],['What is 15% of 80?','12'],['Increase 200 by 15%','230'],['Decrease 90 by 10%','81'],['25 as a percentage of 80','31.25%'],['Solve 3x + 5 = 20','x = 5'],['Solve -x + 5 = 20','x = -15'],['Evaluate 2^3^2','512']]){
 assert.equal(vm.runInContext('solvePageQuestion('+JSON.stringify(q)+').answer',ctx),answer,q);
}
for(const q of ['Question 4','42','Find the area of the triangle','3x^2=27','1/0','Calculate 5 apples and 2 pears'])assert.throws(()=>vm.runInContext('solvePageQuestion('+JSON.stringify(q)+')',ctx));
const scan=fs.readFileSync(path.join(__dirname,'../ui/math-scan.js'),'utf8');
const off=vm.runInNewContext(scan,{location:{hostname:'evil.example',protocol:'https:'}});
assert.equal(off.candidates.length,0);
assert(!html.includes("['Sparx Maths','https://maths.sparx-learning.com/']"));
for(const [q,answer] of [['Calculate 6 multiplied by 7','42'],['Evaluate 5²','25'],['What is 36 divided by 4?','9']])assert.equal(vm.runInContext('solvePageQuestion('+JSON.stringify(q)+').answer',ctx),answer,q);
// Extensions and pinned actions are intentionally visible again. The other hidden controls stay hidden.
for(const id of ['pin','vault','chatgpt'])assert(html.includes('.toolbar #'+id));
for(const rule of html.matchAll(/([^{}]+)\{display:none!important\}/g))assert(!/\.toolbar #(?:extension|pinned-extensions)\b/.test(rule[1]));
for(const id of ['reader-toggle','privacy','star','saved','extension','pinned-extensions','performance','settings'])assert(html.includes('id="'+id+'"'));
for(const [q,answer] of [['Calculate 𝟛 × 𝟜','12'],['Evaluate 2⁵','32'],['Calculate ½ + ¼','0.75'],['Calculate 2½ + 1½','4'],['Evaluate 3⋅4','12'],['Solve for x: 𝑥 + 5 = 12','x = 7'],['Calculate 1⁄4 + 1⁄4','0.5']])assert.equal(vm.runInContext('solvePageQuestion('+JSON.stringify(q)+').answer',ctx),answer,q);
console.log('Page maths solver, formatted notation and toolbar checks passed.');

// Synthetic rendered page: formatted fractions, separated instructions, and
// surrounding text should survive one full scan without reading controls.
function element(tag,children=[],label=''){
 const n={nodeType:1,localName:tag,childNodes:children,children:children.filter(c=>c.nodeType===1),get textContent(){return this.childNodes.map(c=>c.textContent||c.nodeValue||'').join('');},get innerText(){return this.textContent;},getClientRects:()=>[1],closest:()=>null,matches:()=>false,querySelector:()=>null,querySelectorAll:()=>[],getAttribute:()=>label||null};
 return n;
}
const txt=nodeValue=>({nodeType:3,nodeValue,textContent:nodeValue});
const frac=element('math',[element('mfrac',[element('mn',[txt('1')]),element('mn',[txt('2')])])]);
const main=element('main',[element('p',[txt('Work out')]),element('p',[frac,txt(' + '),txt('¼')]),element('p',[txt('Calculate 𝟛 × 𝟜')]),element('p',[txt('Show your working.')])]);
const sample=vm.runInNewContext(scan,{location:{hostname:'maths.sparx-learning.com',protocol:'https:'},document:{querySelector:s=>s.includes('password')?null:main,body:main},getSelection:()=>'',getComputedStyle:()=>({visibility:'visible',display:'block'}),TextEncoder});
assert(sample.context.includes('Show your working.'));
assert(sample.context.includes('(1)/(2)'));
assert(sample.candidates.some(s=>s.includes('𝟛 × 𝟜')));
assert(sample.candidates.some(s=>s.includes('(1)/(2) + ¼')));
assert.equal(vm.runInContext('solvePageQuestion("Calculate 12½ + 1½").answer',ctx),'14');

const interestCases=[["Bradley takes out a loan of £700.\nIt gains compound interest at a rate of 24% per year.\nHow much money will Bradley owe after 12 years?\nGive your answers in pounds to the nearest 1p.","£9250.35"],["Mia invests £1000. It earns compound interest of 5% each year. How much money will she have after 2 years?","£1102.50"],["A loan of £500 gains simple interest of 4% per year. How much money will be owed after 3 years?","£560.00"],["A savings account of £100 earns compound interest of 10% per year. How much interest will be earned after 2 years?","£21.00"]];
const unsupportedCases=["A loan earns compound interest monthly at 24% per year. How much money is owed after 12 years?","A loan of £700 earns compound interest of 24% per year. How much will it owe after 12 years with monthly repayments?","How much money will he owe after 12 years?"];
for(const [q,answer] of interestCases){
 const r=vm.runInContext('analyseMathPage('+JSON.stringify(q)+',["24%","700","12"])',ctx);
 assert.equal(r.matches.length,1,q);assert.equal(r.matches[0].value.answer,answer,q);
}
for(const q of unsupportedCases)assert.equal(vm.runInContext('analyseMathPage('+JSON.stringify(q)+',["24%"]).matches.length',ctx),0,q);
assert.equal(vm.runInContext('analyseMathPage("Calculate 24% of 700",["24%","Calculate 24% of 700"]).matches[0].value.answer',ctx),'168');
console.log('Contextual interest and fragment rejection checks passed.');

const inequalities=[['Draw the inequality 𝑥 > −1 on a number line.',-1,false,true],['Draw the inequality x ≤ 2 on a number line.',2,true,false],['Show the inequality x >= 0 on a number line',0,true,true],['Plot the inequality x < -3 on the number line.',-3,false,false]];
for(const [q,b,closed,right] of inequalities){
 const r=vm.runInContext('analyseMathPage('+JSON.stringify(q)+',[])',ctx);
 assert.equal(r.matches.length,1,q);
 assert.equal(r.matches[0].value.numberLine.boundary,b);
 assert.equal(r.matches[0].value.numberLine.closed,closed);
 assert.equal(r.matches[0].value.numberLine.right,right);
}
assert.equal(vm.runInContext('solveNumberLine("Draw the inequality x + 1 > 2 on a number line.")',ctx),null);
console.log('Number-line convention checks passed.');

const fillSrc=fs.readFileSync(path.join(__dirname,'../ui/math-fill.js'),'utf8');
function fillHarness({fields=1,key='a1',answer='42',password=false,existing='',host='maths.sparx-learning.com'}={}){
 class FakeInput{
  constructor(){this._value=existing;this.type='text';this.labels=[];this.readOnly=false;this.disabled=false;this.events=[];}
  get value(){return this._value;}set value(v){this._value=v;}
  getAttribute(k){return k==='aria-label'?'Your answer':null;}
  getClientRects(){return [1];}closest(){return null;}dispatchEvent(e){this.events.push(e.type);}
 }
 const inputs=Array.from({length:fields},()=>new FakeInput());
 const root={querySelectorAll:()=>inputs};
 const env={location:{protocol:'https:',hostname:host},document:{querySelector:s=>s.includes('password')?(password?{}:null):root,body:root},HTMLInputElement:FakeInput,getComputedStyle:()=>({visibility:'visible',display:'block'}),Event:class{constructor(type){this.type=type;}}};
 const fn=vm.runInNewContext(fillSrc,env);const result=fn({pageKey:'a1'},key,answer);return {result,inputs};
}
let filled=fillHarness();assert.equal(filled.inputs[0].value,'42');assert.equal(filled.inputs[0].events.join(','),'input');
for(const opts of [{fields:2},{key:'other'},{password:true},{answer:'UNKNOWN'},{host:'example.com'}])assert(fillHarness(opts).inputs.every(x=>x.value===''));
assert.equal(fillHarness({existing:'7'}).inputs[0].value,'7');
console.log('Answer field safety checks passed.');

const autoStart=html.indexOf('function mathNumeric('),autoEnd=html.indexOf('function mathAiPanel(',autoStart);
const autoCode=html.slice(autoStart,autoEnd);
const fake=new Function('const window={};let mathAuto=true,mathContext={id:1},quickMode="math",mathPageKey="abcd1234",mathStableScans=2,mathAiRunning=false,mathAiAt=0,mathAiDone="",mathAiSource="",mathVisualOnly=true,mathCurrentMatches=[],mathFillStatus="",mathFillRequest=0,mathAiRequest=0,mathAiKey="";const calls=[];const nodes={"easy":{classList:{contains:()=>false}},"math-ai-text":{value:""},"math-ai-model":{value:"gemma3:4b"},"math-ai-output":{textContent:""},"math-auto-fill":{checked:true},"math-auto":{textContent:""}};const $=id=>nodes[id];const active=()=>({id:1,url:"https://maths.sparx-learning.com/student"});const isMathSite=()=>true;const send=(cmd,args)=>calls.push({cmd,args});const reportOverlay=()=>{};'+autoCode+';return {maybeAutoMath,calls,window,nodes,change:()=>{mathPageKey="abcd1235";mathAiDone="";mathAiRunning=false;mathAiRequest++;},unstable:()=>mathStableScans=1,stable:()=>mathStableScans=2};')();
fake.unstable();fake.maybeAutoMath();assert.equal(fake.calls.length,0);
fake.stable();fake.maybeAutoMath();assert.equal(fake.calls.length,1);assert.equal(fake.calls[0].args.capture,true);
fake.maybeAutoMath();assert.equal(fake.calls.length,1);
const request=fake.calls[0].args.request;
fake.window.velocityMathAi(1,request,{answer:'ANSWER: 42\nWorking: 6 x 7'});
assert.equal(fake.calls.length,2);assert.equal(fake.calls[1].cmd,'math_fill');assert.equal(fake.calls[1].args.answer,'42');
fake.maybeAutoMath();assert.equal(fake.calls.length,2);
fake.change();fake.window.velocityMathAi(1,request,{answer:'ANSWER: 99'});assert.equal(fake.calls.length,2);
fake.maybeAutoMath();assert.equal(fake.calls.length,3);
console.log('Automatic image-only analysis, duplicate-request and stale-result checks passed.');


// Downloads share the toolbar and must remain dynamically visible.
require('./downloads.test.cjs');


// CAD uses the same internal shell and native file bridge.
require('./cad-theme.test.cjs');
require('./cad-orbit.test.cjs');
