(()=>{
 const h=location.hostname;
 if(location.protocol!=='https:'||!(h==='maths.sparx-learning.com'||h==='sparxmaths.uk'||h.endsWith('.sparxmaths.uk')))return {candidates:[],selected:'',context:''};
 try{
 if(document.querySelector('input[type="password"]'))return {selected:'',candidates:[],error:'Open a maths question after signing in.'};
 const excluded='nav,header,footer,aside,script,style,noscript,input,textarea,select,button,[hidden],[aria-hidden="true"],[contenteditable="true"]';
 const rendered=n=>n&&n.nodeType===1&&!n.closest(excluded)&&n.getClientRects().length>0&&getComputedStyle(n).visibility==='visible'&&getComputedStyle(n).display!=='none';
 const math=n=>{
  if(!n)return '';const tag=n.localName,children=Array.from(n.children||[]);
  if(tag==='mfrac'&&children.length===2)return '('+math(children[0])+')/('+math(children[1])+')';
  if(tag==='msup'&&children.length===2)return '('+math(children[0])+')^('+math(children[1])+')';
  if(tag==='msubsup'&&children.length===3)return '('+math(children[0])+'_'+math(children[1])+')^('+math(children[2])+')';
  if(tag==='msub'&&children.length===2)return math(children[0])+'_'+math(children[1]);
  if(tag==='msqrt')return 'sqrt('+children.map(math).join('')+')';
  if(tag==='semantics')return math(children[0]);
  if(tag==='annotation'||tag==='annotation-xml')return '';
  return children.length?children.map(math).join(''):String(n.textContent||'').trim();
 };
 let nodes=0,truncated=false,visualOnly=false;
 const candidates=[],contextLines=[];
 const add=s=>{s=String(s||'').replace(/\s+/g,' ').trim();if(s.length>=2&&s.length<=500&&/\p{N}/u.test(s)&&!candidates.includes(s)&&candidates.length<48)candidates.push(s);};
 const looks=s=>/^(?:calculate|evaluate|work out|find|solve|what is|what's|simplify|increase|decrease)\b/i.test(s)||(/[\p{N}]/u.test(s)&&/[+\-−–×÷*/^%=²³⁴⁵⁶⁷⁸⁹⁰¼½¾⅓⅔⅛⅜⅝⅞·∙⋅⁄]/u.test(s)&&s.length<=500);
 const special=n=>{
  const tag=n.localName;
  if(tag==='math')return math(n);
  // KaTeX and MathJax often hide accessible MathML visually. Read its semantic
  // structure from the rendered parent, rather than duplicating display glyphs.
  if(n.matches('.katex,mjx-container,.MathJax')){
   const m=n.querySelector('math');if(m)return math(m);
   const label=n.getAttribute('aria-label');if(label)return label;
  }
  if(tag==='sup')return '^('+String(n.innerText||n.textContent||'').trim()+')';
  if(tag==='sub')return '_('+String(n.innerText||n.textContent||'').trim()+')';
  if(tag==='svg'){
   const label=n.getAttribute('aria-label'),texts=Array.from(n.querySelectorAll('text')).map(x=>x.textContent.trim()).filter(Boolean);
   if(label||texts.length)return label||texts.join(' ');
   visualOnly=true;return '';
  }
  if(tag==='img'||tag==='canvas'){visualOnly=true;return '';}
  return null;
 };
 const walk=(n,depth)=>{
  if(++nodes>18000||depth>70){truncated=true;return '';}
  if(n.nodeType===3)return n.nodeValue||'';
  if(!rendered(n))return '';
  const s=special(n);if(s!==null){if(n.localName==='math'||n.matches('.katex,mjx-container,.MathJax'))add(s);return s;}
  if(n.localName==='br')return '\n';
  const block=/^(?:p|div|section|article|main|h[1-6]|li|tr|td|ul|ol|blockquote|figure|figcaption|table|body)$/i.test(n.localName);
  let text='';
  for(const child of n.childNodes){text+=walk(child,depth+1);if(text.length>12000){text=text.slice(0,12000);truncated=true;break;}}
  if(block){
   const compact=text.trim();
   if(compact.length<=500&&!compact.includes('\n')&&looks(compact))add(compact);
   return '\n'+text+'\n';
  }
  return text;
 };
 const root=document.querySelector('main,[role="main"]')||document.body;
 if(!root)return {context:'',candidates:[],selected:'',error:'The page is still loading.'};
 const full=walk(root,0);
 for(const line of full.split(/\n+/)){const s=line.replace(/\s+/g,' ').trim();if(!s)continue;contextLines.push(s);if(looks(s))add(s);}
 // Pair an instruction with the equation on the following line.
 for(let i=0;i+1<contextLines.length;i++){if(/^(?:calculate|evaluate|work out|find the value of|solve|simplify)\s*[:?]?\s*$/i.test(contextLines[i]))add(contextLines[i]+' '+contextLines[i+1]);}
 const context=contextLines.join('\n').slice(0,12000);
 const selected=String(getSelection()||'').trim().slice(0,500);
 const result={context,candidates,selected,visualOnly,truncated};
 // Keep the IPC payload safely below its 32 KiB limit even for Unicode.
 const bytes=()=>new TextEncoder().encode(JSON.stringify(result)).length;
 while(bytes()>22000&&result.candidates.length){result.candidates.pop();result.truncated=true;}
 while(bytes()>22000&&result.context.length){result.context=result.context.slice(0,Math.floor(result.context.length*0.8));result.truncated=true;}
 return result;
 }catch(e){return {selected:'',candidates:[],context:'',error:'Question scanning failed: '+String(e.message||e).slice(0,160)};}
})()
