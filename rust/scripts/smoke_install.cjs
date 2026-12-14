// Live HTTPS or intercepted local assets, installability checks and service worker. Keep the temporary
// browser profile separate from personal data. No app is installed on the OS.
const {chromium}=require('playwright-core')
const assert=require('node:assert/strict')
const path=require('node:path')
const fs=require('node:fs')
const origin=process.argv[2]?'http://localhost':'https://latch.tail68850f.ts.net:8445'

async function main(){
  const context=await chromium.launchPersistentContext('',{
    executablePath:process.env.CHROMIUM,viewport:{width:390,height:844},hasTouch:true,isMobile:true,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']
  })
  try{
    // A build directory lets the integrator run install checks before
    // deployment. Intercept worker requests as well as page requests.
    const root=process.argv[2]
    if(root)await context.route('**/*',route=>{
      const url=new URL(route.request().url())
      const name=url.pathname==='/perf'?'perf.html':path.basename(url.pathname)||'index.html'
      const file=path.join(root,name)
      if(url.origin!==origin||!fs.existsSync(file))return route.abort()
      return route.fulfill({path:file})
    })
    const page=await context.newPage()
    const errors=[]
    page.on('pageerror',e=>errors.push(e.message))
    const client=await context.newCDPSession(page)
    await client.send('Page.enable')
    await page.goto(origin+'/perf#install')
    await page.waitForFunction(async()=>!!(await navigator.serviceWorker.getRegistration())?.active)
    const {manifest,errors:problems}=await client.send('Page.getAppManifest')
    assert.deepEqual(problems,[])
    assert.equal(manifest.display,'kStandalone')
    assert.equal(manifest.shortcuts[0].url,origin+'/perf#amber')
    assert.deepEqual((await client.send('Page.getInstallabilityErrors')).installabilityErrors,[])
    await page.waitForSelector('#installButton')
    assert.equal(await page.innerText('#launchMode'),'Fullscreen')
    if(process.env.CAPTURE)await page.screenshot({path:path.join(process.env.CAPTURE,'install.png')})
    await page.reload()
    const cached=await page.evaluate(async()=>{
      const build=document.querySelector('#build').textContent.split(' ').pop()
      const cache=await caches.open('sunfold-shell-'+build)
      return (await cache.keys()).map(r=>new URL(r.url).pathname)
    })
    assert.ok(cached.includes('/sunfold_bg.wasm')&&cached.includes('/perf'))
    assert.ok(!cached.includes('/performance')&&!cached.includes('/studies.mp4'))
    // Simulate just the window mode. WebGPU, the offline fetch path,
    // document navigation and the same-window link are real.
    await page.addInitScript(()=>{
      const media=window.matchMedia.bind(window)
      window.matchMedia=q=>media(q==='(display-mode: standalone)'?'all':q)
    })
    if(root)await context.unroute('**/*')
    await context.setOffline(true)
    await page.goto(origin+'/')
    await page.waitForSelector('body[data-ready=flight]',{state:'attached'})
    await page.tap('#roseKey')
    await page.tap('#flightHelp')
    assert.equal(await page.getAttribute('#guide a[href="?sand"]','href'),'?sand')
    await page.tap('#guide a[href="?crossing"]')
    await page.waitForSelector('#crossing[data-stage="0"]')
    assert.ok(await page.isHidden('#readout'))
    await page.goto(origin+'/')
    await page.waitForSelector('body[data-ready=flight]',{state:'attached'})
    await page.tap('#roseKey')
    await page.tap('#flightHelp')
    await page.tap('#benchmarkLink')
    await page.waitForURL(manifest.shortcuts[0].url)
    await page.waitForSelector('#amber:enabled')
    assert.equal(await page.innerText('#launchMode'),'Installed app')
    assert.equal(await page.isVisible('#install'),false)
    assert.deepEqual(errors,[])
    console.log('Install prompt, app manifest, offline WebGPU flight, The Crossing and in-app benchmark passed')
  }finally{await context.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
