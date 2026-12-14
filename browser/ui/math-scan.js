(()=>{
 // Read only the current question on supported HTTPS origins. No form values,
 // storage, account details, hidden content or remote requests.
 const h=location.hostname;
 if(location.protocol!=='https:'||!(h==='maths.sparx-learning.com'||h==='sparxmaths.uk'||h.endsWith('.sparxmaths.uk')))return {candidates:[],selected:''};
 const visible=n=>n instanceof Element&&n.getClientRects().length>0&&getComputedStyle(n).visibility==='visible'&&getComputedStyle(n).display!=='none'&&!n.closest('[aria-hidden="true"],nav,header,footer,form[autocomplete="on"]');
 const selected=String(getSelection()||'').trim().slice(0,350);
 if(selected)return {selected,candidates:[]};
 if(document.querySelector('input[type="password"]'))return {selected:'',candidates:[]};
 const candidates=[],add=s=>{s=s.replace(/\s+/g,' ').trim();if(s.length>=3&&s.length<=350&&!candidates.includes(s)&&candidates.length<16)candidates.push(s);};
 const math=n=>{
  const tag=n.localName;
  const children=[...n.children];
  if(tag==='mfrac'&&children.length===2)return '('+math(children[0])+')/('+math(children[1])+')';
  if(tag==='msup'&&children.length===2)return '('+math(children[0])+')^('+math(children[1])+')';
  if(tag==='semantics')return children[0]?math(children[0]):'';
  if(tag==='annotation'||tag==='annotation-xml')return '';
  return children.length?children.map(math).join(''):n.textContent.trim();
 };
 const selector='[data-testid*="question" i],[data-test*="question" i],[class*="question-text" i],[class*="questionText"],[class*="question-content" i],[aria-label="Question"],main p,main h2,main h3,[role="main"] p';
 for(const n of [...document.querySelectorAll(selector)].slice(0,250)){
  if(!visible(n)||n.querySelector('input,textarea,button,select'))continue;
  const text=n.innerText?.trim()||'';
  if(text.length>350)continue;
  const maths=[...n.querySelectorAll('math')].filter(visible);
  if(maths.length===1){
   const copy=n.cloneNode(true);const cm=copy.querySelector('math');
   if(cm){cm.replaceWith(document.createTextNode(' '+math(maths[0])+' '));add(copy.textContent);}
  }else add(text);
 }
 return {selected:'',candidates};
})()
