// Capture the actual WebGPU passes, with a scratch output directory.
// NODE_PATH points to playwright-core, CHROMIUM to the browser binary.
const {chromium}=require('playwright-core')
const fs=require('node:fs'),path=require('node:path')
const site=path.resolve(process.argv[2]),dir=path.resolve(process.argv[3])
const relief=process.argv.includes('--relief')
const voyage=process.argv.includes('--voyage')
const lighting=process.argv.includes('--check-light')
const sand=process.argv.includes('--sand')
const sun=process.argv.includes('--sun')&&!sand
const width=Number(process.argv[4]||960), height=lighting||relief||voyage||sun||sand?width:Math.round(width*9/16)
// Change only light direction and visible hull radius in a frozen GPU
// frame. Moving the camera to hide the ship would also change the terrain.
async function checkLighting({sun,sand}){
  const write=GPUQueue.prototype.writeBuffer
  let frame, light, hidden
  const w=innerWidth
  GPUQueue.prototype.writeBuffer=function(buffer,offset,data,...rest){
    if(buffer.label!=='frame')return write.call(this,buffer,offset,data,...rest)
    const bytes=ArrayBuffer.isView(data)?new Uint8Array(data.buffer,data.byteOffset,data.byteLength):new Uint8Array(data)
    const f=new Float32Array(bytes.slice(0,buffer.size).buffer)
    if(light){
      f.set(light,f.length-12) // star.xyz
      f[20]=0 // no planetary eclipses in this fixture
    }
    frame=f.slice()
    if(hidden)f[19]=0
    return write.call(this,buffer,offset,f)
  }
  async function draw(hide){
    hidden=hide
    gpu.fly(ship,1,w,false,0)
    while(gpu.busy())await new Promise(r=>setTimeout(r,5))
    if(!frame?.[19])throw Error('Missing visible hull in lighting probe')
    return out.getImageData(0,0,w,w).data
  }
  try{
    const rows=[]
    for(const i of sand?[2,3,4]:sun?[1,3,5]:[0,1,2,3]){
      light=null
      if(sand)ship.visit_sand(i)
      else if(sun)ship.visit_sun(i)
      else ship.visit(i,true)
      await draw(false)
      const up=frame.slice(24,27),right=frame.slice(4,7)
      for(const type of sun?['emission']:['night','day']){
        if(!sun)light=up.map((v,j)=>30*(type==='night'?-v:.84*v+.54*right[j]))
        const shown=await draw(false),absent=await draw(true)
        const f=frame
        let changed=0,checked=0
        for(let y=0;y<w;y++)for(let x=0;x<w;x++){
          // Reject rays hitting the ball, with a small margin at the limb.
          let dot=0,ray2=0,dist2=0
          for(let j=0;j<3;j++){
            const d=f[12+j]*f[3]+f[4+j]*(2*(x+.5)/w-1)+f[8+j]*(1-2*(y+.5)/w)
            dot+=d*f[16+j]
            ray2+=d*d
            dist2+=f[16+j]**2
          }
          if(dist2-dot*dot/ray2<(f[19]*1.04)**2)continue
          checked++
          const n=(w*y+x)*4
          for(let c=n;c<n+3;c++){
            if(shown[c]>absent[c])throw Error('Hull brightened the ground')
            if(shown[c]<absent[c]){changed++;break}
          }
        }
        if(!checked || (changed>0)!==(type==='day'))throw Error(type+' '+i+' changed '+changed+' of '+checked)
        rows.push({i,type,changed,checked})
      }
    }
    return rows
  }finally{GPUQueue.prototype.writeBuffer=write}
}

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
    for(const system of (voyage?[0,1,2]:[null])){
      await page.evaluate(async ([relief,system,sun,sand])=>{
        const m=await import('./sunfold.js')
        await m.default()
        const explorer=new m.Explorer()
        if(sand)explorer.use_sand()
        else if(system!==null)explorer.use_voyage(system)
        else if(relief)explorer.use_relief()
        else if(!sun)explorer.use_planetoids()
        window.ship=new m.Flight()
        if(sand)ship.use_sand()
        else if(system!==null)ship.use_voyage(system)
        else if(relief)ship.use_relief()
        else if(!sun)ship.use_planetoids()
        window.out=document.querySelector('canvas').getContext('2d')
        window.gpu=await m.create_renderer(document.createElement('canvas'),explorer,out,false,true)
        gpu.resize(innerWidth,innerHeight)
        explorer.free()
      },[relief,system,sun,sand])
      if(lighting){
        console.table(await page.evaluate(checkLighting,{sun,sand}))
        await page.evaluate(()=>{gpu.free();ship.free()})
        continue
      }
      const views=sun||sand?[0]:relief?[0,.23,.53,1,'ground','depth1','depth2','depth3']:[0,'ground']
      for(const view of views)for(let i=0;i<(sand?5:sun?8:4);i++){
        const land=view==='ground'
        const depth=typeof view==='string'&&!land
        if(depth&&i!==2)continue
        const tag=sand?'sand'+i:sun?'sun'+i:depth?view:(land?'ground':view?'z'+view+'-':'orbit')+(voyage?4*system+i:i)
        const result=await page.evaluate(async([i,land,view,bench,sun,sand])=>{
          if(sand)ship.visit_sand(i)
          else if(sun){
            ship.visit_sun(i)
            if(i===2)for(let step=0;step<3;step++)ship.advance(1,0,0,0,false)
            if(i===7)for(let frame=0;frame<252;frame++)ship.advance(.05,0,0,0,false)
          }else ship.visit(i,false)
          if(land)ship.visit(i,true)
          else if(typeof view==='string'){
            ship.relief_levels(Number(view.slice(5)))
            ship.zoom_relief(.23)
          }else if(view)ship.zoom_relief(view)
          const state=[sand?ship.sand_name(i):sun?ship.sun_name(i):ship.name(i),ship.mode(),ship.clearance(),ship.distance(sand?1:sun?4:i)]
          gpu.fly(ship,innerWidth/innerHeight,innerHeight,!land&&!sun&&!sand,0)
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
        },[i,land,view,process.argv.includes('--bench')&&(land||!view||view===1),sun,sand])
        console.log(tag,JSON.stringify(result.state),JSON.stringify(result.ms.map(x=>+x.toFixed(2))))
        if(land&&result.state[1]!=='Parked')throw Error('Failed to land on '+result.state[0])
        fs.writeFileSync(path.join(dir,tag+'.png'),Buffer.from(result.png,'base64'))
      }
      if(sun){
        // Sample slightly inside the projected limb, avoiding edge coverage.
        const readings=await page.evaluate(async()=>{
          ship.visit_sun(0)
          const w=innerWidth, radius=.49*w*1.56*6/Math.sqrt(13.5**2-6**2)
          const samples=[]
          for(let i=0;i<12;i++){
            gpu.fly(ship,1,w,false,0)
            while(gpu.busy())await new Promise(r=>setTimeout(r,5))
            const data=out.getImageData(0,0,w,w).data
            let sum=0,count=0,low=255
            for(let y=0;y<w;y++)for(let x=0;x<w;x++){
              if((x+.5-w/2)**2+(y+.5-w/2)**2>radius**2)continue
              const offset=4*(y*w+x)
              const luma=.2126*data[offset]+.7152*data[offset+1]+.0722*data[offset+2]
              low=Math.min(low,luma)
              sum+=luma
              count++
            }
            samples.push([+(sum/count).toFixed(2),+low.toFixed(2)])
            ship.look(.59,.43*Math.cos(i),0)
          }
          return samples
        })
        console.log('Solar disc [mean, minimum] luma',JSON.stringify(readings))
      }
      await page.evaluate(()=>{gpu.free();ship.free()})
    }
  }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})
