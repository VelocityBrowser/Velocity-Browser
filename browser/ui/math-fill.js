(page,key,answer)=>{
 if(location.protocol!=='https:'||!(location.hostname==='maths.sparx-learning.com'||location.hostname==='sparxmaths.uk'||location.hostname.endsWith('.sparxmaths.uk')))return 'Not a supported maths page.';
 if(!page||page.error||!key||page.pageKey!==key)return 'Question changed; nothing was filled.';
 if(document.querySelector('input[type="password"]'))return 'Sign-in page; nothing was filled.';
 if(!/^[+-]?(?:\d+(?:\.\d+)?|\.\d+)(?:\/[1-9]\d*)?$/.test(answer)||answer.length>80)return 'Answer requires manual entry.';
 const root=document.querySelector('main,[role="main"]')||document.body;
 const inputs=Array.from(root.querySelectorAll('input[type="text"],input[type="number"],input:not([type])')).filter(n=>{
  if(n.disabled||n.readOnly||n.value!==''||!n.getClientRects().length||n.closest('[hidden],[aria-hidden="true"],nav,header,footer'))return false;
  if(getComputedStyle(n).visibility!=='visible'||getComputedStyle(n).display==='none')return false;
  const label=[n.getAttribute('aria-label'),n.getAttribute('placeholder'),n.getAttribute('name'),...Array.from(n.labels||[]).map(x=>x.textContent)].filter(Boolean).join(' ').trim();
  return /(?:^|\s)(?:your answer|enter (?:your |the )?answer|answer)(?:\s|$)/i.test(label)&&!/\b(?:search|name|email|password|login|username|code|bookwork)\b/i.test(label);
 });
 if(inputs.length!==1)return 'No unique empty answer field found. Use the displayed answer.';
 const input=inputs[0];
 if(input.type==='number'&&answer.includes('/'))return 'Fraction needs manual entry.';
 const setter=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value')?.set;
 if(!setter)return 'Answer input is unsupported.';
 setter.call(input,answer);
 if(input.value!==answer){setter.call(input,'');return 'Answer format rejected by input.';}
 input.dispatchEvent(new Event('input',{bubbles:true}));
 return 'Answer filled. Review it before submitting.';
}