// Exercise mobile flight against a release directory or the tailnet preview.
const {chromium}=require('playwright-core')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs')
const {countDraws}=require('./smoke_sunfold.cjs')

async function main(){
  const root=path.resolve(process.argv[2])
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']})
  try{
    const page=await browser.newPage({viewport:{width:360,height:720},hasTouch:true,isMobile:true,serviceWorkers:'block'})
    const errors=[]
    await page.addInitScript(countDraws)
    await page.addInitScript(()=>localStorage.setItem('sunfold.performance','off'))
    page.on('pageerror',e=>{errors.push(e.message);console.error(e.message)})
    page.on('console',m=>{if(m.type()==='error')errors.push(m.text());if(m.type()==='error'||m.text().includes('unavailable'))console.warn(m.text().slice(0,200))})
    const origin='https://latch.tail68850f.ts.net:8445'
    if(!process.env.LIVE)await page.route('**/*',route=>{
      const url=new URL(route.request().url()),file=path.join(root,path.basename(url.pathname)||'index.html')
      if(url.origin!==origin||!fs.existsSync(file))return route.abort()
      return route.fulfill({path:file})
    })
    async function picture(name){
      const start=await page.evaluate(()=>window.draws)
      if(await page.isHidden('#planner'))await page.waitForFunction(n=>window.draws>=n+3,start)
      assert.ok(await page.isHidden('#error'))
      assert.deepEqual(errors,[])
      const box=await page.locator('#tour').boundingBox()
      if(box)assert.ok(box.x>=0&&box.x+box.width<=360)
      if(process.env.CAPTURE)await page.screenshot({path:path.join(process.env.CAPTURE,name+'.png')})
      console.log(name,await page.textContent('#mode'),await page.textContent('#velocity'))
    }
    const mode=value=>page.waitForFunction(v=>document.querySelector('#mode').textContent===v,value,{timeout:42000})
    const tap=id=>page.tap('#'+id)
    const pin=async()=>{
      await page.keyboard.press('p')
      const s=await page.evaluate(()=>JSON.parse(localStorage['sunfold.sirocco-pins1'])[0].state)
      assert.equal(s.length,21)
      assert.equal(s[1],1)
      return s
    }
    const cdp=await page.context().newCDPSession(page)
    const touch=(type,...points)=>cdp.send('Input.dispatchTouchEvent',{type,touchPoints:points.map(([x,y],id)=>({x,y,id}))})
    await page.goto(origin+'/?sirocco'+(process.env.DETAIL?'&reconstruct':''))
    await page.waitForSelector('body[data-ready=flight]',{state:'attached'})
    await picture('gate')
    assert.equal(await page.textContent('#moon'),'Sun Gate')
    const box=await page.locator('#roll').boundingBox()
    await touch('touchStart',[box.x+box.width*.5,box.y+box.height*.5])
    let s
    for(let i=0;i<60;i++){
      await page.waitForTimeout(140)
      s=await pin()
      if(s[7]<-.2)break
    }
    await touch('touchEnd')
    assert.ok(s[7]<-.2,'did not pass through the gate')
    await picture('through')
    await page.selectOption('#voyage','1')
    await mode('Parked')
    await picture('ground')
    await page.selectOption('#voyage','2')
    await mode('Coast')
    await picture('orbit')
    const start=await pin()
    await touch('touchStart',[120,360],[240,360])
    await touch('touchMove',[111,360],[249,360])
    await touch('touchEnd')
    await page.waitForTimeout(600)
    const delta=100*(Math.hypot(...(await pin()).slice(8,11))-Math.hypot(...start.slice(8,11)))
    assert.ok(delta>0.3&&delta<1.6,'orbital trim '+delta)
    await tap('plot')
    await tap('plan')
    await tap('orbitTab')
    await picture('plan')
    assert.ok(await page.isEnabled('#execute'),await page.textContent('#altProblem'))
    await tap('execute')
    await mode('Transfer arc')
    await tap('warp')
    await tap('warp')
    await picture('arc')
    if(!process.env.QUICK){
      await mode('Coast')
      const radius=Math.hypot(...(await pin()).slice(5,8))
      assert.ok(Math.abs(radius-54.5)<.05,'arrival radius '+radius)
      await picture('arrival')
    }
    assert.deepEqual(errors,[])
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
