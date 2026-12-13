// Exercise the real asynchronous WebGPU timer on a small flight view,
// including on software adapters where normal play uses a fixed budget.
const {chromium}=require('playwright-core')
const assert=require('node:assert/strict')
const path=require('node:path')

async function main(){
  const site=path.resolve(process.argv[2])
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']})
  try{
    const page=await browser.newPage()
    const errors=[]
    page.on('pageerror',err=>errors.push(err.message))
    page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
    await page.route('**/*',route=>{
      const file=path.basename(new URL(route.request().url()).pathname)
      if(!file)return route.fulfill({contentType:'text/html',body:'<canvas></canvas>'})
      if(!['sunfold.js','sunfold_bg.wasm'].includes(file))return route.abort()
      return route.fulfill({path:path.join(site,file)})
    })
    await page.goto('https://latch.tail68850f.ts.net:8445/')
    const results=await page.evaluate(async()=>{
      const m=await import('./sunfold.js')
      await m.default()
      const supported=(await navigator.gpu.requestAdapter()).features.has('timestamp-query')
      const ctx=document.querySelector('canvas').getContext('2d')
      const ship=new m.Flight()
      const explorer=new m.Explorer()
      const tests=[]
      for(const request of [true,false]){
        const gpu=await m.create_renderer(document.createElement('canvas'),explorer,ctx,false,request)
        const samples=[]
        const wait=async()=>{
          while(gpu.busy())await new Promise(r=>setTimeout(r,3))
        }
        gpu.resize(96,208)
        const draw=async interval=>{
          if(!gpu.fly(ship,390/844,2132,false,interval))throw Error('Submission failed')
          await wait()
        }
        for(let i=0;i<20;i++){
          await draw(6)
          const value=gpu.motion_ms()
          if(value>0&&!gpu.sampled_pass())throw Error('Misattributed sample')
          if(value>0)samples.push(value)
          if(gpu.motion_ms()!==0)throw Error('Sample reported twice')
        }
        // The second draw after reset requests a measurement. Resize
        // before its completion callback can return the obsolete sample.
        await draw(0)
        await draw(6)
        gpu.fly(ship,390/844,2132,false,6)
        gpu.resize(120,260)
        await draw(6)
        if(gpu.motion_ms()!==0)throw Error('Stale sample survived resize')
        for(let i=0;i<8;i++)await draw(0)
        if(gpu.motion_ms()!==0)throw Error('Fixed view sampled')
        for(let i=0;i<4;i++){
          await draw(1)
          if(gpu.sampled_pass()!==(request&&supported))throw Error('Unexpected idle sample flag')
          gpu.motion_ms()
        }
        tests.push({request,supported,samples})
        gpu.free()
      }
      ship.free()
      explorer.free()
      return tests
    })
    assert.deepEqual(errors,[])
    for(const {request,supported,samples} of results){
      console.log('Requested',request,'available',supported,'samples',samples.length)
      if(request&&supported)assert.ok(samples.length>=2&&samples.length<=4)
      else assert.equal(samples.length,0)
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
