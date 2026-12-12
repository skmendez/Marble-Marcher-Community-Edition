// Run with node scripts/test_motion.mjs. Test without a browser or server.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'

const source=readFileSync(new URL('../sunfold/site/performance.js',import.meta.url))
const {motionBudget}=await import('data:text/javascript;base64,'+source.toString('base64'))
const sample=motionBudget()
const run=(n,ms)=>Array.from({length:n},()=>sample(ms,false)).at(-1)
assert.equal(sample(1400,true),330000)
assert.equal(run(300,16.67),810000)
assert.equal(sample(250,false),810000,'one stall should not drop resolution')
assert.equal(run(300,33.33),330000,'regular 30 Hz should not drive us down to 85k')
assert.ok(run(8,70)<200000,'respond promptly to severe pressure')
assert.equal(run(60,70),85000)
assert.equal(run(1000,16.67),810000)
const irregular=motionBudget()
let prev=0, changes=0, lowest=Infinity
for(let i=0;i<300;i++)prev=irregular(16.67,false)
assert.equal(prev,810000)
for(let i=0;i<360;i++){
  // Alternating fast and expensive spans used to repeatedly resize.
  const next=irregular(i%30<20?16.67:30,false)
  if(prev && prev!==next)changes++
  prev=next
  lowest=Math.min(lowest,next)
}
assert.ok(changes>0 && changes<6)
assert.ok(lowest>=330000)

// Model the ridge run, where about a third of submissions took two
// refreshes. The phone report contains counts, not a frame-by-frame trace.
const pan=motionBudget()
for(let i=0;i<49;i++)prev=pan(16.67,false)
assert.equal(prev,410000)
for(let i=0;i<2;i++)pan(16.67,false) // resize settling time
for(let i=0;i<12;i++)prev=pan(i%3===2?33.33:16.67,false)
assert.equal(prev,330000,'respond to repeated misses inside 12 frames')
for(let i=0;i<96;i++)prev=pan(i%3===2?33.33:16.67,false)
assert.equal(prev,330000,'mixed refreshes should keep the starting tier')
for(let i=0;i<50;i++)prev=pan(16.67,false)
assert.equal(prev,330000,'brief headroom should not immediately resize again')
for(let i=0;i<24;i++)prev=pan(16.67,false)
assert.equal(prev,410000)
console.log('Motion quality tests passed, mixed cadence resizes',changes)
