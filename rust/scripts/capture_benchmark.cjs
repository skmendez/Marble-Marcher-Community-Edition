// Render the route thumbnails and cover from the built WebGPU game.
const {chromium}=require('playwright-core')
const path=require('node:path')
const fs=require('node:fs')

async function main(){
  const site=path.resolve(process.argv[2])
  const dir=path.resolve(__dirname,'../sunfold/media')
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']})
  try{
    const page=await browser.newPage()
    await page.route('**/*',route=>{
      const name=path.basename(new URL(route.request().url()).pathname)
      if(!name)return route.fulfill({contentType:'text/html',body:'<canvas></canvas>'})
      return route.fulfill({path:path.join(site,name)})
    })
    await page.goto('https://latch.tail68850f.ts.net:8445/')
    await page.evaluate(async()=>{
      const m=await import('./sunfold.js')
      await m.default()
      window.ship=new m.Flight()
      window.out=document.querySelector('canvas').getContext('2d')
      window.gpu=await m.create_renderer(document.createElement('canvas'),new m.Explorer(),out)
    })
    for(const i of [-1,0,1,2,3,4,5]){
      const [name,data]=await page.evaluate(async i=>{
        const {routes,replay}=await import('./routes.js')
        const [w,h]=i<0?[1440,720]:[240,156]
        if(i<0){
          ship.home()
          ship.orbit()
          ship.advance(1.7,0,0,0,false)
          ship.look(0,-.015,0)
        }else{
          const step=replay(ship,routes[i])
          const end=[.8,2.4,3.8,4.4,3,1.7][i]
          for(let t=0;t<end;t+=.05)step(t)
          step(end)
        }
        gpu.resize(w,h)
        gpu.fly(ship,w/h,h,false)
        while(gpu.busy())await new Promise(r=>setTimeout(r,5))
        return [i<0?'cover':routes[i].shot,out.canvas.toDataURL('image/webp',.94).split(',')[1]]
      },i)
      fs.writeFileSync(path.join(dir,'perf-'+name+'.webp'),Buffer.from(data,'base64'))
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
