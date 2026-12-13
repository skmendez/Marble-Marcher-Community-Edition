// Use the real game and a separate, short-lived test identity on the preview.
// With LIVE unset, Chromium serves every byte from the local build.
const {chromium}=require('playwright-core')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs')
const {countDraws}=require('./smoke_sunfold.cjs')
const origin='https://latch.tail68850f.ts.net:8445'

async function main(){
  const root=path.resolve(process.argv[2])
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']})
  try {
    const page=await browser.newPage({viewport:{width:390,height:844},hasTouch:true,isMobile:true,
      serviceWorkers:process.env.LIVE?'allow':'block'})
    await page.addInitScript(countDraws)
    const errors=[],reports=[],statuses=[]
    page.on('pageerror',e=>errors.push(e.message))
    page.on('request',req=>{
      if(req.method()!=='POST')return
      assert.equal(req.url(),origin+'/performance')
      assert.ok(!req.headers().referer)
      reports.push(req.postDataJSON())
    })
    page.on('response',resp=>{
      if(resp.request().method()==='POST')statuses.push(resp.status())
    })
    if(!process.env.LIVE)await page.route('**/*',route=>{
      const req=route.request()
      const url=new URL(req.url())
      if(url.pathname==='/performance')return route.fulfill({status:204})
      const file=path.join(root,path.basename(url.pathname)||'index.html')
      if(url.origin!==origin||!fs.existsSync(file))return route.abort()
      return route.fulfill({path:file})
    })
    const ready=async(extra='')=>{
      await page.goto(origin+'/?perf=test'+extra)
      await page.waitForSelector('body[data-ready=flight]',{state:'attached'})
    }
    // Sample both stationary poses past the old 220 ms idle threshold.
    const stationary=async mode=>{
      await page.waitForFunction(m=>document.querySelector('#mode').textContent===m,mode)
      await page.waitForTimeout(300)
      const draws=await page.evaluate(()=>window.draws)
      await page.waitForFunction(n=>window.draws>=n+3,draws)
      assert.equal(await page.innerText('#mode'),mode)
    }
    await ready()
    assert.equal(await page.locator('#gpuMeter').count(),0)
    await stationary('Parked')
    await page.evaluate(()=>{location.hash='flight=0,1,1,1,0,-1.03814,2.71686,2.30432,0,0,0,0,0,0,1,0,0,0,1'})
    await stationary('Assist')
    await page.keyboard.press('r')
    await stationary('Parked')
    await page.tap('#plot')
    // A long deliberate pause should never appear as a slow frame.
    await page.waitForTimeout(1400)
    await page.tap('#insert')
    await page.waitForFunction(()=>document.querySelector('#mode').textContent==='Coast')
    await page.tap('#roseKey')
    await page.tap('#flightHelp')
    await page.evaluate(()=>window.dispatchEvent(new Event('pagehide')))
    await page.waitForTimeout(550)
    assert.ok(reports.some(r=>r.event==='start')&&reports.some(r=>r.event==='ready'))
    assert.ok(reports.some(r=>r.event==='sample'))
    assert.ok(reports.every(r=>r.source==='test'&&r.build.match(/^[a-f0-9]{12}$/)))
    const rows=reports.flatMap(r=>r.rows)
    assert.ok(rows.some(r=>r.task==='flight'&&r.ms>0))
    assert.ok(rows.some(r=>r.task==='look'&&r.ms>0))
    assert.ok(rows.every(r=>r.task!=='detail'),'flight switched to idle rendering')
    assert.equal(statuses.length,reports.length)
    assert.ok(statuses.every(n=>n===204),'upload status '+statuses)
    console.log('Accepted test reports',reports[0].id,reports.length,'frames',rows.reduce((s,r)=>s+r.n,0))
    const total=reports.length
    await page.tap('#guide [data-performance]')
    assert.equal(await page.locator('#guide [data-performance]').getAttribute('aria-pressed'),'false')
    await ready('&gpu=1')
    const supported=await page.evaluate(async()=>(await navigator.gpu.requestAdapter()).features.has('timestamp-query'))
    const meter=()=>page.waitForFunction(timing=>{
      const text=document.querySelector('#gpuMeter').textContent
      return /\d+\.\d fps/.test(text)&&(!timing||/\d+\.\d ms/.test(text))
    },supported)
    await meter()
    console.log('Parked measurement',await page.innerText('#gpuMeter'))
    if(process.env.CAPTURE)await page.screenshot({path:path.join(process.env.CAPTURE,'parked-gpu.png')})
    await page.tap('#plot')
    assert.equal(await page.isVisible('#gpuMeter'),false)
    await page.tap('#insert')
    await page.waitForFunction(()=>document.querySelector('#mode').textContent==='Coast')
    await meter()
    const reading=await page.innerText('#gpuMeter')
    assert.match(reading,/\d+ × \d+/)
    assert.ok(!reading.includes('%'))
    console.log('Local timing with sharing off',reading)
    if(process.env.CAPTURE)await page.screenshot({path:path.join(process.env.CAPTURE,'live-gpu.png')})
    assert.equal(reports.length,total,'opt-out did not persist')
    await page.tap('#roseKey')
    await page.tap('#flightHelp')
    await page.tap('#guide [data-performance]')
    await page.waitForTimeout(500)
    assert.ok(reports.length>total)
    assert.notEqual(reports.at(-1).id,reports[0].id)
    assert.deepEqual(errors,[])
    console.log('Browser opt-out, reload and fresh session verified')
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
