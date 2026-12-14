// Run with node tests/omnibox.test.cjs (optional development test).
const assert=require('node:assert/strict');
const fs=require('node:fs'),vm=require('node:vm');
const html=fs.readFileSync(require('node:path').join(__dirname,'../ui/index.html'),'utf8');
const src=html.slice(html.indexOf('const commonSites='),html.indexOf('function positionBox()'));
const context=vm.createContext({URL,S:{settings:{search:'google'},bookmarks:[{title:'My project',url:'https://project.example.com/'}],history:[{title:'Rust docs',url:'https://docs.rs/'}]}});
vm.runInContext(src,context);
assert.equal(vm.runInContext('matches("you")[0].value',context),'https://www.youtube.com/');
assert.equal(vm.runInContext('matches("project")[0].source',context),'Bookmark');
assert.equal(vm.runInContext('matches("docs")[0].source',context),'History');
assert.equal(vm.runInContext('matches("https://www.you")[0].value',context),'https://www.youtube.com/');
assert.equal(vm.runInContext('searchUrl("hello world")',context),'https://www.google.com/search?q=hello+world');
assert.equal(vm.runInContext('direct("example.com")',context),true);
assert.equal(vm.runInContext('direct("minecraft tips")',context),false);
assert.equal(vm.runInContext('isWeb("javascript:alert(1)")',context),false);
console.log('8 omnibox logic checks passed.');
