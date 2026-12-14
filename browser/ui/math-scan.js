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
 // Fingerprint the question, not input values. Include active question markers and
 // visible visual structure to differentiate repeated prompts such as "Find x".
 const markers=Array.from(root.querySelectorAll('[aria-current="step"],[aria-current="page"],[aria-selected="true"],[data-state="active"]')).slice(0,24).map(n=>String(n.innerText||n.getAttribute('aria-label')||'').slice(0,60));
 const visuals=Array.from(root.querySelectorAll('svg,img,canvas')).filter(rendered).slice(0,30).map(n=>{
  if(n.localName==='svg')return (n.getAttribute('viewBox')||'')+Array.from(n.querySelectorAll('path,line,rect,circle,polygon,text')).slice(0,60).map(x=>[x.localName,x.getAttribute('d'),x.getAttribute('points'),x.getAttribute('x'),x.getAttribute('y'),x.getAttribute('x1'),x.getAttribute('y1'),x.getAttribute('x2'),x.getAttribute('y2'),x.getAttribute('cx'),x.getAttribute('cy'),x.getAttribute('r'),x.textContent].join(':')).join('|').slice(0,3000);
  if(n.localName==='img')return String(n.currentSrc||n.getAttribute('src')||'').slice(0,500);
  // Canvas pixels are not read here; the screenshot is the source of visual information.
  return 'canvas:'+n.width+'x'+n.height;
 });
 const questionLines=context.split('\n').filter(line=>!/^\d[\d, ]*\s*XP$/i.test(line.trim()));
 const instructionIndex=questionLines.findIndex(line=>/^calculator (?:not )?allowed$/i.test(line.trim()));
 const questionText=(instructionIndex>=0?questionLines.slice(instructionIndex+1):questionLines).join('\n');
 const signature=JSON.stringify([questionText,markers,visuals]);
 let hash=2166136261;for(let i=0;i<signature.length;i++){hash=Math.imul(hash^signature.charCodeAt(i),16777619);}
 const pageKey=(hash>>>0).toString(16).padStart(8,'0');
 const result={context,candidates,selected,visualOnly,truncated,pageKey};
 // Keep the IPC payload safely below its 32 KiB limit even for Unicode.
 const bytes=()=>new TextEncoder().encode(JSON.stringify(result)).length;
 while(bytes()>22000&&result.candidates.length){result.candidates.pop();result.truncated=true;}
 while(bytes()>22000&&result.context.length){result.context=result.context.slice(0,Math.floor(result.context.length*0.8));result.truncated=true;}
 return result;
 }catch(e){return {selected:'',candidates:[],context:'',error:'Question scanning failed: '+String(e.message||e).slice(0,160)};}
})()
