// Run with node scripts/test_motion.mjs. Test without a browser or server.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'

const source=readFileSync(new URL('../sunfold/site/performance.js',import.meta.url))
const {motionBudget,flightBudget}=await import('data:text/javascript;base64,'+source.toString('base64'))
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

// The phone measured these pass times at 330k, 809k and 2108k pixels.
// Interpolate between the measurements to exercise the controller.
globalThis.devicePixelRatio=2.5
const screen={clientWidth:400,clientHeight:843}
const ridge=[17.41,37.50,85.11],cruise=[.90,2.44,4.48],amber=[15.77,33.77,76.11]
function simulate(){
  const control=motionBudget()
  let pixels=330000,age=0
  return (duration,times,distance)=>{
    const sizes=[]
    for(let i=0;i<duration;i++){
      const x=Math.min(pixels/1000,2108)
      const [a,b,c]=times||[0,0,0]
      const ms=x<330?a*x/330:x<809?a+(b-a)*(x-330)/479:b+(c-b)*(x-809)/1299
      const sample=age%6===3?ms:0
      const ship={nearest:()=>1,distance:()=>distance}
      const next=flightBudget(control,sample,ship,screen,16.64,false)
      age=next===pixels?age+1:0
      pixels=next
      sizes.push(pixels)
    }
    return sizes
  }
}
const transfer=simulate()
const rising=transfer(180,cruise,23)
assert.equal(rising.at(-1),2150000,'free headroom can reach the display cap')
assert.ok(new Set(rising).size<=6)
assert.ok(transfer(1,cruise,12)[0]<=1080000,'anticipate the approach')
assert.ok(transfer(1,cruise,7)[0]<=810000,'clear distant budgets before arrival')
for(const heavy of [ridge,amber]){
  const close=simulate()
  const sizes=close(240,heavy,4)
  assert.equal(sizes.at(-1),250000)
  assert.equal(new Set(sizes).size,2,'stay stable after a sustained overload')
  assert.equal(close(240,cruise,20).at(-1),2150000,'recover after launch')
  assert.equal(close(90,null,20).at(-1),810000,'stale timings restore cadence fallback')
}
assert.equal(simulate()(600,null,30).at(-1),810000,'no optional queries')
console.log('Measured GPU load, approach limits and timing fallback passed')

// Reconstructed flight changes the amount of work, not canvas resolution.
const {sampleBudget}=await import('data:text/javascript;base64,'+source.toString('base64'))
const phases=sampleBudget()
const play=(n,dt,cost)=>Array.from({length:n},(_,i)=>phases(dt,false,i%6===5?cost:0)).at(-1)
assert.equal(phases(0,true,0),4)
assert.equal(play(72,16.65,14),4)
assert.equal(play(24,33.3,25),6)
assert.equal(play(96,16.65,15),6)
assert.equal(play(24,33.3,27),9)
assert.equal(play(72,16.65,8),6)
assert.equal(play(108,8.33,2),1)
assert.equal(play(1,80,0),1,'one long interval must not reset detail')
assert.equal(play(2,80,0),4,'react to sustained stalls')
assert.equal(play(36,33.3,0),6,'fallback without optional timestamps')
console.log('Display-resolution motion tiers passed')

// Replay measured means and peaks. The phone reports are summaries,
// so this checks the thresholds rather than replaying an exact trace.
for(const ms of [12.33,14.16,17.1]){
  const control=sampleBudget()
  for(let i=1;i<=180;i++)assert.equal(control(16.67,false,i%6===0?ms:0),4)
}
const descent=sampleBudget()
let count=4
for(let i=1;i<=18;i++)count=descent(1000/51,false,i%6===0?19.23:0)
assert.equal(count,6,'reduce fresh work when Amber repeatedly misses 60 Hz')
for(let i=1;i<=120;i++)assert.equal(descent(16.67,false,i%6===0?14:0),6)
