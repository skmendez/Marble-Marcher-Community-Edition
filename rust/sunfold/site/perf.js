import init,{Explorer,Flight} from './sunfold.js'
import {makeRenderer,viewportFor,dimensions,displayView,rayPixels} from './renderer.js'
import {routes,replay,passes1080,movingFlight} from './routes.js'
import {performanceLog,queueProbe,counters,submission,sampleBudget} from './performance.js'

const build='__SUNFOLD_BUILD__'
const $=id=>document.getElementById(id)
const canvas=$('screen')
const log=performanceLog(build,true)
const store='sunfold.bench1'
const checkStore='sunfold.gpu1'
const steadyStore='sunfold.steady1'
const screenStore='sunfold.screen1'
const shaderStore='sunfold.shader1'
let shaderResult
const motionStore='sunfold.motion1'
const amberStore='sunfold.amber1'
let motionResult,amberResult
const phases=['Active','Idle','Resume']
const idleDelay=460
const seconds=6
const budget=()=>document.querySelector('[name=budget]:checked').value
const size=()=>[$('extent').clientWidth,$('extent').clientHeight,devicePixelRatio].join('×')
const profile=()=>budget()+'-'+size()
const display=n=>Number(n).toFixed(1)
let renderer,ship,probe,current,selection,diagnostic,steady,comparison,results=[]
const entries=[]

function message(text,error=false){
  $('notice').textContent=text
  $('notice').classList.toggle('error',error)
}
// Request optional model information only when the user opens the panel.
// Never add device details to saved results or performance uploads.
async function showDevice(){
  const hints=navigator.userAgentData
  const brands=hints?.brands||[]
  const browser=brands.find(b=>b.brand!=='Chromium'&&!/^Not/i.test(b.brand))||
    brands.find(b=>b.brand==='Chromium')
  let model,adapter
  try {model=(await hints?.getHighEntropyValues?.(['model']))?.model} catch {}
  try {adapter=await navigator.gpu?.requestAdapter()} catch {}
  const info=adapter?.info
  const gpu=info?.isFallbackAdapter?'Software WebGPU':
    [info?.vendor,info?.architecture].filter(Boolean).join(' ')||
    (adapter?'WebGPU':'WebGPU unavailable')
  $('device').textContent=[model,hints?.platform,browser&&browser.brand+' '+browser.version,
    gpu,adapter?.features.has('timestamp-query')&&'GPU timestamps'].filter(Boolean).join(' · ')
}
function history(){
  try{return JSON.parse(localStorage.getItem(store)||'{}')||{}}catch{return {}}
}
function save(){
  const data=history()
  delete data[selection]
  data[selection]=results
  try {localStorage.setItem(store,JSON.stringify(Object.fromEntries(Object.entries(data).slice(-8))))}catch{}
}
function recall(clearNotice=true){
  selection=profile()
  const previous=history()[selection]
  results=Array.isArray(previous)?previous:[]
  diagnostic=null
  try{
    const saved=JSON.parse(localStorage.getItem(checkStore))
    if(saved?.build===build && saved.size===size())diagnostic=saved
  }catch{}
  steady=null
  try{
    const saved=JSON.parse(localStorage.getItem(steadyStore))
    if(saved?.build===build && saved.size===size())steady=saved
  }catch{}
  comparison=null
  try{
    const saved=JSON.parse(localStorage.getItem(screenStore))
    if(saved?.build===build)comparison=saved
  }catch{}
  showDiagnostic()
  showSteady()
  showComparison()
  shaderResult=null
  try{
    const saved=JSON.parse(localStorage.getItem(shaderStore))
    if(saved?.build===build)shaderResult=saved
  }catch{}
  showShaderProfile()
  motionResult=null
  try{
    const saved=JSON.parse(localStorage.getItem(motionStore))
    // Keep the last fixed comparison visible across adaptive tuning.
    if(saved?.results?.length===6)motionResult=saved
  }catch{}
  showMotion()
  amberResult=null
  try{
    const saved=JSON.parse(localStorage.getItem(amberStore))
    if(saved?.results?.length===6)amberResult=saved
  }catch{}
  showAmber()
  entries.forEach((entry,i)=>{entry.classList.remove('open');paint(i)})
  if(clearNotice)message('')
}
function graph(points){
  const svg=document.createElementNS('http://www.w3.org/2000/svg','svg')
  const ceiling=Math.max(50,...points)
  svg.setAttribute('viewBox','0 0 400 62')
  svg.setAttribute('preserveAspectRatio','none')
  svg.setAttribute('aria-label','Peak frame time across the flight. Reference line at 16.7 ms.')
  function line(points,color){
    const path=document.createElementNS(svg.namespaceURI,'polyline')
    path.setAttribute('points',points)
    path.setAttribute('stroke',color)
    path.setAttribute('vector-effect','non-scaling-stroke')
    svg.append(path)
  }
  const y=v=>59-v*56/ceiling
  line('0,'+y(16.67)+' 400,'+y(16.67),'#ffffff3b')
  line(points.map((t,i)=>[(i+.5)*400/points.length,y(t)].join(',')).join(' '),'#8bdbcc')
  return svg
}
function details(node,r){
  const dl=document.createElement('dl')
  for(const [name,value] of [
    ['Median',display(r.median)+' ms'],['P95',display(r.p95)+' ms'],['Worst',display(r.worst)+' ms'],
    ['Over 50 ms',display(r.slow)+'%'],['Fresh rays',r.kpx+'k'],['Budget shifts',r.resizes],
    ['CPU update',display(r.update)+' ms'],['CPU draw',display(r.draw)+' ms'],
    ['Queue',r.queue===null?'—':display(r.queue)+' ms']
  ]){
    const group=document.createElement('div')
    const dt=document.createElement('dt'),dd=document.createElement('dd')
    dt.textContent=name;dd.textContent=value
    group.append(dt,dd);dl.append(group)
  }
  const caption=document.createElement('p')
  caption.textContent=[r.n+' frames',r.backend,r.build,new Date(r.date).toLocaleString()].join(' · ')
  node.replaceChildren(graph(r.peaks),dl,caption)
}
function paint(i){
  const r=results[i],entry=entries[i]
  const read=entry.querySelector('.reading')
  const name=entry.querySelector('.name')
  const node=entry.querySelector('.values')
  const open=entry.classList.contains('open')
  read.hidden=!r
  node.hidden=!r||!open
  name.setAttribute('aria-label',(r?'Details for ':'Run ')+routes[i].name)
  if(r){
    name.setAttribute('aria-expanded',String(open))
    read.querySelector('b').textContent=display(r.fps)+' fps'
    const note=read.querySelector('small')
    const delta=r.previous==null?null:r.fps-r.previous
    note.textContent=delta==null?display(r.p95)+' ms P95':(delta>=0?'+':'')+display(delta)+' fps'
    note.classList.toggle('slower',delta<0)
    if(open)details(node,r)
  }else name.removeAttribute('aria-expanded')
  $('download').hidden=!diagnostic&&!steady&&!comparison&&!shaderResult&&!motionResult&&!amberResult&&!results.some(Boolean)
  $('compare').textContent=results.some(r=>r?.previous!=null)?
    'Changes compare with the last run at this budget and screen size.':results.some(Boolean)?
    'Tap a result for frame times.':''
}

function register(route,i){
  const entry=$('entry').content.firstElementChild.cloneNode(true)
  entry.querySelector('img').src='perf-'+route.shot+'.webp'
  entry.querySelector('strong').textContent=route.name
  entry.querySelector('.place small').textContent=route.description
  const solo=entry.querySelector('.solo')
  solo.setAttribute('aria-label','Run only '+route.name)
  solo.onclick=()=>run([i])
  entry.querySelector('.name').onclick=()=>{
    if(!results[i])return run([i])
    entry.classList.toggle('open')
    paint(i)
  }
  entries.push(entry)
  $('list').append(entry)
}
function download(){
  const link=document.createElement('a')
  const json=JSON.stringify({profile:selection,scenarios:results.filter(Boolean),diagnostic,steady,comparison,shaderResult,motionResult,amberResult},null,2)
  link.href=URL.createObjectURL(new Blob([json],{type:'application/json'}))
  link.download='sunfold-'+budget()+'-'+build+'.json'
  link.click()
  setTimeout(()=>URL.revokeObjectURL(link.href),3000)
}

function summarize(row,times,skipped,backend){
  const sorted=times.slice().sort((a,b)=>a-b)
  const count=sorted.length
  const percentile=p=>sorted[Math.ceil(p*count)-1]
  const peaks=[]
  const stride=Math.ceil(count/100)
  for(let i=0;i<count;i+=stride)peaks.push(Math.max(...times.slice(i,i+stride)))
  return {build,backend,date:Date.now(),route:routes[row.scene].name,mode:row.task,
    fps:1000*count/row.ms,median:percentile(.5),p95:percentile(.95),worst:row.worst,
    slow:100*times.filter(n=>n>50).length/count,peaks,skipped,n:row.n,
    update:row.update/row.n,draw:row.draw/row.n,queue:row.probes?row.queue/row.probes:null,
    kpx:Math.round(row.kpx/row.n),lo:row.lo,hi:row.hi,resizes:row.resizes}
}

function interrupt(reason){
  if(current && !current.stop)current.stop=reason
}
function check(run){
  if(run.stop)throw Error(run.stop)
  if(document.hidden)throw Error('Tab hidden. Run again to resume testing.')
  if(!!document.fullscreenElement!==run.full){
    throw Error('Fullscreen changed. Test stopped.')
  }
  if(!run.switching && run.profile!==profile())throw Error('Screen size changed. Run again at this size.')
}
// Label the measured windows on the browser's User Timing track. These
// spans include the wait between frames and exclude the warm-up.
function traceWindow(name,start,end){
  const label='Sunfold · '+name
  performance.clearMeasures(label)
  performance.measure(label,{start,end})
}
const frame=()=>new Promise(resolve=>requestAnimationFrame(resolve))
async function prepare(){
  if(renderer)return
  if(!navigator.gpu)throw Error('Open this page over HTTPS in a WebGPU browser.')
  await init()
  const explorer=new Explorer()
  try { renderer=await makeRenderer(canvas,explorer,false,true) }
  finally { explorer.free() }
  ship=new Flight()
  const software=renderer.target!==canvas
  probe=queueProbe(renderer.target,software,()=>{
    renderer=null
    interrupt('Graphics device lost. Reload and try again.')
  })
  log?.renderer(renderer.target,software)
}

async function scenario(run,index,position,ship,advance){
  const route=routes[index]
  const {gpu,target}=renderer
  const software=target!==canvas
  const adaptive=run.mode==='adaptive'
  const motion=sampleBudget()
  const reconstructed=adaptive&&!software
  let phases=reconstructed?4:1
  gpu.forget_view()
  const pixels=adaptive?(software?100000:330000):parseInt(run.mode)*1000
  $('title').textContent=route.name
  $('counter').textContent='Flight '+(position+1)+' / '+run.total
  $('rate').textContent='Warming up'
  $('resolution').textContent=''
  const row=counters(index,run.mode)
  const times=[]
  let warm=0,epoch=0,previous=0,priorPixels=0,lastPaint=0,lastTime=0,skipped=0
  let lastSubmit=performance.now()
  const total=seconds*1000
  // Hold the opening pose while shader compilation and readback settle.
  // Wait for a successful submission before starting the measured clock.
  while(true){
    const timestamp=await frame()
    check(run)
    if(performance.now()-lastSubmit>20000)throw Error('Renderer stalled. Reload and try again.')
    if(gpu.busy()){
      if(epoch)skipped++
      continue
    }
    const start=performance.now()
    const measuring=warm && start-warm>=1000
    if(measuring){
      advance(epoch?Math.min(seconds,(start-epoch)/1000):0)
      if(reconstructed)phases=motion(timestamp-lastTime,!previous,gpu.motion_ms())
    }
    lastTime=timestamp
    const draw=performance.now()
    const [aspect,height]=reconstructed?displayView(canvas,target,gpu,phases):
      viewportFor(canvas,target,gpu,pixels,false,!adaptive)
    if(!gpu.fly(ship,aspect,height,false,measuring&&adaptive&&!software?6:0)){
      if(epoch)skipped++
      continue
    }
    const now=performance.now()
    lastSubmit=now
    if(!measuring){
      if(!warm)warm=now
      continue
    }
    if(!epoch)epoch=start
    const kpx=Math.round(rayPixels(target,phases)/1000)
    submission(row,start,draw,now,previous,kpx,priorPixels)
    if(previous)times.push(now-previous)
    previous=now
    priorPixels=kpx
    probe(now,row,()=>current===run && !run.stop)
    if(now-lastPaint>=180){
      $('rate').textContent=times.length?display(times.length*1000/row.ms)+' fps':'Measuring'
      $('resolution').textContent=target.width+' × '+target.height+(phases>1?' · '+kpx+'k rays':'')
      $('fill').style.transform='scaleX('+((position+Math.min(1,(now-epoch)/total))/run.total)+')'
      lastPaint=now
    }
    if(start-epoch>=total && times.length>=2)break
  }
  traceWindow(route.name+' · '+run.mode,epoch,lastSubmit)
  const result=summarize(row,times,skipped,software?'Software':'WebGPU')
  const old=results[index]
  if(old?.backend===result.backend)result.previous=old.fps
  results[index]=result
  save()
  const sent=log?.scenario(row,skipped)
  if(sent)run.uploads.push(sent)
  run.finished++
}

function cell(parent,name,text){
  const node=document.createElement(name)
  node.textContent=text
  parent.append(node)
  return node
}

function showDiagnostic(){
  const box=$('probeResults')
  box.hidden=!diagnostic
  if(!diagnostic)return
  const {hz,backend,samples}=diagnostic
  $('refresh').textContent='Browser '+display(hz)+' Hz · '+display(1000/hz)+' ms per refresh'
  const table=box.querySelector('table')
  table.replaceChildren()
  const header=table.createTHead().insertRow()
  cell(header,'th','View')
  for(const s of samples.filter(s=>s.scene===0))cell(header,'th',s.kpx+'k')
  const body=table.createTBody()
  for(const i of new Set(samples.map(s=>s.scene))){
    const tr=body.insertRow()
    cell(tr,'th',routes[i].name)
    for(const s of samples.filter(s=>s.scene===i)){
      const td=cell(tr,'td',display(s.rate)+'/s')
      td.className=s.rate>=hz?'fits':'over'
      cell(td,'small',display(s.gpuMs??s.wallMs)+' ms'+(s.gpuMs==null?'*':''))
    }
  }
  $('timingKey').textContent=backend+' · Offscreen frames/s and GPU time per frame.'+
    (samples.some(s=>s.gpuMs==null)?' *Batch time per frame where GPU timing is unavailable.':'')
}

async function browserRate(run,label='GPU check'){
  $('counter').textContent=label
  $('title').textContent='Browser refresh'
  $('rate').textContent='Measuring idle cadence'
  const idle=counters(0,'adaptive')
  await frame()
  const start=await frame()
  let previous=start
  while(previous-start<1000){
    const now=await frame()
    check(run)
    if(now<=previous)continue
    submission(idle,now,now,now,previous,0,0)
    previous=now
  }
  return idle
}

// Each submission contains at most eight passes and the next batch
// waits for readback. The measured loop never waits for a screen refresh.
async function measure(run,scene,task,pixels){
  const {gpu,target}=renderer
  const {aspect,reference,width,height}=dimensions(canvas,target,pixels,false,true)
  $('resolution').textContent=width+' × '+height
  $('rate').textContent='Warming up'
  const row=counters(scene,task)
  row.lo=row.hi=Math.round(width*height/1000)
  const test=gpu.offscreen(ship,aspect,reference,width,height)
  try{
    const start=performance.now()
    await test.batch(gpu,1)
    let perFrame=performance.now()-start
    check(run)
    $('rate').textContent='Timing offscreen'
    const measured=performance.now()
    // Aim for ~70 ms batches so Stop stays responsive on faster phones.
    // Only the first draw includes cold compilation or texture setup.
    for(let i=0;i<32 && row.ms<650;i++){
      const count=Math.max(1,Math.min(8,Math.floor(70/Math.max(.1,perFrame))))
      const before=performance.now()
      const pending=test.batch(gpu,count)
      const submitted=performance.now()
      const stamps=await pending
      const elapsed=performance.now()-before
      check(run)
      perFrame=elapsed/count
      row.n+=count
      row.ms+=elapsed
      row.worst=Math.max(row.worst,perFrame)
      row.draw+=submitted-before
      row.kpx+=count*row.lo
      for(const ms of stamps){
        row.queue+=ms
        row.qmax=Math.max(row.qmax,ms)
        row.probes++
      }
    }
    traceWindow('GPU check · '+routes[scene].name+' · '+width+'×'+height,measured,performance.now())
    return row
  }finally{test.free()}
}

async function gpuCheck(run){
  const idle=await browserRate(run)
  const rows=[idle],samples=[]
  const {gpu,target}=renderer
  const software=target!==canvas
  const native=Math.min(2150000,Math.round(canvas.clientWidth*canvas.clientHeight*devicePixelRatio**2))
  const sizes=[['330k',330000],['810k',810000]]
  if(native>900000)sizes.push(['adaptive',native])
  const views=[[0,3.8],[2,2.7],[4,2.7]]
  for(const [scene,time] of views){
    const route=routes[scene]
    $('title').textContent=route.name
    replay(ship,route)(time)
    const [aspect,height]=viewportFor(canvas,target,gpu,software?100000:330000)
    gpu.fly(ship,aspect,height,false)
    for(const [task,pixels] of sizes){
      const total=views.length*sizes.length
      $('counter').textContent='GPU check · '+(samples.length+1)+' / '+total
      await frame()
      check(run)
      const row=await measure(run,scene,task,pixels)
      rows.push(row)
      samples.push({scene,route:route.name,kpx:row.lo,passes:row.n,
        rate:1000*row.n/row.ms,wallMs:row.ms/row.n,drawMs:row.draw/row.n,
        gpuMs:row.probes?row.queue/row.probes:null,probes:row.probes})
      $('fill').style.transform='scaleX('+samples.length/total+')'
    }
  }
  diagnostic={build,size:run.dashboard,display:size(),date:Date.now(),backend:software?'Software':'WebGPU',
    hz:1000*idle.n/idle.ms,samples}
  try{localStorage.setItem(checkStore,JSON.stringify(diagnostic))}catch{}
  showDiagnostic()
  const sent=log?.diagnostic(rows)
  if(sent)run.uploads.push(sent)
  run.finished++
}

function showSteady(){
  const box=$('steadyResults')
  box.hidden=!steady
  if(!steady)return
  const {width,height,backend,steps}=steady
  $('steadySize').textContent='Bloom Sea · '+width+' × '+height+' · '+backend
  const table=box.querySelector('table')
  table.replaceChildren()
  const header=table.createTHead().insertRow()
  cell(header,'th','')
  for(const name of phases)cell(header,'th',name)
  const body=table.createTBody()
  for(const [name,key,plot] of [['FPS','fps',true],['GPU pass (ms)','pass',true],
      ['P95 gap (ms)','p95'],['Over 30 ms','longGaps'],['CPU draw (ms)','cpu'],['Samples','samples']]){
    const row=body.insertRow()
    cell(row,'th',name)
    const peak=plot?Math.max(.01,...steps.flatMap(s=>s.windows.map(w=>w[key]))):0
    for(const step of steps){
      const value=step[key]
      const td=cell(row,'td',value==null?'—':key==='samples'?value:display(value)+(key==='longGaps'?'%':''))
      if(!plot)continue
      const bars=cell(td,'div','')
      bars.className='bars'
      bars.setAttribute('aria-hidden','true')
      for(const win of step.windows){
        const bar=cell(bars,'i','')
        bar.style.height=win[key]==null?'0':Math.max(4,100*win[key]/peak)+'%'
      }
    }
  }
}

// One fixed scene per call. Associate delayed GPU timestamps with
// the window that submitted the pass, even across a phase boundary.
async function fixedScene(run,{scene,time,view,label,phases,seconds,rows,total}){
  const {gpu,target}=renderer
  replay(ship,routes[scene])(time)
  const [aspect,height]=view
  const kpx=Math.round(target.width*target.height/1000)
  const steps=[]
  $('counter').textContent=label
  $('title').textContent=routes[scene].name
  $('rate').textContent='Warming up'
  $('resolution').textContent=target.width+' × '+target.height
  let pending=null,last=performance.now()
  function collect(){
    const ms=gpu.motion_ms()
    if(ms>0&&pending){
      pending.queue+=ms
      pending.qmax=Math.max(pending.qmax,ms)
      pending.probes++
      pending=null
    }
  }
  async function submit(row,idle=false){
    if(idle)await new Promise(resolve=>setTimeout(resolve,idleDelay))
    while(true){
      await frame()
      check(run)
      if(performance.now()-last>20000)throw Error('Renderer stalled. Reload and try again.')
      if(gpu.busy())continue
      collect()
      const start=performance.now()
      const interval=row?(idle?1:6):0
      if(!gpu.fly(ship,aspect,height,false,interval))continue
      const now=performance.now()
      if(row)submission(row,start,start,now,last,kpx,kpx)
      if(gpu.sampled_pass())pending=row
      const gap=now-last
      last=now
      return gap
    }
  }
  // Warm up pipeline compilation and the swapchain outside the trace.
  await submit(null)
  const warm=last
  while(last-warm<(run.compare?1500:1000))await submit(null)
  for(const [i,name] of phases.entries()){
    const epoch=last, gaps=[], idle=name==='Idle'
    if(phases.length>1)$('counter').textContent=label+' · '+(i+1)+' / '+phases.length
    $('title').textContent=name
    $('rate').textContent=idle?idleDelay+' ms pause':'Continuous'
    for(let second=1;second<=seconds;second++){
      const row=counters(scene,'330k')
      rows.push(row)
      do { gaps.push(await submit(row,idle)) }
      while(last-epoch<second*1000)
      $('rate').textContent=display(1000*row.n/row.ms)+' fps'
      $('fill').style.transform='scaleX('+rows.length/total+')'
    }
    traceWindow(label+' · '+name,epoch,last)
    gaps.sort((a,b)=>a-b)
    steps.push({name,group:rows.slice(-seconds),p95:gaps[Math.ceil(gaps.length*.95)-1],
      longGaps:100*gaps.filter(ms=>ms>30).length/gaps.length})
  }
  // Only the final query may still be in flight. No extra render.
  while(pending && performance.now()-last<250){
    await frame()
    check(run)
    collect()
  }
  function stats(list){
    const sum=key=>list.reduce((v,r)=>v+r[key],0)
    const samples=sum('probes')
    return {fps:1000*sum('n')/sum('ms'),pass:samples?sum('queue')/samples:null,
      samples,cpu:sum('draw')/sum('n'),duration:sum('ms')}
  }
  return steps.map(({group,...step})=>({...step,...stats(group),windows:group.map(row=>stats([row]))}))
}

async function steadyCheck(run){
  const {gpu,target}=renderer
  const view=viewportFor(canvas,target,gpu,330000,false,true)
  const rows=[]
  const steps=await fixedScene(run,{scene:0,time:3.8,view,label:'Steady view',phases,seconds:6,rows,total:18})
  steady={build,size:run.dashboard,display:size(),date:Date.now(),backend:target===canvas?'WebGPU':'Software',
    width:target.width,height:target.height,steps}
  try{localStorage.setItem(steadyStore,JSON.stringify(steady))}catch{}
  showSteady()
  const sent=log?.diagnostic(rows)
  if(sent)run.uploads.push(sent)
  run.finished++
}

function showComparison(){
  const box=$('screenResults')
  box.hidden=!comparison
  if(!comparison)return
  const {width,height,backend,modes}=comparison
  $('screenSize').textContent=width+' × '+height+' · '+backend+' · 4 s per view'
  const table=box.querySelector('table')
  table.replaceChildren()
  const header=table.createTHead().insertRow()
  for(const name of ['','Fullscreen','Tab'])cell(header,'th',name)
  const body=table.createTBody()
  function metric(name,values,unit='',highlight=false){
    const row=body.insertRow()
    if(highlight)row.className='view'
    cell(row,'th',name)
    for(const v of values)cell(row,'td',v==null?'—':display(v)+unit)
  }
  metric('Idle callbacks',modes.map(m=>m.hz),' Hz')
  modes[0].steps.forEach(({name},i)=>{
    const values=key=>modes.map(m=>m.steps[i][key])
    metric(name,values('fps'),' fps',true)
    metric('GPU pass',values('pass'),' ms')
    metric('P95 gap',values('p95'),' ms')
    metric('Over 30 ms',values('longGaps'),'%')
  })
}

// Permit resizing only around an intentional browser UI transition.
// Keep the original backing buffer and camera when the tab gets shorter.
async function switchScreen(run,full){
  run.switching=true
  run.full=full
  if(full){
    if(!document.fullscreenEnabled)throw Error('Fullscreen unavailable. Try opening in Chrome.')
    if(document.fullscreenElement)throw Error('Exit fullscreen before starting the test.')
    try{
      await document.documentElement.requestFullscreen({navigationUI:'hide'})
      run.ownsScreen=true
    }catch{throw Error('Fullscreen blocked. Try opening in Chrome.')}
  }else{
    if(!document.fullscreenElement)throw Error('Fullscreen ended. Test stopped.')
    await document.exitFullscreen()
    run.ownsScreen=false
  }
  const start=performance.now()
  let changed=start
  run.profile=profile()
  do{
    await frame()
    check(run)
    if(profile()!==run.profile){
      run.profile=profile()
      changed=performance.now()
    }
    if(performance.now()-start>5000)throw Error('Screen size did not settle. Try again.')
  }while(performance.now()-changed<500)
  run.switching=false
}

async function compareScreens(run){
  const {target,gpu}=renderer
  const view=viewportFor(canvas,target,gpu,330000,false,true)
  const {width,height}=target
  const modes=[],rows=[]
  // Two groups of nine rows. Each starts with one zero-pixel
  // calibration followed by four one-second windows per scene.
  for(const name of ['Fullscreen','Tab']){
    canvas.style.visibility='hidden'
    $('resolution').textContent=''
    if(modes.length)await switchScreen(run,false)
    const idle=await browserRate(run,name)
    rows.push(idle)
    canvas.style.visibility=''
    const steps=[]
    for(const [scene,time] of [[2,2.7],[0,3.8]]){
      const [step]=await fixedScene(run,{scene,time,view,label:name,phases:[routes[scene].name],
        seconds:4,rows,total:18})
      steps.push(step)
    }
    modes.push({name,size:size(),hz:1000*idle.n/idle.ms,steps})
  }
  check(run)
  comparison={build,width,height,date:Date.now(),backend:target===canvas?'WebGPU':'Software',modes}
  try{localStorage.setItem(screenStore,JSON.stringify(comparison))}catch{}
  showComparison()
  const sent=log?.diagnostic(rows)
  if(sent)run.uploads.push(sent)
  run.finished++
}

async function run(indices,kind=''){
  if(current)return
  if(selection!==profile())recall()
  const compare=kind==='fullscreen',fixedView=kind==='steady'
  const hd=kind==='hd'||kind==='amber'
  const run={profile:selection,dashboard:size(),total:indices.length,mode:budget(),finished:0,uploads:[],compare}
  current=run
  message('')
  $('dashboard').hidden=true
  $('stage').classList.toggle('steady',fixedView||compare)
  $('stage').classList.toggle('compare',compare)
  $('stage').classList.toggle('hd',hd)
  $('stage').hidden=false
  $('title').textContent='Preparing flight'
  $('counter').textContent='Sunfold'
  $('rate').textContent='Starting WebGPU'
  $('resolution').textContent=''
  $('fill').style.transform='scaleX(0)'
  document.body.classList.add('running')
  $('stop').focus({preventScroll:true})
  log?.begin()
  const flights=[]
  let lock
  navigator.wakeLock?.request('screen').then(handle=>{
    if(current===run)lock=handle
    else handle.release()
  }).catch(()=>{})
  try{
    // Must issue the fullscreen request within the tap, before WebGPU setup.
    await switchScreen(run,true)
    await prepare()
    check(run)
    renderer.gpu.phases(1)
    if(hd||(indices.length&&run.mode==='adaptive'&&renderer.target===canvas)){
      const e=new Explorer()
      try{await renderer.gpu.enable_detail(e)}finally{e.free()}
      check(run)
    }
    if(hd)return await motionCheck(run,kind==='amber')
    if(kind==='shader')return await shaderProfile(run)
    if(compare)return await compareScreens(run)
    if(fixedView)return await steadyCheck(run)
    if(!indices.length)return await gpuCheck(run)
    // Simulate each approach before the suite. Amber alone needs 3,840
    // solver steps, enough to miss a refresh between routes on a phone.
    const steps=indices.map(i=>{
      const pilot=new Flight()
      flights.push(pilot)
      return replay(pilot,routes[i])
    })
    for(const [position,i] of indices.entries()){
      await scenario(run,i,position,flights[position],steps[position])
    }
    if(indices.length===1)message(routes[indices[0]].name+' complete.')
    else {
      const slowest=results.reduce((a,b)=>a.fps<b.fps?a:b)
      message('All six flights complete. Lowest average on '+slowest.route+' at '+display(slowest.fps)+' fps.')
    }
  }catch(error){
    const reason=run.stop||error.message||String(error)
    message(reason+(run.finished?' Completed results saved.':''),!run.stop)
  }finally{
    canvas.style.visibility=''
    run.switching=true
    if(run.ownsScreen && document.fullscreenElement){
      await document.exitFullscreen().catch(()=>{})
      if(!document.hidden)await frame()
    }
    for(const pilot of flights)pilot.free()
    lock?.release().catch(()=>{})
    current=null
    $('stage').hidden=true
    $('dashboard').hidden=false
    document.body.classList.remove('running')
    if(selection!==profile())recall(false)
    else entries.forEach((entry,i)=>paint(i))
    if(hd&&run.finished){
      $(kind==='amber'?'amberResults':'motionResults').scrollIntoView({block:'center'})
    }else if(kind==='shader'&&run.finished){
      $('shaderResults').scrollIntoView({block:'center'})
    }else if(compare&&run.finished){
      $('screenResults').scrollIntoView({block:'center'})
    }else if(!indices.length&&run.finished){
      $(fixedView?'steadyResults':'probeResults').scrollIntoView({block:'nearest'})
    }else if(indices.length===1&&run.finished){
      const i=indices[0]
      entries[i].classList.add('open')
      paint(i)
      entries[i].scrollIntoView({block:'nearest'})
    }else if(run.finished)$('list').scrollIntoView({block:'nearest'})
    if(run.uploads.length){
      const ok=(await Promise.all(run.uploads)).every(Boolean)
      if(!current && !ok)message('Upload failed. Results remain available here.',true)
    }
  }
}

routes.forEach(register)
$('about').addEventListener('toggle',showDevice,{once:true})
$('build').textContent='Build '+build
$('download').onclick=download
$('stop').onclick=()=>interrupt('Stopped.')
$('run').onclick=()=>run(routes.map((_,i)=>i))
$('run').disabled=false
$('gpuCheck').onclick=()=>run([])
$('gpuCheck').disabled=false
$('steady').onclick=()=>run([],'steady')
$('steady').disabled=false
$('fullscreen').onclick=()=>run([],'fullscreen')
$('fullscreen').disabled=false
$('shader').onclick=()=>run([],'shader')
$('shader').disabled=false
$('hd').onclick=()=>run([],'hd')
$('hd').disabled=false
$('amber').onclick=()=>run([],'amber')
$('amber').disabled=false
for(const input of document.querySelectorAll('input[name=budget]'))input.onchange=()=>recall()
document.addEventListener('keydown',e=>{if(e.key==='Escape')interrupt('Stopped.')})
document.addEventListener('visibilitychange',()=>{
  if(document.hidden)interrupt('Page hidden. Current flight discarded.')
})
window.addEventListener('resize',()=>{
  if(current&&!current.switching&&current.profile!==profile())interrupt('Screen changed. Current flight discarded.')
  else if(!current&&selection!==profile())recall()
})
screen.orientation?.addEventListener('change',()=>{
  if(current)interrupt('Orientation changed. Test stopped.')
})
recall()
