// Compare reconstruction with direct rendering and a scaled image using
// the same number of fresh rays. All three paths use the real WebGPU shader.
const {chromium}=require('playwright-core')
const path=require('node:path')
const fs=require('node:fs')
const assert=require('node:assert/strict')
async function main(){
  const root=path.resolve(process.argv[2])
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM,
    args:['--enable-unsafe-webgpu','--enable-unsafe-swiftshader']})
  try{
    const page=await browser.newPage()
    page.on('console',m=>{if(m.type()==='error')console.error(m.text().slice(0,200))})
    await page.route('**/*',route=>{
      const name=new URL(route.request().url()).pathname.slice(1)
      if(!name)return route.fulfill({contentType:'text/html',body:'<!doctype html>'})
      if(!['sunfold.js','sunfold_bg.wasm','routes.js'].includes(name))return route.abort()
      return route.fulfill({path:path.join(root,name)})
    })
    await page.goto('https://latch.tail68850f.ts.net:8445/')
    const {samples,pictures}=await page.evaluate(async({w,h,capture})=>{
      const m=await import('./sunfold.js')
      const {movingFlight}=await import('./routes.js')
      await m.default()
      const explorer=new m.Explorer(),ship=new m.Flight()
      const target=document.createElement('canvas'),out=document.createElement('canvas')
      const ctx=out.getContext('2d',{willReadFrequently:true})
      const gpu=await m.create_renderer(target,explorer,ctx,false,true)
      await gpu.enable_detail(explorer)
      const resize=(n=1)=>{
        target.width=out.width=w/n
        target.height=out.height=h/n
        gpu.resize(w/n,h/n)
      }
      async function draw(phases){
        gpu.phases(phases)
        if(!gpu.fly(ship,w/h,h,false,0))throw Error('Missing frame')
        while(gpu.busy())await new Promise(r=>setTimeout(r,5))
      }
      const strip=document.createElement('canvas')
      strip.width=w*3
      strip.height=h
      const panel=strip.getContext('2d',{willReadFrequently:true})
      const samples=[],pictures=[]
      const error=(a,b)=>{
        let sum=0,bad=0
        for(let i=0;i<a.length;i+=4){
          const e=(Math.abs(a[i]-b[i])+Math.abs(a[i+1]-b[i+1])+Math.abs(a[i+2]-b[i+2]))/3
          sum+=e
          if(e>30)bad++
        }
        return [sum/(w*h),100*bad/(w*h)]
      }
      for(const [scene,time,hz] of [[0,0,0],[0,.8,60],[0,2.4,30],[1,1.4,60],[4,3.8,60]]){
        const advance=movingFlight(ship,scene)
        resize()
        for(let i=0;i<8;i++){
          advance(hz?time+(i-7)/hz:time)
          await draw(4)
        }
        panel.drawImage(out,w,0)
        await draw(1)
        panel.drawImage(out,2*w,0)
        resize(2)
        await draw(1)
        panel.drawImage(out,0,0,w,h)
        const [scaled,history,native]=[0,w,2*w].map(x=>panel.getImageData(x,0,w,h).data)
        const [before,oldBad]=error(scaled,native)
        const [after,newBad]=error(history,native)
        samples.push({scene,time,hz,before,after,oldBad,newBad})
        if(capture)pictures.push(strip.toDataURL().split(',')[1])
      }
      return {samples,pictures}
    },{w:Number(process.env.WIDTH||360),h:Number(process.env.HEIGHT||640),capture:!!process.env.CAPTURE})
    console.table(samples)
    pictures.forEach((s,i)=>fs.writeFileSync(path.join(process.env.CAPTURE,'detail-'+i+'.png'),Buffer.from(s,'base64')))
    assert.ok(samples[0].after<.1,'Stationary detail must converge to native')
    assert.ok(samples.every(s=>Number.isFinite(s.after)&&s.after<s.before*1.1),'Check moving edges')
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
