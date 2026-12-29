'use strict'
const domains = new Set(require('./generated/domains.json'))
const sites = ['youtube.com','youtube-nocookie.com','youtu.be']
const protectedSites = sites.concat(['twitch.tv','netflix.com','discord.com','meet.google.com',
  'teams.microsoft.com','teams.live.com','zoom.us','web.whatsapp.com','messenger.com',
  'slack.com','spotify.com','soundcloud.com','docs.google.com','office.com'])
function httpUrl(value) {
  if(typeof value !== 'string' || value.length>8192) return null
  const url = URL.parse(value)
  return url && ['http:','https:'].includes(url.protocol) && !url.username && !url.password ? url : null
}
function address(text) {
  if(typeof text!=='string' || text.length>8192) return null
  const s=text.trim()
  if(!s || /[\x00-\x1f\x7f]/.test(s)) return null
  if(/^https?:\/\//i.test(s)) return httpUrl(s)?.href || null
  if(!/\s/.test(s) && /^(?:localhost|\[[0-9a-f:]+\]|[^:/?#@]+\.[^:/?#@]+)(?::\d+)?([/?#]|$)/i.test(s))
    return httpUrl('https://'+s)?.href || null
  if(/^[a-z][\w+.-]*:/i.test(s)) return null
  return 'https://search.brave.com/search?q='+encodeURIComponent(s)
}
function within(host,list) {
  return list.some(d=> host===d || host.endsWith('.'+d))
}
function host(value) { return URL.parse(value)?.hostname.replace(/\.+$/,'') || '' }
function blockRequest(value,top) {
  let h=host(value)
  while(h) {
    if(domains.has(h)) return !within(host(top), sites)
    const dot=h.indexOf('.')
    if(dot<0) break
    h=h.slice(dot+1)
  }
  return false
}
function canPark(t,active,now) {
  return !!t.view && t.id!==active && !t.pinned && !t.busy && !t.edited &&
    !t.media && !t.post && now-t.lastActive>=60000 && !!httpUrl(t.url) &&
    !within(host(t.url),protectedSites)
}
function videoSite(value) { return within(host(value),['youtube.com','twitch.tv','netflix.com']) }
module.exports = {httpUrl,address,blockRequest,canPark,videoSite}
