
// Offscreen experiments run only on request. The active flight pipeline
// is the reference for every pair, including the unchanged control.
async function shaderProfile(run){
  const {gpu,target}=renderer
  const software=target!==canvas
  const {width,height,aspect,reference}=dimensions(canvas,target,software?32000:330000,false,true)
  const views=[{scene:0,time:3.8},{scene:4,time:2.7}]
  const tests=[['','Repeat difference'],['BOUNDS','Bounds'],['RAYS','+ Fractal rays'],
    ['NORMALS','+ Normals'],['SHADOWS','Soft shadows'],['OCCLUSION','Ambient occlusion'],
    ['NOISE','Grain & noise'],['AIR','Air scattering'],['HULL','Hull shading']]
  const explorer=new Explorer()
  let completed=0
  try{
    for(const v of views){
      v.rows=[]
      v.pairs=[]
      v.ship=new Flight()
      replay(v.ship,routes[v.scene])(v.time)
    }
    $('resolution').textContent=width+' × '+height
    for(const [key,name] of tests){
      $('title').textContent='Shader profile'
      $('counter').textContent=name
      $('rate').textContent='Preparing shader'
      await frame()
      check(run)
      const variant=key?await gpu.variant(explorer,key):null
      try{
        for(const v of views){
          check(run)
          $('title').textContent=routes[v.scene].name
          $('counter').textContent='Shader profile · '+(completed+1)+' / '+tests.length*views.length
          $('rate').textContent=name
          await frame()
          check(run)
          // Show the unmodified pose. The small test textures never
          // replace the onscreen image or change the game's settings.
          const screen=viewportFor(canvas,target,gpu,width*height,false,true)
          gpu.fly(v.ship,...screen,false,0)
          const probe=gpu.offscreen(v.ship,aspect,reference,width,height)
          try{
            const rows=await pairedPasses(run,probe,variant,v.scene,key,Math.round(width*height/1000),software)
            v.rows.push(...rows)
            const [full,changed]=rows.map(r=>({
              count:r.n,samples:r.probes,gpu:r.probes?r.queue/r.probes:null,wall:r.ms/r.n
            }))
            // Very short passes can round to zero. If either side loses
            // most of its timestamps, compare both sides by elapsed time.
            const timed=[full,changed].every(p=>2*p.samples>=p.count)
            v.pairs.push({key,name,full,changed,timed})
          }finally{probe.free()}
          $('fill').style.transform='scaleX('+(++completed/(tests.length*views.length))+')'
        }
      }finally{variant?.free()}
    }
  }finally{
    explorer.free()
    for(const v of views)v.ship?.free()
  }
  check(run)
  const timed=views.some(v=>v.pairs.some(p=>p.timed))
  shaderResult={build,width,height,date:Date.now(),backend:software?'Software':'WebGPU',timed,
    views:views.map(v=>({route:routes[v.scene].name,pairs:v.pairs}))}
  try{localStorage.setItem(shaderStore,JSON.stringify(shaderResult))}catch{}
  showShaderProfile()
  // The collector accepts up to 18 summaries. Only send complete runs,
  // one group of nine pairs per scene, following the table above.
  for(const v of views){
    const sent=log?.diagnostic(v.rows)
    if(sent)run.uploads.push(sent)
  }
  run.finished++
}

async function pairedPasses(run,probe,variant,scene,key,kpx,software){
  const {gpu}=renderer
  const batch=(b,n)=>b&&variant?probe.variant_batch(gpu,variant,n):probe.batch(gpu,n)
  const rows=[counters(scene,'330k'),counters(scene,'330k')]
  // Finish both pipeline compilations and the initial frame outside
  // the measured interval. Alternate ABBA and BAAB to balance clock drift.
  for(const i of [0,1]){
    await batch(i,1)
    check(run)
  }
  const count=software?1:3
  if(!variant){
    // Let the device ramp up before timing the unchanged control.
    const warm=performance.now()
    do{
      await batch(0,count)
      check(run)
    }while(performance.now()-warm<500)
  }
  const start=performance.now()
  for(const i of [0,1,1,0,1,0,0,1]){
    const row=rows[i]
    const before=performance.now()
    const pending=batch(i,count)
    const submitted=performance.now()
    const stamps=await pending
    const elapsed=performance.now()-before
    check(run)
    row.n+=count
    row.ms+=elapsed
    row.draw+=submitted-before
    row.worst=Math.max(row.worst,elapsed/count)
    row.kpx+=count*kpx
    row.lo=row.hi=kpx
    for(const ms of stamps){
      row.queue+=ms
      row.qmax=Math.max(row.qmax,ms)
      row.probes++
    }
  }
  traceWindow('Shader · '+routes[scene].name+' · '+(key||'CONTROL'),start,performance.now())
  return rows
}

function showShaderProfile(){
  const box=$('shaderResults')
  box.hidden=!shaderResult
  if(!shaderResult)return
  const {width,height,backend,views,timed}=shaderResult
  const mixed=timed&&views.some(v=>v.pairs.some(p=>!p.timed))
  const field=p=>p.timed?'gpu':'wall'
  const suffix=p=>timed&&!p.timed?' ms*':' ms'
  $('shaderSize').textContent=backend+' · '+width+' × '+height+' · '+
    (timed?'GPU pass times':'Elapsed time including readback')+
    (mixed?' · *Elapsed time including readback':'')
  const table=box.querySelector('table')
  table.replaceChildren()
  const head=table.createTHead().insertRow()
  for(const title of ['Time per frame',...views.map(v=>v.route)])cell(head,'th',title)
  const body=table.createTBody()
  function line(label,values,index){
    const row=body.insertRow()
    cell(row,'th',label)
    values.forEach((v,i)=>{
      const pair=views[i].pairs[index]
      const td=cell(row,'td',v.toFixed(2)+suffix(pair))
      const bar=cell(td,'i','')
      const reference=index?pair.full[field(pair)]:v
      bar.style.width=Math.min(100,100*v/Math.max(.001,reference))+'%'
    })
  }
  line('Full shader',views.map(v=>{
    const source=field(v.pairs[0])
    const costs=v.pairs.filter(p=>source==='wall'||2*p.full.samples>=p.full.count)
      .map(p=>p.full[source]).sort((a,b)=>a-b)
    const middle=Math.floor(costs.length/2)
    return (costs[middle]+costs[Math.floor((costs.length-1)/2)])/2
  }),0)
  for(const i of [1,2,3])line(views[0].pairs[i].name,views.map(v=>{
    const p=v.pairs[i]
    return p.changed[field(p)]
  }),i)
  const heading=body.insertRow()
  heading.className='section'
  for(const title of ['Effect removed','Saved','Saved'])cell(heading,'th',title)
  const saving=p=>p.full[field(p)]-p.changed[field(p)]
  for(const i of [4,5,6,7,8,0]){
    const row=body.insertRow()
    cell(row,'th',views[0].pairs[i].name)
    for(const v of views){
      const p=v.pairs[i],control=v.pairs[0],ms=saving(p)
      const td=cell(row,'td',(ms>0?'+':'')+ms.toFixed(2)+suffix(p))
      if(i && control.timed===p.timed && Math.abs(ms)>Math.abs(saving(control))){
        td.className=ms>0?'faster':'slower'
      }
    }
  }
}
