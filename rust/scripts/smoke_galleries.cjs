// Exercise the integrated tour controls and both generations of solar
// weather pins in a disposable browser profile. Capture only the game.
const {chromium}=require('playwright-core')
const {countDraws}=require('./smoke_sunfold.cjs')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs')
const origin='https://latch.tail68850f.ts.net:8445'

async function main(){
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']})
  try{
    const page=await browser.newPage({viewport:{width:360,height:720},hasTouch:true,isMobile:true,serviceWorkers:'block'})
    const errors=[]
    page.on('pageerror',e=>errors.push(e.message))
    page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
    await page.addInitScript(countDraws)
    await page.addInitScript(()=>localStorage.setItem('sunfold.performance','off'))
    if(!process.env.LIVE)await page.route('**/*',route=>{
      const url=new URL(route.request().url())
      const file=path.join(process.argv[2],path.basename(url.pathname)||'index.html')
      if(url.origin!==origin||!fs.existsSync(file))return route.abort()
      return route.fulfill({path:file})
    })
    async function picture(name){
      const start=await page.evaluate(()=>window.draws)
      await page.waitForFunction(n=>window.draws>=n+3,start)
      assert.deepEqual(errors,[])
      assert.ok(await page.isHidden('#error'),await page.textContent('#error'))
      if(process.env.CAPTURE)await page.screenshot({path:path.join(process.env.CAPTURE,name+'.png')})
      console.log(name,await page.title(),await page.innerText('#mode'))
    }
    async function open(query){
      await page.goto(origin+'/'+query)
      await page.waitForSelector('body[data-ready=flight]',{state:'attached'})
      await page.waitForFunction(()=>window.draws>=2)
    }
    for(const route of ['planetoids','relief','voyage','sun','sand']){
      await open('?'+route)
      await page.waitForSelector('#tour')
      const box=await page.locator('#tour').boundingBox()
      assert.ok(box.x>=0&&box.x+box.width<=360,route+' toolbar outside viewport')
      await picture(route)
      if(route==='voyage'){
        assert.equal(await page.locator('#voyage option').count(),12)
        await page.selectOption('#voyage','10')
        await page.waitForURL('**/?voyage=11')
        await page.waitForFunction(()=>window.draws>=2)
        assert.equal(await page.inputValue('#voyage'),'10')
      }else if(route==='relief'){
        await page.locator('#zoom').evaluate(el=>{el.value=450;el.dispatchEvent(new Event('input'))})
        await page.tap('#depth')
        assert.equal(await page.innerText('#depth'),'1 fold')
        await picture('zoom')
      }else if(route==='sand'){
        await page.tap('#depth')
        assert.equal(await page.innerText('#depth'),'Wind 4×')
      }
      await page.tap('#arrive')
      if(route==='sun'){
        await page.waitForFunction(()=>document.querySelector('#mode').textContent==='Transit')
      }else{
        await page.waitForSelector('#roll')
        await page.waitForFunction(()=>document.querySelector('#mode').textContent==='Parked')
      }
      await picture(route+'-arrival')
    }
    // Mix pins from each branch in one real flight log. A 32-value pin
    // has a solar seed where a 21-value pin would have a collar angle.
    await open('')
    await page.evaluate(async()=>{
      const {Flight}=await import('./sunfold.js')
      const ship=new Flight()
      ship.seed_sun(8712)
      const home=Array.from(ship.snapshot())
      ship.visit_sun(2)
      const sky=Array.from(ship.snapshot())
      ship.visit_sun(3)
      const sun=Array.from(ship.snapshot())
      ship.free()
      const pins=[home.slice(0,19),home,sky.slice(0,23),sun.slice(0,32),sun]
      localStorage['sunfold.orbits1']=JSON.stringify(pins.map(state=>({name:'Flight '+state.length,state})))
    })
    await open('')
    for(const [index,n] of [19,21,23,32,34].entries()){
      await page.tap('#plot')
      const rows=page.locator('#logbook .saved')
      assert.equal(await rows.count(),5)
      await rows.nth(index).locator('button').first().tap()
      await page.waitForSelector('#planner',{state:'hidden',timeout:4000})
      await picture('pin-'+n)
      await page.keyboard.press('p')
      const saved=await page.evaluate(()=>JSON.parse(localStorage['sunfold.orbits1'])[0].state)
      assert.equal(saved[1],n<23?1:4)
      assert.equal(saved.length,n<23?21:34)
      if(n>=32)assert.equal(saved[19],8712)
      // A new bookmark shifts every old row down one. Remove that copy.
      await page.tap('#plot')
      await rows.first().locator('button').last().tap()
      await page.tap('#back')
    }
    assert.deepEqual(errors,[])
    console.log('Gallery routes, zoom, transit, wind and mixed flight pins passed')
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
