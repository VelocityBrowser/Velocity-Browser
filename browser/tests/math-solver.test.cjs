const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict');
const html=fs.readFileSync(path.join(__dirname,'../ui/index.html'),'utf8');
const src=html.slice(html.indexOf('function solveMathExpression('),html.indexOf('function isMathSite('));
const ctx=vm.createContext({});vm.runInContext(src,ctx);
for(const [q,answer] of [['Calculate (3/4+1/2)*8','10'],['What is 15% of 80?','12'],['Increase 200 by 15%','230'],['Decrease 90 by 10%','81'],['25 as a percentage of 80','31.25%'],['Solve 3x + 5 = 20','x = 5'],['Solve -x + 5 = 20','x = -15'],['Evaluate 2^3^2','512']]){
 assert.equal(vm.runInContext('solvePageQuestion('+JSON.stringify(q)+').answer',ctx),answer,q);
}
for(const q of ['Question 4','42','Find the area of the triangle','3x^2=27','1/0','Calculate 5 apples and 2 pears'])assert.throws(()=>vm.runInContext('solvePageQuestion('+JSON.stringify(q)+')',ctx));
const scan=fs.readFileSync(path.join(__dirname,'../ui/math-scan.js'),'utf8');
const off=vm.runInNewContext(scan,{location:{hostname:'evil.example',protocol:'https:'}});
assert.equal(off.candidates.length,0);
assert(!html.includes("['Sparx Maths','https://maths.sparx-learning.com/']"));
for(const [q,answer] of [['Calculate 6 multiplied by 7','42'],['Evaluate 5²','25'],['What is 36 divided by 4?','9']])assert.equal(vm.runInContext('solvePageQuestion('+JSON.stringify(q)+').answer',ctx),answer,q);
for(const id of ['pin','download-status','extension','pinned-extensions','vault','chatgpt'])assert(html.includes('.toolbar #'+id));
for(const id of ['reader-toggle','privacy','star','saved','performance','settings'])assert(html.includes('id="'+id+'"'));
console.log('Page maths solver and toolbar checks passed.');
