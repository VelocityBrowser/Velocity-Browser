(()=>{
 const h=location.hostname;
 if(location.protocol!=='https:'||!(h==='maths.sparx-learning.com'||h==='sparxmaths.uk'||h.endsWith('.sparxmaths.uk')))return {candidates:[],selected:''};
 try{
 if(document.querySelector('input[type="password"]'))return {selected:'',candidates:[],error:'Open a maths question after signing in.'};
 const visible=n=>n instanceof Element&&n.getClientRects().length>0&&getComputedStyle(n).visibility==='visible'&&getComputedStyle(n).display!=='none'&&!n.closest('[hidden],[aria-hidden="true"],nav,header,footer');
 const selected=String(getSelection()||'').trim().slice(0,350);
 if(selected)return {selected,candidates:[]};
 const candidates=[],add=s=>{s=String(s||'').replace(/\s+/g,' ').trim();if(s.length>=3&&s.length<=350&&/\d/.test(s)&&!candidates.includes(s)&&candidates.length<16)candidates.push(s);};
 const math=n=>{
 const tag=n.localName,children=[...n.children];
 if(tag==='mfrac'&&children.length===2)return '('+math(children[0])+')/('+math(children[1])+')';
 if(tag==='msup'&&children.length===2)return '('+math(children[0])+')^('+math(children[1])+')';
 if(tag==='semantics')return children[0]?math(children[0]):'';
 if(tag==='annotation'||tag==='annotation-xml')return '';
 return children.length?children.map(math).join(''):n.textContent.trim();
 };
 const read=n=>{
 if(!visible(n)||n.matches('input,textarea,button,select')||n.closest('button,select'))return;
 const text=n.innerText?.trim()||'';
 const maths=[...n.querySelectorAll('math')].filter(visible);
 if(maths.length===1&&text.length<=350){
 const copy=n.cloneNode(true),cm=copy.querySelector('math');
 if(cm){cm.replaceWith(document.createTextNode(' '+math(maths[0])+' '));add(copy.textContent);}
 }
 if(n.localName==='math'){add(math(n));return;}
 if(!n.querySelector('input,textarea,button,select')&&!maths.length&&text.length<=350)add(text);
 // Separate prompt and expression lines in containers that also have controls.
 const lines=text.split(/\n+/).map(s=>s.trim()).filter(Boolean);
 if(lines.length<=16){for(const line of lines){if(/^(?:calculate|evaluate|work out|find|solve|what is|simplify|increase|decrease)\b/i.test(line))add(line);
 else if(/^[\d\s.,()+−–\-×÷*/^%=²³·∙a-z]+$/i.test(line)&&/[+−–\-×÷*/^%=²³·∙]/.test(line))add(line);}}
 };
 const selector='[data-testid*="question" i],[data-test*="question" i],[class*="question" i],[aria-label*="question" i],main p,main h2,main h3,[role="main"] p,math';
 for(const n of [...document.querySelectorAll(selector)].slice(0,250))read(n);
 if(!candidates.length){for(const n of [...document.querySelectorAll('p,h1,h2,h3,h4,div,span')].slice(0,1800)){if(candidates.length>=16)break;if(n.children.length<=2&&visible(n)&&n.innerText?.length<=350)read(n);}}
 return {selected:'',candidates};
 }catch(e){return {selected:'',candidates:[],error:'Question scanning failed: '+String(e.message||e).slice(0,160)};}
})()
