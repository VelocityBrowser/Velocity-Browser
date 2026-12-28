/* Shared, local-only preferences. */
var VelocityTheme = (() => {
  'use strict';
  const palettes = {
    frost: { label: 'Frost Glass', accent: '#93e8ff', sample: ['#153054','#235888','#13616d'] },
    aurora: { label: 'Aurora', accent: '#d9c5ff', sample: ['#241b41','#4a3572','#17564e'] },
    midnight: { label: 'Midnight', accent: '#a8caff', sample: ['#101722','#233447','#192332'] },
    crimson: { label: 'Velocity Red', accent: '#ffa6b8', sample: ['#1c131d','#562537','#421b2e'] }
  };
  const defaults = { enabled: true, palette: 'frost', customAccent: '', excludedHosts: [] };
  function settings(value = {}) {
    return {
      enabled: value.enabled !== false,
      palette: Object.hasOwn(palettes, value.palette) ? value.palette : defaults.palette,
      customAccent: typeof value.customAccent === 'string' && /^#[0-9a-f]{6}$/i.test(value.customAccent) ? value.customAccent : '',
      excludedHosts: Array.isArray(value.excludedHosts) ? value.excludedHosts.filter(x => typeof x === 'string') : []
    };
  }
  function hostname(url) {
    try { const u = new URL(url); return /^https?:$/.test(u.protocol) ? u.hostname : ''; }
    catch { return ''; }
  }
  return { palettes, defaults, settings, hostname };
})();
