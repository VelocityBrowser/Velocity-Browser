// Optional local regression test: node tests/start-page-artwork.test.cjs
const assert=require('node:assert/strict');
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
const helpers=html.slice(html.indexOf('function localArtwork('),html.indexOf('function siteMark('));
const ctx=vm.createContext({URL});
vm.runInContext(helpers,ctx);
const test=(expression,expected)=>assert.equal(vm.runInContext(expression,ctx),expected);
test("localArtwork('12345678-1234-1234-1234-123456789abc')",'/artwork/12345678-1234-1234-1234-123456789abc.png');
test("localArtwork('../../state.json')",'');
test("faviconSource('https://example.com/icon.png')",'');
test("faviconSource('data:image/svg+xml;base64,AAAA')",'');
test("faviconSource('data:image/png;base64,AAAA')",'data:image/png;base64,AAAA');
test("websiteOrigin('https://example.com/page')",'https://example.com');
assert(!html.includes('RUST CORE  •  NO INTERFACE ANIMATIONS  •  LOCAL START PAGE'));
assert(html.includes('Customise start page'));
console.log('Start-page artwork checks passed.');
