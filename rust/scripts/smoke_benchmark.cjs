// Run a real six-scene pass in a portrait browser. Tests use the isolated
// telemetry source even when LIVE=1 points at the deployed preview.
const {chromium}=require('playwright-core')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs')
const origin='https://latch.tail68850f.ts.net:8445'
async function main(){
  const root=path.resolve(process.argv[2])
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']})
  try{
    const gpuCheck=!!process.env.GPU_CHECK
    const disableTiming=!!process.env.NO_TIMING&&!process.env.LIVE
    const page=await browser.newPage({viewport:{width:390,height:844},hasTouch:true,isMobile:true,
      deviceScaleFactor:gpuCheck?2.5:1})
    // Chromium headless has no Android app window. Emulate its initial
    // display mode while retaining real fullscreen requests and WebGPU.
    if(process.env.STANDALONE)await page.addInitScript(()=>{
      const media=window.matchMedia.bind(window)
      window.matchMedia=q=>media(q==='(display-mode: standalone)'?
        (document.fullscreenElement?'not all':'all'):q)
    })
    const errors=[],reports=[],statuses=[]
    page.on('pageerror',e=>{errors.push(e.message);console.error(e.message)})
    page.on('console',m=>{if(m.type()==='error')console.error(m.text().slice(0,200))})
    page.on('request',req=>{if(req.method()==='POST')reports.push(req.postDataJSON())})
    page.on('response',resp=>{if(resp.request().method()==='POST')statuses.push(resp.status())})
    if(!process.env.LIVE)await page.route('**/*',route=>{
      const url=new URL(route.request().url())
      if(url.pathname==='/performance')return route.fulfill({status:204})
      const name=url.pathname==='/perf'?'perf.html':path.basename(url.pathname)
      const file=path.join(root,name)
      if(!name||url.origin!==origin||!fs.existsSync(file))return route.abort()
      if(name==='renderer.js'&&disableTiming){
        const body=fs.readFileSync(file,'utf8').replace(',survey,timings)',',survey,false)')
        return route.fulfill({contentType:'text/javascript',body})
      }
      return route.fulfill({path:file})
    })
    async function picture(name){
      if(process.env.CAPTURE)await page.screenshot({path:path.join(process.env.CAPTURE,'perf-'+name+'.png'),fullPage:true,scale:'css'})
    }
    const tap=id=>page.tap('#'+id,{timeout:5000})
    const windows=()=>page.evaluate(()=>performance.getEntriesByType('measure')
      .filter(e=>e.name.startsWith('Sunfold · ')&&e.duration>0).length)
    const done=async()=>{
      await page.waitForSelector('#dashboard',{timeout:process.env.HD||process.env.AMBER?240000:100000})
      await page.waitForTimeout(300)
      assert.equal(await page.evaluate(()=>document.fullscreenElement),null)
      console.log(await page.innerText('#notice'))
    }
    await page.goto(origin+'/perf?perf=test')
    await page.waitForSelector('article')
    assert.equal(await page.innerText('#launchMode'),process.env.STANDALONE?'Installed app':'Fullscreen')
    assert.equal(await page.getAttribute('footer a','href'),'/?gpu=1')
    await page.evaluate(()=>{
      if(navigator.userAgentData){
        const ua=Object.getPrototypeOf(navigator.userAgentData)
        ua.getHighEntropyValues=async()=>({model:'Test handset'})
      }
    })
    await page.tap('#about summary')
    await page.waitForFunction(()=>document.querySelector('#device').textContent.length>0)
    if(await page.evaluate(()=>!!navigator.userAgentData))assert.match(await page.innerText('#device'),/Test handset/)
    assert.equal(await page.evaluate(()=>document.body.scrollWidth),390)
    await page.tap('#about summary')
    await page.evaluate(()=>scrollTo(0,0))
    await picture('mobile')
    assert.equal(await page.locator('article').count(),6)
    assert.equal(await page.evaluate(()=>document.body.scrollWidth),390)
    if(process.env.AMBER){
      await tap('amber')
      await page.waitForFunction(()=>document.fullscreenElement&&document.querySelector('#resolution').textContent.includes('1080'))
      await done()
      await picture('amber')
      const read=()=>page.evaluate(()=>JSON.parse(localStorage['sunfold.amber1']))
      const result=await read()
      assert.equal(await windows(),6)
      assert.equal(result.width,1080)
      assert.equal(result.height,1920)
      assert.equal(result.results.length,6)
      assert.ok(result.results.every(r=>r.mode==='Rebuilt'&&r.kpx===518&&r.route==='Amber descent'&&r.fps>0&&r.p95>0))
      assert.deepEqual(statuses,[204,204])
      assert.equal(reports[1].event,'ready')
      assert.ok(reports.every(r=>r.standalone===!!process.env.STANDALONE))
      assert.deepEqual(reports[1].rows.map(r=>r.scene),[4,4,4,4,4,4])
      assert.ok(reports[1].rows.every(r=>r.lo===518&&r.hi===518&&r.n===1+r.bins.reduce((a,b)=>a+b)))
      await page.reload()
      await page.waitForSelector('#amberResults')
      assert.equal(await page.locator('#amberResults tbody tr').count(),6)
      assert.equal(await page.isVisible('#motionResults'),false)
      assert.deepEqual(await read(),result)
      assert.deepEqual(errors,[])
      console.log('Six fullscreen 1080p Amber repeats, reports and reload passed')
      return
    }
    if(process.env.HD){
      await tap('hd')
      await page.waitForFunction(()=>document.fullscreenElement&&document.querySelector('#resolution').textContent.includes('1080'))
      await picture('1080p-run')
      await done()
      await picture('1080p')
      const read=()=>page.evaluate(()=>JSON.parse(localStorage['sunfold.motion1']))
      const result=await read()
      assert.equal(await windows(),6)
      assert.equal(result.width,1080)
      assert.equal(result.height,1920)
      assert.deepEqual(result.results.map(r=>r.kpx),[518,2074,2074,518,518,2074])
      assert.ok(result.results.every(r=>r.fps>0&&r.p95>0&&r.frames>=2))
      assert.deepEqual(statuses,[204,204])
      assert.equal(reports[1].event,'ready')
      assert.deepEqual(reports[1].rows.map(r=>r.scene),[0,0,1,1,4,4])
      assert.ok(reports[1].rows.every(r=>r.n===1+r.bins.reduce((a,b)=>a+b)))
      const flights=await page.evaluate(async()=>{
        const {Flight}=await import('./sunfold.js')
        const {movingFlight,passes1080}=await import('./routes.js')
        return passes1080.map(({scene})=>[7,90].map(hz=>{
          const pilot=new Flight(),step=movingFlight(pilot,scene)
          const poses=[]
          for(let i=0;i<=4*hz;i++){
            step(i/hz)
            if(!(i%hz))poses.push(Array.from(pilot.snapshot()))
          }
          pilot.free()
          return poses
        }))
      })
      for(const [a,b] of flights){
        assert.deepEqual(a,b)
        assert.notDeepEqual(a[0].slice(5,8),a[4].slice(5,8))
        assert.notDeepEqual(a[0].slice(11,15),a[4].slice(11,15))
        assert.notDeepEqual(a[0].slice(15,19),a[4].slice(15,19))
      }
      await page.reload()
      await page.waitForSelector('#motionResults')
      assert.deepEqual(await read(),result)
      assert.deepEqual(errors,[])
      console.log('Fullscreen 1080p motion, matching flight paths, reports and reload passed')
      return
    }
    if(process.env.SHADER){
      const read=()=>page.evaluate(()=>JSON.parse(localStorage['sunfold.shader1']))
      await tap('shader')
      await done()
      await picture('shader')
      const result=await read()
      assert.equal(await windows(),18)
      assert.equal(await page.evaluate(()=>document.body.scrollWidth),390)
      const supported=!disableTiming&&await page.evaluate(async()=>(await navigator.gpu.requestAdapter()).features.has('timestamp-query'))
      assert.equal(result.timed,supported)
      assert.deepEqual(result.views.map(v=>v.route),['Bloom Sea','Amber Vault'])
      assert.deepEqual(statuses,[204,204,204])
      assert.ok(reports.every(r=>r.page==='benchmark'&&r.source==='test'))
      for(const [i,view] of result.views.entries()){
        const report=reports.slice(1).find(r=>r.rows[0].scene===(i?4:0))
        assert.equal(report.event,'ready')
        assert.equal(report.rows.length,18)
        assert.ok(JSON.stringify(report).length<=8192)
        assert.deepEqual(view.pairs.map(p=>p.key),
          ['','BOUNDS','RAYS','NORMALS','SHADOWS','OCCLUSION','NOISE','AIR','HULL'])
        for(const [j,test] of view.pairs.flatMap(p=>[p.full,p.changed]).entries()){
          const row=report.rows[j]
          assert.equal(row.n,test.count)
          assert.equal(row.probes,test.samples)
          assert.equal(row.lo,Math.round(result.width*result.height/1000))
          assert.equal(row.kpx,row.lo*row.n)
          assert.equal(row.hi,row.lo)
          assert.ok(!row.bins.some(Boolean)&&test.wall>0)
          if(supported)assert.ok(test.samples>0&&test.gpu>0)
          else assert.equal(test.gpu,null)
        }
      }
      console.log(await page.innerText('#shaderResults table'))
      await page.reload()
      await page.waitForSelector('#shaderResults')
      await page.tap('[data-performance]')
      await tap('shader')
      await page.waitForTimeout(600)
      await tap('stop')
      await done()
      assert.deepEqual(await read(),result)
      assert.equal(reports.length,3)
      assert.deepEqual(errors,[])
      console.log('Shader profiles, matched pairs, uploads, reload and cancellation passed')
      return
    }
    if(process.env.FULLSCREEN){
      const read=()=>page.evaluate(()=>JSON.parse(localStorage['sunfold.screen1']))
      const full=value=>page.waitForFunction(v=>!!document.fullscreenElement===v,value,{timeout:50000})
      await tap('fullscreen')
      await full(true)
      // Simulate disappearing Android navigation bars even when headless
      // Chromium leaves its viewport unchanged in fullscreen.
      await page.setViewportSize({width:390,height:912})
      await full(false)
      await page.setViewportSize({width:390,height:844})
      await done()
      await picture('fullscreen')
      const result=await read()
      assert.equal(await windows(),4)
      assert.equal(await page.evaluate(()=>document.body.scrollWidth),390)
      assert.deepEqual(result.modes.map(m=>m.name),['Fullscreen','Tab'])
      assert.notEqual(result.modes[0].size,result.modes[1].size)
      assert.ok(Math.abs(result.width*result.height-330000)<1000)
      const supported=!disableTiming&&await page.evaluate(async()=>(await navigator.gpu.requestAdapter()).features.has('timestamp-query'))
      for(const m of result.modes){
        assert.ok(m.hz>0)
        assert.deepEqual(m.steps.map(s=>s.name),['Open space','Bloom Sea'])
        for(const s of m.steps){
          console.log(m.name,s.name,s.fps.toFixed(2),s.pass?.toFixed(2),'ms',s.samples,'samples')
          assert.ok(s.duration>=4000&&s.windows.length===4&&s.fps>0)
          if(supported)assert.ok(s.samples>0&&s.pass>0)
          else assert.equal(s.pass,null)
        }
      }
      assert.deepEqual(statuses,[204,204])
      assert.ok(reports.every(r=>r.page==='benchmark'&&r.source==='test'))
      assert.equal(reports[1].event,'ready')
      const rows=reports[1].rows
      assert.equal(rows.length,18)
      for(const [i,row] of rows.entries()){
        assert.equal(row.scene,i%9>0&&i%9<=4?2:0)
        assert.equal(row.lo,i%9?Math.round(result.width*result.height/1000):0)
        assert.equal(row.hi,row.lo)
        assert.equal(row.n,row.bins.reduce((a,b)=>a+b))
      }
      await page.reload()
      await page.waitForSelector('#screenResults')
      await page.tap('[data-performance]')
      await tap('fullscreen')
      await full(true)
      await page.evaluate(()=>document.exitFullscreen())
      await done()
      assert.match(await page.innerText('#notice'),/stopped/i)
      await tap('fullscreen')
      await full(true)
      await tap('stop')
      await done()
      assert.equal(await page.evaluate(()=>document.fullscreenElement),null)
      await page.evaluate(()=>{document.documentElement.requestFullscreen=()=>Promise.reject(Error())})
      await tap('fullscreen')
      await done()
      assert.match(await page.innerText('#notice'),/blocked/)
      assert.deepEqual(await read(),result)
      assert.equal(reports.length,2)
      assert.deepEqual(errors,[])
      console.log('Fullscreen comparison, viewport changes, reporting, interruption and denial passed')
      return
    }
    if(process.env.STEADY){
      await tap('steady')
      await page.waitForFunction(()=>document.querySelector('#title').textContent==='Idle',null,{timeout:50000})
      await picture('steady-idle')
      await done()
      await picture('steady')
      const read=()=>page.evaluate(()=>JSON.parse(localStorage['sunfold.steady1']))
      const result=await read()
      assert.equal(await windows(),3)
      assert.equal(await page.evaluate(()=>document.body.scrollWidth),390)
      assert.equal(await page.locator('#steadyResults .bars i').count(),36)
      assert.deepEqual(result.steps.map(s=>s.name),['Active','Idle','Resume'])
      assert.equal(reports.length,2)
      assert.deepEqual(statuses,[204,204])
      assert.equal(reports[1].event,'ready')
      assert.equal(reports[1].rows.length,18)
      assert.ok(reports.every(r=>r.page==='benchmark'&&r.source==='test'))
      assert.ok(!JSON.stringify(reports).includes('Test handset'))
      for(const row of reports[1].rows){
        assert.ok(row.n>=1&&row.bins.reduce((a,b)=>a+b)===row.n&&row.probes<=row.n)
        assert.ok(row.lo===row.hi&&Math.abs(row.lo-330)<=1&&!row.resizes)
      }
      const supported=!disableTiming&&await page.evaluate(async()=>(await navigator.gpu.requestAdapter()).features.has('timestamp-query'))
      for(const s of result.steps){
        console.log(s.name,s.fps.toFixed(2),s.pass?.toFixed(2),'ms',s.samples,'samples')
        assert.ok(s.duration>=6000&&s.windows.length===6)
        assert.ok(s.longGaps>=0&&s.longGaps<=100)
        if(s.name==='Idle'){
          assert.ok(s.fps<2.3)
          assert.equal(s.longGaps,100)
        }
        if(supported)assert.ok(s.samples>0&&s.pass>0)
        else assert.equal(s.pass,null)
      }
      await page.reload()
      await page.waitForSelector('#steadyResults')
      await page.tap('[data-performance]')
      await tap('steady')
      await page.waitForTimeout(600)
      await tap('stop')
      await done()
      assert.deepEqual(await read(),result)
      assert.equal(reports.length,2)
      assert.deepEqual(errors,[])
      console.log('Fixed view, phases, upload, reload and cancellation passed')
      return
    }
    if(gpuCheck){
      await tap('gpuCheck')
      await page.waitForSelector('#probeResults',{timeout:110000})
      await done()
      await picture('gpu')
      const read=()=>page.evaluate(()=>JSON.parse(localStorage['sunfold.gpu1']))
      const result=await read()
      console.log('Browser Hz',result.hz,result.backend)
      assert.ok(result.hz>0 && result.samples.length===9)
      assert.equal(await windows(),9)
      assert.ok(!JSON.stringify(reports).includes('Test handset'))
      for(const s of result.samples){
        assert.ok(s.passes>0 && s.wallMs>0 && s.rate>0)
        assert.ok(s.gpuMs===null || s.gpuMs>0)
        console.log(s.route,s.kpx,s.passes,s.wallMs.toFixed(2),s.gpuMs?.toFixed(2))
      }
      assert.equal(await page.evaluate(()=>document.body.scrollWidth),390)
      assert.equal(reports.length,2)
      assert.equal(reports[1].event,'ready')
      assert.equal(reports[1].rows.length,10)
      assert.ok(reports.every(r=>r.page==='benchmark'&&r.source==='test'))
      assert.deepEqual(statuses,[204,204])
      await page.reload()
      await page.waitForSelector('#probeResults')
      await page.tap('[data-performance]')
      await tap('gpuCheck')
      await page.waitForTimeout(300)
      await tap('stop')
      await done()
      assert.deepEqual(await read(),result)
      assert.equal(reports.length,2)
      assert.deepEqual(errors,[])
      console.log('Offscreen passes, reporting, saved results, opt-out and cancellation passed')
      return
    }
    await tap('run')
    await page.waitForTimeout(4000)
    await picture('running')
    await done()
    await picture('all')
    assert.equal(await page.locator('.reading:visible').count(),6)
    assert.equal(await windows(),6)
    assert.ok(!JSON.stringify(reports).includes('Test handset'))
    assert.equal(reports.filter(r=>r.event==='sample').length,6)
    assert.ok(reports.every(r=>r.source==='test'&&r.page==='benchmark'))
    assert.ok(statuses.length===reports.length && statuses.every(n=>n===204))
    assert.ok(!await page.evaluate(()=>localStorage['sunfold.atlas1']||localStorage['sunfold.orbits1']))
    const results=await page.evaluate(()=>Object.values(JSON.parse(localStorage['sunfold.bench1']))[0])
    for(const result of results){
      assert.ok(result.fps>0&&result.p95>0&&result.n>2)
      console.log(result.route,result.n,result.fps.toFixed(2),result.kpx)
    }
    // Repeat the solver with very different submission cadences, including
    // visits to other destinations. Both the pose and the light must match.
    const poses=await page.evaluate(async()=>{
      const {Flight}=await import('./sunfold.js')
      const {routes,replay}=await import('./routes.js')
      const shared=new Flight()
      const flights=routes.map(()=>new Flight())
      function simulate(ship,step,hz){
        const samples=[]
        for(let i=0;i<=6*hz;i++){
          step(i/hz)
          if(i%hz===0)samples.push([ship.voices(),...ship.snapshot()])
        }
        return samples
      }
      try{
        const steps=routes.map((route,i)=>replay(flights[i],route))
        return [routes.map(route=>simulate(shared,replay(shared,route),7)),
          flights.map((ship,i)=>simulate(ship,steps[i],90))]
      }finally{
        shared.free()
        for(const ship of flights)ship.free()
      }
    })
    assert.deepEqual(poses[0],poses[1])
    await page.tap('article .solo')
    await done()
    await picture('details')
    assert.ok((await page.locator('.reading small').first().textContent()).includes('fps'))
    const download=page.waitForEvent('download')
    await tap('download')
    const data=JSON.parse(fs.readFileSync(await (await download).path(),'utf8'))
    assert.equal(data.scenarios.length,6)
    await page.reload()
    await page.waitForSelector('.reading')
    await page.tap('label:nth-child(2)')
    assert.equal(await page.locator('.reading:visible').count(),0)
    await page.tap('article .solo')
    await done()
    assert.equal(reports.at(-1).rows[0].task,'330k')
    assert.ok(Math.abs(reports.at(-1).rows[0].lo-330)<=1)
    await tap('run')
    await page.waitForTimeout(900)
    await tap('stop')
    await done()
    assert.equal(await page.locator('.reading:visible').count(),1)
    await page.setViewportSize({width:1250,height:820})
    await page.waitForTimeout(300)
    assert.equal(await page.locator('.reading:visible').count(),0)
    await picture('desktop')
    assert.deepEqual(errors,[])
    console.log('Suite, comparison, download, reload, fixed budget and cancellation passed')
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
