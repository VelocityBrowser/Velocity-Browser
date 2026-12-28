(() => {
  'use strict';
  const { defaults, settings, hostname } = VelocityTheme;
  const root = document.documentElement;
  const host = hostname(location.href);
  if (!root || !host) return;
  const THEME = 'data-velocity-web-theme';
  const SURFACE = 'data-velocity-surface';
  const INK = 'data-velocity-ink';
  const BORDER = 'data-velocity-border';
  const marked = new Set();
  const context = new WeakMap();
  const forced = matchMedia('(forced-colors: active)');
  const ignored = 'script,style,link,meta,noscript,template,svg,canvas,video,audio,img,picture,iframe,object,embed,#movie_player,.html5-video-player,ytm-player,[data-a-target="video-player"],.ytp-ad-skip-button-container,.ytp-ad-skip-button-slot';
  const controls = 'button,input,select,textarea,option,[role="button"],[role="textbox"],[role="combobox"]';
  const raised = 'header,nav,aside,footer,article,dialog,menu,[role="dialog"],[role="menu"],[role="listbox"],[role="navigation"],[role="banner"]';
  const sides = ['top','right','bottom','left'];
  let active = false, epoch = 0, pending = false, observer;
  let documentScan = null;
  const queue = new Set();
  const traversals = [];
  let currentSettings = defaults;

  const parse = color => {
    if (!color) return null;
    const m = color.match(/^rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)(?:\s*[,/]\s*([\d.]+))?\s*\)$/i);
    return m ? [Number(m[1]),Number(m[2]),Number(m[3]),m[4]===undefined?1:Number(m[4])] : null;
  };
  const neutral = c => c && Math.max(...c.slice(0,3))-Math.min(...c.slice(0,3)) <= 50;
  const luminance = c => {
    const f = v => (v/=255)<=.04045?v/12.92:((v+.055)/1.055)**2.4;
    return .2126*f(c[0])+.7152*f(c[1])+.0722*f(c[2]);
  };
  const contrast = (a,b) => (Math.max(luminance(a),luminance(b))+.05)/(Math.min(luminance(a),luminance(b))+.05);
  const panelRGB = {frost:[43,77,100],aurora:[73,64,103],midnight:[44,59,77],crimson:[74,46,62]};
  function lightenAccent(hex, palette) {
    if (!hex) return '';
    const raw = [1,3,5].map(i=>parseInt(hex.slice(i,i+2),16));
    const bg = panelRGB[palette];
    let result = raw;
    for (let i=0; i<=20; i++) {
      result = raw.map(v=>Math.round(v+(255-v)*i/20));
      if (contrast(result,bg)>=4.5) break;
    }
    return '#'+result.map(v=>v.toString(16).padStart(2,'0')).join('');
  }
  function clear(el) {
    el.removeAttribute(SURFACE); el.removeAttribute(INK); el.removeAttribute(BORDER);
    marked.delete(el);
  }
  function clearAll() {
    for (const el of marked) clear(el);
    root.removeAttribute(THEME);
    root.style.removeProperty('--vwt-custom');
  }
  function newTraversal(el) {
    return {first:el, walker:document.createTreeWalker(el,NodeFilter.SHOW_ELEMENT,{
      acceptNode(node) {return node.matches(ignored)?NodeFilter.FILTER_REJECT:NodeFilter.FILTER_ACCEPT;}
    })};
  }
  function next(traversal) {
    if (traversal.first) {const el=traversal.first; traversal.first=null; return el;}
    return traversal.walker.nextNode();
  }
  function classify(el) {
    if (!(el instanceof HTMLElement)||!el.isConnected||el.closest(ignored)) return null;
    const cs = getComputedStyle(el), bg=parse(cs.backgroundColor), fg=parse(cs.color);
    const ownImage = cs.backgroundImage !== 'none';
    const isBase = el===root||el===document.body;
    const isControl = el.matches(controls);
    const parentContext = context.get(el.parentElement) ?? false;
    const neutralSolid = bg && bg[3] >= .18 && neutral(bg);
    // Preserve image/gradient surfaces, real media, and saturated brand/status colours.
    const preserve = ownImage || (bg && bg[3] >= .18 && !neutral(bg));
    let surface = '';
    if (!preserve && isBase && bg && (neutralSolid || (el===root && bg[3]<.18))) surface = 'base';
    else if (!preserve && neutralSolid) surface = isControl?'control':el.matches(raised)?'raised':'panel';
    // Transparent controls stay transparent: many are icons or text-only buttons.
    const themed = !!surface || (!preserve && parentContext);
    context.set(el,themed);
    let ink='', edges=[];
    let textBearing = isControl || el.matches('a,summary,[role="link"]');
    if (!textBearing) for (const n of el.childNodes) {
      if (n.nodeType===Node.TEXT_NODE && n.textContent.trim()) {textBearing=true;break;}
    }
    if (themed && textBearing && fg) {
      const lowContrast = contrast(fg,panelRGB[currentSettings.palette]) < 4.5;
      if (el.matches('a,[role="link"]') && (neutral(fg) || lowContrast)) ink='link';
      else if (neutral(fg)) ink=fg[3]<.85 || (luminance(fg)>.16&&luminance(fg)<.48)?'muted':'normal';
      else if (lowContrast) ink='normal';
    }
    if (themed) for(const side of sides) {
      const width=parseFloat(cs.getPropertyValue('border-'+side+'-width'));
      const c=parse(cs.getPropertyValue('border-'+side+'-color'));
      if(width>0 && c && c[3]>.15 && neutral(c)) edges.push(side);
    }
    return {el,surface,ink,edges};
  }
  function apply(item) {
    const {el,surface,ink,edges} = item;
    if (!el.isConnected) return;
    if (surface) el.setAttribute(SURFACE,surface); else el.removeAttribute(SURFACE);
    if (ink) el.setAttribute(INK,ink); else el.removeAttribute(INK);
    if (edges.length) el.setAttribute(BORDER,edges.join(' ')); else el.removeAttribute(BORDER);
    if (surface||ink||edges.length) marked.add(el); else marked.delete(el);
  }
  function schedule() {
    if(!active||pending) return;
    pending=true;
    const generation=epoch;
    const run = deadline => {
      if(generation!==epoch)return;
      pending=false;
      if(!active)return;
      const start=performance.now(), batch=[];
      if (!documentScan) {
        for (const node of queue) {
          if(!node.isConnected||node.closest(ignored))continue;
          let ancestor=node.parentElement, covered=false;
          while(ancestor){if(queue.has(ancestor)){covered=true;break;}ancestor=ancestor.parentElement;}
          if(!covered)traversals.push(newTraversal(node));
        }
        queue.clear();
      }
      while(batch.length<120 && performance.now()-start<9 &&
            (batch.length<2 || !deadline || deadline.timeRemaining()>1 || deadline.didTimeout)) {
        const walk=documentScan||traversals[0];
        if(!walk)break;
        const el=next(walk);
        if(!el) {
          if(documentScan) documentScan=null;
          else traversals.shift();
          continue;
        }
        if(el.isConnected) {
          // Read styles from the site's own rules when reclassifying an existing node.
          if(marked.has(el)) clear(el);
          const item=classify(el);
          if(item)batch.push(item);
        }
      }
      for(const item of batch) apply(item);
      // Drop detached references during incremental work.
      if(documentScan||traversals.length||queue.size)schedule();
      else for(const el of marked) if(!el.isConnected)marked.delete(el);
    };
    if(typeof requestIdleCallback==='function')requestIdleCallback(run,{timeout:180});
    else setTimeout(()=>run(null),16);
  }
  function observe() {
    observer = new MutationObserver(records=>{
      if(!active)return;
      for(const m of records) {
        if(m.type==='attributes') {
          if (m.target===root && m.attributeName==='style') continue;
          if(m.target instanceof HTMLElement&&!m.target.closest(ignored)) queue.add(m.target);
        } else {
          for(const node of m.removedNodes) {
            if(node instanceof HTMLElement&&!node.isConnected) {
              marked.delete(node);
              for(const child of node.querySelectorAll('['+SURFACE+'],['+INK+'],['+BORDER+']'))marked.delete(child);
            }
          }
          for(const node of m.addedNodes) {
            if(node instanceof HTMLElement&&!node.closest(ignored)) queue.add(node);
            else if(node.nodeType===Node.TEXT_NODE && m.target instanceof HTMLElement&&!m.target.closest(ignored)) queue.add(m.target);
          }
        }
      }
      if(queue.size>180) {
        queue.clear(); traversals.length=0; documentScan=newTraversal(root);
      }
      if(queue.size||documentScan)schedule();
    });
    observer.observe(root,{subtree:true,childList:true,attributes:true,attributeFilter:['class','style','hidden','aria-expanded']});
  }
  function refresh(value) {
    currentSettings=settings(value);
    const shouldEnable=currentSettings.enabled && !currentSettings.excludedHosts.includes(host) && !forced.matches;
    if(active && shouldEnable && root.getAttribute(THEME)===currentSettings.palette) {
      const accent=lightenAccent(currentSettings.customAccent,currentSettings.palette);
      if(accent)root.style.setProperty('--vwt-custom',accent);else root.style.removeProperty('--vwt-custom');
      return;
    }
    ++epoch; pending=false; active=false; observer?.disconnect();
    queue.clear(); traversals.length=0; documentScan=null; clearAll();
    if(!shouldEnable)return;
    active=true; root.setAttribute(THEME,currentSettings.palette);
    const accent=lightenAccent(currentSettings.customAccent,currentSettings.palette);
    if(accent)root.style.setProperty('--vwt-custom',accent);
    documentScan=newTraversal(root);
    observe(); schedule();
  }
  let revision=0;
  async function load() {
    const now=++revision;
    try{
      const saved=await chrome.storage.local.get(defaults);
      if(now===revision)refresh(saved);
    }catch{/* disabled if settings cannot be read */}
  }
  chrome.storage.onChanged.addListener((changes,area)=>{
    if(area==='local' && Object.keys(defaults).some(k=>k in changes))load();
  });
  forced.addEventListener('change',()=>refresh(currentSettings));
  load();
})();
