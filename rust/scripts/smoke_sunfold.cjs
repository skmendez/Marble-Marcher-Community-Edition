/**
 * Optional Chromium test. Route the built files in memory, without opening
 * another socket. LIVE=1 runs against the tailnet preview instead.
 */
const {chromium} = require('playwright-core')
const assert = require('node:assert/strict')
const path = require('node:path')
const fs = require('node:fs')

// Observe actual submissions without replacing the device or canvas.
function countDraws() {
  window.draws = 0
  const submit = GPUQueue.prototype.submit
  GPUQueue.prototype.submit = function(buffers) {
    window.draws++
    return submit.call(this, buffers)
  }
}

async function main() {
  const root = path.resolve(process.argv[2])
  const browser = await chromium.launch({
    executablePath:process.env.CHROMIUM,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']
  })
  try {
    const page = await browser.newPage({viewport:{width:390,height:844},hasTouch:true})
    const errors = []
    page.on('pageerror', e => errors.push(e.message))
    page.on('console', m => { if (m.type()==='error') errors.push(m.text()) })
    await page.addInitScript(countDraws)
    const origin = 'https://latch.tail68850f.ts.net:8445'
    if (!process.env.LIVE) await page.route('**/*', route => {
      const url = new URL(route.request().url())
      const file = path.join(root,path.basename(url.pathname) || 'index.html')
      if (url.origin !== origin || !fs.existsSync(file)) return route.abort()
      return route.fulfill({path:file})
    })
    await page.goto(origin)
    const ready = () => page.waitForSelector('body[data-ready]',{state:'attached'})
    const memory = () => page.evaluate(() => JSON.parse(localStorage.getItem('sunfold.atlas1')))
    const control = id => page.locator('#'+id)
    const pressed = id => control(id).getAttribute('aria-pressed')
    const tap = async id => {
      if (await control(id).evaluate(el=>el.closest('#tools')?.hidden)) await page.tap('#open')
      await page.tap('#'+id)
    }
    const dial = (id, value) => control(id).evaluate((el,n) => {
      el.value = n
      el.dispatchEvent(new Event('input'))
    },value)
    await ready()
    assert.equal(await control('hud').innerText(),'')
    assert.equal(await control('tools').isVisible(),false)
    await page.waitForFunction(()=>window.draws>=2 && document.querySelector('#world').width>320)
    const n = await page.evaluate(()=>window.draws)
    await page.waitForTimeout(1000)
    assert.equal(await page.evaluate(()=>window.draws), n, 'still view kept rendering')
    // On software adapters also check that the presentation buffer filled
    // the whole image, including a non-aligned right edge.
    const filled=await page.evaluate(()=>{
      const canvas=document.querySelector('#world')
      const ctx=canvas.getContext('2d')
      if (!ctx) return true
      const {width:w,height:h}=canvas
      const pixels=ctx.getImageData(0,0,w,h).data
      return w>320 && pixels.at(-1)===255 && new Set(pixels).size>100
    })
    assert.ok(filled, 'empty WebGPU frame')
    console.log('Motion and refined view submitted, idle draws 0')
    if (process.argv[3]) await page.screenshot({path:process.argv[3]})
    await tap('audio')
    assert.equal(await pressed('audio'),'true')
    await tap('tune')
    await dial('fold',.32)
    await dial('cut',.65)
    await dial('sun',.6)
    await dial('radius',-1)
    await tap('dismiss')
    await tap('pinView')
    const saved = (await memory()).pins[0].view
    assert.ok(Math.abs(saved[8]-.32)<.001)
    assert.ok(Math.abs(saved[18]-.65)<.001)
    assert.equal(saved[5],-1)
    await tap('atlas')
    await tap('land2')
    await page.touchscreen.tap(188,310)
    await page.waitForSelector('#seek[aria-pressed=true]',{state:'attached'})
    assert.equal(await pressed('seek'),'true')
    await page.mouse.move(182,350)
    await page.mouse.down()
    await page.mouse.move(245,395,{steps:5})
    await page.mouse.up()
    await tap('pinView')
    const orbited = (await memory()).pins[0].view
    assert.ok(Math.abs(orbited[0]-10.5)>.01, 'surface orbit did not change position')
    await tap('open')
    await page.touchscreen.tap(195,300)
    await page.waitForSelector('#seek[aria-pressed=false]',{state:'attached'})
    await tap('hide')
    assert.ok(!await control('hud').isVisible())
    await page.touchscreen.tap(120,400)
    assert.ok(await control('hud').isVisible())
    await tap('atlas')
    await page.locator('.saved button').nth(3).tap()
    await tap('pinView')
    assert.deepEqual((await memory()).pins[0].view,saved)
    console.log('Cut, tuning, light, orbit, quiet view, pin and recall verified')

    await tap('atlas')
    await tap('land0')
    await page.keyboard.press('Space')
    await page.waitForSelector('#phase[aria-pressed=true]',{state:'attached'})
    // Fly the opening stretch on the touch pad, finish with keyboard.
    const pad = await control('stick').boundingBox()
    const cdp = await page.context().newCDPSession(page)
    const touch = (type,touchPoints) => cdp.send('Input.dispatchTouchEvent',{type,touchPoints})
    await touch('touchStart',[{x:pad.x+pad.width*.5,y:pad.y+pad.height*.16}])
    await page.waitForTimeout(1350)
    await touch('touchEnd',[])
    await tap('pinView')
    const progress = (await memory()).pins[0].view[2]
    assert.ok(progress < 3.54 && progress > 1, 'touch flight did not advance')
    await page.keyboard.down('w')
    await page.waitForFunction(()=>JSON.parse(localStorage.getItem('sunfold.atlas1')).voices===1,
      undefined,{timeout:45000})
    await page.keyboard.up('w')
    await page.reload()
    await ready()
    await tap('atlas')
    assert.equal(await page.locator('#land0 [aria-label=Awake]').count(),1)
    assert.equal(await page.locator('.saved').count(),4)
    await page.goto(origin+'/#view='+saved.join(','))
    await page.waitForSelector('#hud')
    await tap('pinView')
    assert.deepEqual((await memory()).pins[0].view,saved)
    assert.deepEqual(errors,[])
    console.log('Touch and keyboard flight, voice, persistence and shared URL verified')
  } finally { await browser.close() }
}

main().catch(e=>{ console.error(e); process.exitCode = 1 })
