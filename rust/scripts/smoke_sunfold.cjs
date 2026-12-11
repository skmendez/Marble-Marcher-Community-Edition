/**
 * Optional Chromium test. Route the built files in memory, without opening
 * another socket. READBACK=1 is for hosts where Dawn can render but Chromium
 * can't composite the swapchain. Only the presentation target is replaced.
 */
const {chromium} = require('playwright-core')
const assert = require('node:assert/strict')
const path = require('node:path')
const fs = require('node:fs')

function readableSurface() {
  let target, device, canvas
  GPUCanvasContext.prototype.configure = function(config) {
    device = config.device
    const {width, height} = this.canvas
    target?.destroy()
    target = device.createTexture({
      size:[width,height], format:config.format, viewFormats:config.viewFormats,
      usage:GPUTextureUsage.COPY_SRC | GPUTextureUsage.RENDER_ATTACHMENT
    })
    canvas ??= document.createElement('canvas')
    canvas.width = width
    canvas.height = height
    canvas.style.pointerEvents = 'none'
    this.canvas.style.opacity = '0'
    this.canvas.after(canvas)
  }
  GPUCanvasContext.prototype.getCurrentTexture = () => target

  // The fake surface provides no compositor backpressure. Wait before
  // scheduling more work so a software adapter won't accumulate frames.
  const raf = window.requestAnimationFrame.bind(window)
  window.requestAnimationFrame = cb => raf(async () => {
    if (device) await device.queue.onSubmittedWorkDone()
    cb(performance.now())
  })
  window.presentFrame = async () => {
    const {width,height,format} = target
    const stride = Math.ceil(width * 4 / 256) * 256
    const buffer = device.createBuffer({
      size:stride*height, usage:GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ
    })
    const encoder = device.createCommandEncoder()
    encoder.copyTextureToBuffer({texture:target},{buffer,bytesPerRow:stride},[width,height])
    device.queue.submit([encoder.finish()])
    await buffer.mapAsync(GPUMapMode.READ)
    const raw = new Uint8ClampedArray(buffer.getMappedRange())
    const frame = new ImageData(width,height)
    for (let y=0; y<height; y++)
      frame.data.set(raw.subarray(y*stride,y*stride+width*4),y*width*4)
    if (format.startsWith('bgra')) {
      for (let i=0; i<frame.data.length; i+=4) {
        const red = frame.data[i+2]
        frame.data[i+2] = frame.data[i]
        frame.data[i] = red
      }
    }
    canvas.getContext('2d').putImageData(frame,0,0)
    buffer.destroy()
    return new Set(frame.data).size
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
    if (process.env.READBACK) await page.addInitScript(readableSurface)
    const origin = 'https://latch.tail68850f.ts.net:5185'
    await page.route('**/*', route => {
      const url = new URL(route.request().url())
      const file = path.join(root,path.basename(url.pathname) || 'index.html')
      if (url.origin !== origin || !fs.existsSync(file)) return route.abort()
      return route.fulfill({path:file})
    })
    await page.goto(origin)
    await page.waitForSelector('#play')
    if (process.env.READBACK) {
      await page.waitForTimeout(1200)
      assert.ok(await page.evaluate(()=>window.presentFrame()) > 100, 'empty WebGPU frame')
    }
    if (process.argv[3]) await page.screenshot({path:process.argv[3]})
    await page.tap('#play')
    await page.waitForSelector('#pause')
    await page.mouse.move(160,280)
    await page.mouse.down()
    // Drive the same pointer handlers as a finger. The progress bar is our
    // only observation of position. First Light is 144 m from start to finish.
    await page.evaluate(() => {
      const canvas = document.querySelector('#world')
      const follow = () => {
        const scale = document.querySelector('#bar i').style.transform
        const z = 4.5 + parseFloat(scale.slice(7))*144
        const x = z < 17 ? 0 : z < 45 ? -2 : z < 74 ? 2 : z < 121 ? 3 : 0
        canvas.dispatchEvent(new PointerEvent('pointermove',{pointerId:1,clientX:160+x*39}))
        if (!document.querySelector('#running').hidden) requestAnimationFrame(follow)
      }
      follow()
    })
    await page.waitForSelector('#results',{timeout:45000})
    await page.mouse.up()
    assert.equal(await page.locator('.row.lit').count(),3)
    assert.match(await page.locator('#score').innerText(),/0 falls/)
    console.log('First Light',await page.locator('#results h2').innerText())
    await page.reload()
    await page.waitForSelector('#play')
    assert.equal(await page.locator('#courseName').textContent(),'Cloudbreak')
    assert.deepEqual(errors,[])
    console.log('Clean run, all marks, next course unlocked after reload')
  } finally { await browser.close() }
}

main().catch(e=>{ console.error(e); process.exitCode = 1 })
