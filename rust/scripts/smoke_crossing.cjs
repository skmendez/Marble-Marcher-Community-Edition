// Exercise Roll through the touch and keyboard handlers and read back the
// chase distance sent to WebGPU. The physics suite drives the full court.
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
    page.on('pageerror',e=>{errors.push(e.message);console.error(e.message)})
    page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
    await page.addInitScript(countDraws)
    await page.addInitScript(()=>{
      localStorage.setItem('sunfold.performance','off')
      const write=GPUQueue.prototype.writeBuffer
      GPUQueue.prototype.writeBuffer=function(buffer,offset,data,start=0,size){
        const bytes=data.BYTES_PER_ELEMENT||1
        if(!offset && (size===undefined?data.byteLength:size*bytes)>512){
          const frame=new Float32Array(data.buffer||data,(data.byteOffset||0)+start*bytes,20)
          if(Math.abs(frame[19]-.01877)<.00001)window.arm=Math.hypot(...frame.slice(16,19))/frame[19]
        }
        return write.apply(this,arguments)
      }
    })
    const origin='https://latch.tail68850f.ts.net:8445'
    if(!process.env.LIVE)await page.route('**/*',route=>{
      const url=new URL(route.request().url()),file=path.join(root,path.basename(url.pathname)||'index.html')
      if(url.origin!==origin||!fs.existsSync(file))return route.abort()
      return route.fulfill({path:file})
    })
    const cdp=await page.context().newCDPSession(page)
    const touch=(type,...points)=>cdp.send('Input.dispatchTouchEvent',{type,touchPoints:points.map(([x,y,id=0])=>({x,y,id}))})
    const tap=id=>page.tap('#'+id)
    const stage=n=>page.waitForFunction(n=>document.querySelector('#crossing').dataset.stage===String(n),n)
    async function picture(name){
      await page.waitForFunction(n=>window.draws>=n+3,await page.evaluate(()=>window.draws))
      if(process.env.CAPTURE)await page.screenshot({path:path.join(process.env.CAPTURE,name+'.png')})
      assert.deepEqual(errors,[])
      console.log(name,await page.innerText('#runName'),await page.innerText('#runHint'),await page.evaluate(()=>window.arm))
    }
    const url=origin+'/?crossing'+(process.env.DETAIL?'&reconstruct':'')
    await page.goto(url)
    await stage(0)
    await picture('crossing')
    assert.ok(await page.isHidden('#readout'))
    await touch('touchStart',[80,562])
    await touch('touchMove',[80,470])
    await page.waitForFunction(()=>window.arm>12)
    await picture('drop')
    assert.ok(await page.isVisible('#thumbstick'))
    await touch('touchEnd')
    await tap('retry')
    await touch('touchStart',[110,415])
    await touch('touchStart',[110,415],[250,415,1])
    await touch('touchMove',[60,415],[300,415,1])
    await page.waitForFunction(()=>window.arm<8)
    await touch('touchEnd')
    await tap('pause')
    await page.waitForSelector('#resume',{state:'visible'})
    await page.waitForTimeout(300)
    if(process.env.CAPTURE)await page.screenshot({path:path.join(process.env.CAPTURE,'pause.png')})
    await tap('resume')
    for(const k of ['m','l','g','o','h','p','1'])await page.keyboard.press(k)
    await page.keyboard.down('w')
    await page.waitForFunction(()=>document.querySelector('#runHint').textContent.includes('brake'))
    await page.keyboard.up('w')
    await page.keyboard.down('s')
    await stage(4)
    await page.keyboard.up('s')
    await tap('retry')
    await picture('court')
    assert.equal(await page.evaluate(()=>localStorage['sunfold.crossing1']),'4')
    assert.ok(await page.isVisible('#court'))
    assert.ok(await page.evaluate(()=>!localStorage['sunfold.orbits1']))
    await page.evaluate(()=>{localStorage['sunfold.crossing1']='11'})
    await page.reload()
    await stage(11)
    await picture('gate')
    await page.keyboard.down('ArrowUp')
    await stage(12)
    await page.keyboard.up('ArrowUp')
    await page.waitForTimeout(1400)
    if(process.env.CAPTURE)await page.screenshot({path:path.join(process.env.CAPTURE,'finish.png')})
    assert.ok(await page.isHidden('#resume'))
    await tap('replay')
    await stage(0)
    assert.ok(await page.evaluate(()=>!localStorage['sunfold.crossing1']))
    assert.deepEqual(errors,[])
    console.log('passed')
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
