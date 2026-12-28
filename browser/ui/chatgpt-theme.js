// WebView2 site styles for existing and newly installed Web Themes profiles.
// The extension owns the opt-in attribute, palette and per-site exclusions.
(()=>{
 if(window.top!==window||!['chatgpt.com','chat.openai.com'].includes(location.hostname))return;
 const root='html[data-velocity-web-theme]';
 const top=':is(#page-header,[data-testid="conversation-header"],main > header.sticky)';
 const bottom=':is(#thread-bottom-container,[data-testid="composer-footer"],#thread-bottom)';
 const edge=':is('+top+','+bottom+',main .content-fade)';
 const css=`
 @media screen and (forced-colors: none) {
  ${root}, ${root} body, ${root} main, ${root} ${edge} {
   --bg-primary:var(--vwt-panel)!important;
   --main-surface-primary:var(--vwt-panel)!important;
   --color-token-bg-primary:var(--vwt-panel)!important;
   --color-token-main-surface-primary:var(--vwt-panel)!important;
   --composer-surface:var(--vwt-raised)!important;
   --composer-background:var(--vwt-raised)!important;
   --text-primary:var(--vwt-text)!important;
   --text-secondary:var(--vwt-muted)!important;
  }
  ${root} ${edge}, ${root} ${edge} :is(.bg-token-bg-primary,.bg-token-main-surface-primary) {
   background-color:var(--vwt-panel)!important;
   background-image:none!important;
   box-shadow:none!important;
  }
  /* Preserve each fade's existing geometry and mask. Do not create overlays. */
  ${root} ${edge}::before, ${root} ${edge}::after,
  ${root} ${edge} :is(.content-fade,.pointer-events-none.absolute,.pointer-events-none.fixed):is([class*="gradient-to-"],[class*="linear-to-"],[class*="from-token-"],[class*="from-black"]) {
   background:var(--vwt-panel)!important;
   box-shadow:none!important;
  }
  ${root} :is(#composer-background,[data-testid="composer-background"],#thread-bottom-container form[data-type="unified-composer"] .bg-token-composer-surface) {
   background:var(--vwt-glint) var(--vwt-raised)!important;
   color:var(--vwt-text)!important;
   border-color:var(--vwt-edge)!important;
   box-shadow:0 0 0 1px color-mix(in srgb,var(--vwt-edge) 45%,transparent)!important;
  }
 }
 `;
 try{
  const sheet=new CSSStyleSheet();
  sheet.replaceSync(css);
  document.adoptedStyleSheets=[...document.adoptedStyleSheets,sheet];
 }catch{
  const attach=()=>{const style=document.createElement('style');style.textContent=css;(document.head||document.documentElement).append(style);};
  if(document.documentElement)attach();else document.addEventListener('DOMContentLoaded',attach,{once:true});
 }
})();
