// Download presentation and controls, exercised independently of the WebView.
const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),path=require('node:path');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
class Element{
 constructor(tag){this.tag=tag;this.children=[];this.attrs={};this.dataset={};this.style={};this.className='';this.textContent='';this.scrollTop=0;this.classList={contains:k=>this.className.split(' ').includes(k),add:k=>{if(!this.classList.contains(k))this.className+=' '+k},remove:k=>this.className=this.className.split(' ').filter(x=>x!==k).join(' '),toggle:(k,v)=>{this.classList[v??!this.classList.contains(k)?'add':'remove'](k)}}}
 append(...x){this.children.push(...x)} replaceChildren(...x){this.children=x} setAttribute(k,v){this.attrs[k]=String(v)}removeAttribute(k){delete this.attrs[k]}
 *nodes(){for(const e of this.children){yield e;yield*e.nodes()}}
 querySelector(k){return [...this.nodes()].find(e=>k[0]==='.'?e.classList.contains(k.slice(1)):e.tag===k)}
 getBoundingClientRect(){return{right:800,bottom:82}}contains(e){return e===this||[...this.nodes()].includes(e)}
}
const nodes=Object.fromEntries(['mini-downloads','download-status','menu'].map(k=>[k,new Element('div')]));
nodes['mini-downloads'].className='hidden';nodes['download-status'].className='hidden';
const sent=[],ctx={S:{downloads:[]},$:k=>nodes[k],el:(tag,cls,text)=>{const n=new Element(tag);n.className=cls||'';n.textContent=text||'';return n},send:(...x)=>sent.push(x),window:{addEventListener(){}},document:{addEventListener(){},querySelectorAll:()=>[...nodes['mini-downloads'].nodes()].filter(n=>n.dataset.downloadId)},innerWidth:900,reportOverlay(){},closeMainMenu(){},closeEasy(){},hideBox(){}};
ctx.btn=(label,fn,cls)=>{const node=ctx.el('button',cls,label);node.onclick=fn;return node;};
vm.createContext(ctx);const a=html.indexOf('function humanBytes('),b=html.indexOf('\nfunction updateDetails(',a);assert(a>0&&b>a);
vm.runInContext(html.slice(a,b),ctx);
const set=(status,received,total)=>{ctx.S.downloads=[{id:'a',path:'C:\\Downloads\\VencordInstaller.exe',status,received,total}];ctx.updateDownloadButton();if(ctx.S.downloads.length)ctx.window.velocityShowDownloads();};
const popup=nodes['mini-downloads'],row=()=>popup.querySelector('.dlrow'),label=()=>row().querySelector('.dl-state').textContent,buttons=()=>[...row().nodes()].filter(n=>n.tag==='button');
ctx.updateDownloadButton();assert(nodes['download-status'].classList.contains('hidden'));
set('Downloading',98,100);assert(!nodes['download-status'].classList.contains('hidden'));assert.equal(row().querySelector('strong').textContent,'VencordInstaller.exe');assert.equal(label(),'Downloading');
ctx.window.velocityDownloadProgress('a',100,100);assert.equal(label(),'Finishing…');assert.equal(row().querySelector('.dl-progress').querySelector('i').style.width,'100%');
buttons()[0].onclick();assert.deepEqual(JSON.parse(JSON.stringify(sent.pop())),['download_action',{id:'a',action:'pause'}]);assert.equal(label(),'Finishing…');
set('Paused',98,100);assert.equal(label(),'Paused');buttons()[0].onclick();assert.equal(sent.pop()[1].action,'resume');buttons()[1].onclick();assert.equal(sent.pop()[1].action,'cancel');
set('Downloading',25,-1);assert(row().querySelector('.dl-progress').classList.contains('indeterminate'));
set('Completed',100,100);assert.equal(label(),'Download complete');assert(row().querySelector('.dl-progress').classList.contains('hidden'));buttons()[0].onclick();assert.equal(sent.pop()[1].action,'reveal');buttons()[1].onclick();assert.equal(sent.pop()[1].action,'remove');
set('Saved',100,100);assert.equal(label(),'Download complete');assert(row().querySelector('.dl-file').classList.contains('complete'));assert(row().querySelector('.dl-progress').classList.contains('hidden'));buttons()[0].onclick();assert.equal(sent.pop()[1].action,'reveal');
ctx.clearDownloads();assert.equal(sent.pop()[1].action,'clear');
ctx.S.downloads=[];ctx.updateDownloadButton();assert(nodes['download-status'].classList.contains('hidden'));assert(popup.classList.contains('hidden'));
assert(!html.includes('.toolbar #pin,.toolbar #download-status'),'toolbar control must not be permanently hidden');
console.log('Downloads UI tests passed: visibility, progress, finishing, unknown length, pause/resume, cancel, completion, reveal, remove and clear.');

