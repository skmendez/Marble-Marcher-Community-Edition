// Compare two built sites on the same WebGPU adapter. The clock includes
// software readback. The phone benchmark measures submission cadence instead.
const {chromium}=require('playwright-core')
const path=require('node:path')
const assert=require('node:assert/strict')

async function main(){
  const dirs=process.argv.slice(2).map(dir=>path.resolve(dir))
  assert.equal(dirs.length,2,'node scripts/compare_flight.cjs old-site new-site')
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']})
  try{
    const page=await browser.newPage()
    // Load both modules in memory. No traffic to the preview or collector.
    await page.route('**/*',route=>{
      const {pathname}=new URL(route.request().url())
      if(pathname==='/')return route.fulfill({contentType:'text/html',body:'<!doctype html>'})
      const file=pathname.match(/^\/([01])\/(sunfold\.js|sunfold_bg\.wasm|routes\.js)$/)
      if(!file)return route.abort()
      return route.fulfill({path:path.join(dirs[+file[1]],file[2])})
    })
    await page.goto('https://latch.tail68850f.ts.net:8445/')
    const views=await page.evaluate(async()=>{
      const {routes,replay}=await import('/1/routes.js')
      const builds=[]
      for(let i=0;i<2;i++){
        const m=await import('/'+i+'/sunfold.js')
        await m.default()
        const ship=new m.Flight()
        const ctx=document.createElement('canvas').getContext('2d',{willReadFrequently:true})
        const gpu=await m.create_renderer(document.createElement('canvas'),new m.Explorer(),ctx,false)
        gpu.resize(390,844)
        async function render(){
          const start=performance.now()
          if(!gpu.fly(ship,390/844,2132,false))throw Error('Submission failed')
          while(gpu.busy())await new Promise(r=>setTimeout(r,3))
          return performance.now()-start
        }
        await render()
        builds.push({ship,render,ctx})
      }
      const samples=[]
      for(const route of routes){
        const times=route.shot==='ridge'?[0,.8,2,3.8,5.25]:[2.7]
        for(const t of times){
          for(const {ship} of builds)replay(ship,route)(t)
          // Alternate each pair to distribute fluctuations in host load.
          const elapsed=[0,0]
          for(const id of [0,1,1,0,0,1,1,0])elapsed[id]+=await builds[id].render()/4
          const [a,b]=builds.map(({ctx})=>ctx.getImageData(0,0,390,844).data)
          let changes=0
          for(let j=0;j<a.length;j+=4){
            if(a[j]!==b[j]||a[j+1]!==b[j+1]||a[j+2]!==b[j+2])changes++
          }
          samples.push({route:route.name,t,oldMs:elapsed[0],newMs:elapsed[1],changes})
        }
      }
      return samples
    })
    console.table(views)
    for(const name of new Set(views.map(v=>v.route))){
      const rows=views.filter(v=>v.route===name)
      const avg=key=>rows.reduce((s,v)=>s+v[key],0)/rows.length
      console.log(name,avg('oldMs').toFixed(1),'→',avg('newMs').toFixed(1),'ms',
        (100*(avg('newMs')/avg('oldMs')-1)).toFixed(1)+'%')
    }
    assert.ok(views.every(v=>v.changes===0),'rendered pixels changed')
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
