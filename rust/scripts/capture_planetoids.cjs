// Capture the actual WebGPU passes, with a scratch output directory.
// NODE_PATH points to playwright-core, CHROMIUM to the browser binary.
const {chromium}=require('playwright-core')
const fs=require('node:fs'),path=require('node:path')
const site=path.resolve(process.argv[2]),dir=path.resolve(process.argv[3])
const width=Number(process.argv[4]||960), height=Math.round(width*9/16)
async function main(){
  fs.mkdirSync(dir,{recursive:true})
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']})
  try {
    const page=await browser.newPage({viewport:{width,height}})
    page.on('console',m=>console.log(m.text().slice(0,600)))
    page.on('pageerror',console.error)
    await page.route('**/*',route=>{
      const url=new URL(route.request().url())
      if(url.pathname==='/')return route.fulfill({contentType:'text/html',body:'<canvas></canvas>'})
      const file=path.join(site,path.basename(url.pathname))
      return fs.existsSync(file)?route.fulfill({path:file}):route.abort()
    })
    await page.goto('https://latch.tail68850f.ts.net:8446/')
    await page.evaluate(async()=>{
      const m=await import('./sunfold.js')
      await m.default()
      const explorer=new m.Explorer()
      explorer.use_planetoids()
      window.ship=new m.Flight()
      ship.use_planetoids()
      window.out=document.querySelector('canvas').getContext('2d')
      window.gpu=await m.create_renderer(document.createElement('canvas'),explorer,out,false,true)
      gpu.resize(innerWidth,innerHeight)
    })
    for(const land of [false,true])for(let i=0;i<4;i++){
      const tag=(land?'ground':'orbit')+i
      const result=await page.evaluate(async([i,land,bench])=>{
        ship.visit(i,land)
        const state=[ship.name(i),ship.mode(),ship.clearance(),ship.distance(i)]
        gpu.fly(ship,innerWidth/innerHeight,innerHeight,!land,0)
        while(gpu.busy())await new Promise(r=>setTimeout(r,5))
        const ms=[]
        if(bench){
          const probe=gpu.offscreen(ship,16/9,180,320,180)
          await probe.batch(gpu,2)
          for(let j=0;j<7;j++){
            const start=performance.now()
            await probe.batch(gpu,1)
            ms.push(performance.now()-start)
          }
          probe.free()
        }
        return {state,ms,png:out.canvas.toDataURL().split(',')[1]}
      },[i,land,process.argv.includes('--bench')])
      console.log(tag,result.state,result.ms.map(x=>+x.toFixed(2)))
      fs.writeFileSync(path.join(dir,tag+'.png'),Buffer.from(result.png,'base64'))
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
