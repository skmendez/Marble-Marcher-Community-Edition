// Fixed-time capture for the preview reel. Use a scratch directory for PNGs.
// Needs the same Chromium / playwright-core installation as smoke_flight.cjs.
const {chromium}=require('playwright-core')
const assert=require('node:assert/strict')
const fs=require('node:fs'),path=require('node:path')
const site=path.resolve(process.argv[2])
const frames=path.resolve(process.argv[3])
async function main(){
  fs.mkdirSync(frames,{recursive:true})
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']})
  try {
    const page=await browser.newPage({viewport:{width:768,height:432}})
    await page.route('**/*',route=>{
      const url=new URL(route.request().url())
      if(url.pathname==='/')return route.fulfill({contentType:'text/html',body:'<canvas></canvas>'})
      const file=path.join(site,path.basename(url.pathname))
      return fs.existsSync(file)?route.fulfill({path:file}):route.abort()
    })
    await page.goto('https://latch.tail68850f.ts.net:8445/')
    await page.evaluate(async()=>{
      const m=await import('./sunfold.js')
      await m.default()
      window.ship=new m.Flight()
      window.out=document.querySelector('canvas').getContext('2d')
      window.gpu=await m.create_renderer(document.createElement('canvas'),new m.Explorer(),out)
      gpu.resize(innerWidth,innerHeight)
    })
    let index=0
    // Starting simulation time, duration, number of film frames.
    for(const [scene,start,duration,count] of [
      ['launch',0,2.44,68], ['orbit',7.4,5.2,46],
      ['choir',9.2,5.4,42], ['sun',0,10.5,84]
    ]){
      for(let j=0;j<count;j++){
        const [png,state]=await page.evaluate(async([scene,j,start,step])=>{
          if(j===0){
            ship.home()
            if(scene==='choir'){ship.select(0);ship.transfer()}
            else if(scene==='sun'){
              // One continuous unpowered crossing, entering the +Z vent.
              if(!ship.restore([0,4,4,0,0,.2,.13,12.8,0,0,-1.7,0,0,0,1,0,0,0,1]))throw Error('pose')
            }else ship.orbit()
          }
          // A single drag during launch, followed by a hands-off coast.
          if(scene==='launch'&&j>=13&&j<=42){
            const angle=Math.sin((j-12.5)*Math.PI/30)*.021
            ship.look(-angle,angle*.24,0)
          }
          for(let dt=j===0?start:step;dt>0;dt-=1)ship.advance(Math.min(dt,1),0,0,0,false)
          if(scene==='orbit'||scene==='choir')ship.aim()
          if(scene==='sun')ship.look(.0013,-.00035,.0028)
          gpu.fly(ship,innerWidth/innerHeight,innerHeight,false)
          while(gpu.busy())await new Promise(r=>setTimeout(r,5))
          return [out.canvas.toDataURL().split(',')[1],Array.from(ship.snapshot())]
        },[scene,j,start,duration/(count-1)])
        fs.writeFileSync(path.join(frames,'r'+String(index++).padStart(3,'0')+'.png'),Buffer.from(png,'base64'))
        if(j===count-1){
          console.log(scene,index,state.slice(5,8))
          if(scene==='sun')assert.ok(state[7]<-6.1,'ship did not clear the star')
        }
      }
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
