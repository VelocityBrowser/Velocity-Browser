// Reuse Velocity assets at packaging time. The WebView2 shell, its IPC and its
// browser profile never run in the experiment.
const fs = require('node:fs'), path = require('node:path')
const src = path.resolve(__dirname, '../../browser')
const output = path.join(__dirname, 'app/generated')
const read = file => fs.readFileSync(path.join(src, file), 'utf8')
const html = read('ui/index.html')
function between(from,to) {
  const a = html.indexOf(from), b = html.indexOf(to,a+from.length)
  if (a<0 || b<0) throw Error('Velocity UI source has changed at ' + from)
  return html.slice(a,b)
}
const shared = [
  between('const icons=', 'function send('),
  between('function el(tag,cls,text)', 'function active()'),
  between('function installGlassTabHover(', 'const clearGlassTabHover='),
  between('const frameThemes=', 'function frameChoices('),
  between('function velocityHero()', 'function pulseWidget()')
].join('\n')
const native = read('src/control.rs')
function rules(name) {
  const m = native.match(new RegExp('const '+name+': &\\[&str\\] = &(\\[[^;]+\\]);'))
  if(!m) throw Error('Missing '+name+' domain rules')
  const names = JSON.parse(m[1])
  if(!names.length || names.some(x=> !/^[a-z0-9.-]+$/.test(x))) throw Error('Invalid domain')
  return names
}
fs.mkdirSync(output,{recursive:true})
const write = (file,data) => fs.writeFileSync(path.join(output,file),data)
write('shared.js',shared)
write('frame.css',between('<style>','</style>').slice(7))
write('domains.json',JSON.stringify([...new Set([...rules('ADS'),...rules('TRACKERS')])]))
write('media.js',read('ui/adblock.js')+'\nwindow.__velocityAds?.(true,true,true,false,true,true);')
fs.copyFileSync(path.join(src,'assets/velocity.png'),path.join(output,'velocity.png'))
