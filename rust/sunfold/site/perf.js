import init,{Explorer,Flight} from './sunfold.js'
import {makeRenderer,viewportFor} from './renderer.js'
import {routes,replay} from './routes.js'
import {performanceLog,queueProbe,counters,submission,motionBudget} from './performance.js'

const build='__SUNFOLD_BUILD__'
const $=id=>document.getElementById(id)
const canvas=$('screen')
const log=performanceLog(build,true)
const store='sunfold.bench1'
const seconds=6
const budget=()=>document.querySelector('[name=budget]:checked').value
const size=()=>[$('extent').clientWidth,$('extent').clientHeight,devicePixelRatio].join('×')
const profile=()=>budget()+'-'+size()
const display=n=>Number(n).toFixed(1)
let renderer,ship,probe,current,selection,results=[]
const entries=[]

function message(text,error=false){
  $('notice').textContent=text
  $('notice').classList.toggle('error',error)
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
    ['Over 50 ms',display(r.slow)+'%'],['Mean pixels',r.kpx+'k'],['Resizes',r.resizes],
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
  $('download').hidden=!results.some(Boolean)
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
  const json=JSON.stringify({profile:selection,scenarios:results.filter(Boolean)},null,2)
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
  if(run.profile!==profile())throw Error('Screen size changed. Run again at this size.')
}
const frame=()=>new Promise(resolve=>requestAnimationFrame(resolve))
async function prepare(){
  if(renderer)return
  if(!navigator.gpu)throw Error('Open this page over HTTPS in a WebGPU browser.')
  await init()
  const explorer=new Explorer()
  try { renderer=await makeRenderer(canvas,explorer) }
  finally { explorer.free() }
  ship=new Flight()
  const software=renderer.target!==canvas
  probe=queueProbe(renderer.target,software,()=>{
    renderer=null
    interrupt('Graphics device lost. Reload and try again.')
  })
  log?.renderer(renderer.target,software)
}

async function scenario(run,index,position){
  const route=routes[index]
  const {gpu,target}=renderer
  const software=target!==canvas
  const adaptive=run.mode==='adaptive'
  const motion=motionBudget()
  let pixels=adaptive?(software?100000:330000):parseInt(run.mode)*1000
  $('title').textContent=route.name
  $('counter').textContent='Flight '+(position+1)+' / '+run.total
  $('rate').textContent='Warming up'
  $('resolution').textContent=''
  const advance=replay(ship,route)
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
      if(adaptive&&!software)pixels=motion(timestamp-lastTime,!previous)
    }
    lastTime=timestamp
    const draw=performance.now()
    const [aspect,height]=viewportFor(canvas,target,gpu,pixels,false,!adaptive)
    if(!gpu.fly(ship,aspect,height,false)){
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
    const kpx=Math.round(target.width*target.height/1000)
    submission(row,start,draw,now,previous,kpx,priorPixels)
    if(previous)times.push(now-previous)
    previous=now
    priorPixels=kpx
    probe(now,row,()=>current===run && !run.stop)
    if(now-lastPaint>=180){
      $('rate').textContent=times.length?display(times.length*1000/row.ms)+' fps':'Measuring'
      $('resolution').textContent=target.width+' × '+target.height
      $('fill').style.transform='scaleX('+((position+Math.min(1,(now-epoch)/total))/run.total)+')'
      lastPaint=now
    }
    if(start-epoch>=total && times.length>=2)break
  }
  const result=summarize(row,times,skipped,software?'Software':'WebGPU')
  const old=results[index]
  if(old?.backend===result.backend)result.previous=old.fps
  results[index]=result
  save()
  const sent=log?.scenario(row,skipped)
  if(sent)run.uploads.push(sent)
  run.finished++
}

async function run(indices){
  if(current)return
  if(selection!==profile())recall()
  const run={profile:selection,total:indices.length,mode:budget(),finished:0,uploads:[]}
  current=run
  message('')
  $('dashboard').hidden=true
  $('stage').hidden=false
  $('title').textContent='Preparing flight'
  $('counter').textContent='Sunfold'
  $('rate').textContent='Starting WebGPU'
  $('resolution').textContent=''
  $('fill').style.transform='scaleX(0)'
  document.body.classList.add('running')
  $('stop').focus({preventScroll:true})
  log?.begin()
  let lock
  navigator.wakeLock?.request('screen').then(handle=>{
    if(current===run)lock=handle
    else handle.release()
  }).catch(()=>{})
  try{
    await prepare()
    check(run)
    for(const [position,i] of indices.entries())await scenario(run,i,position)
    if(indices.length===1)message(routes[indices[0]].name+' complete.')
    else {
      const slowest=results.reduce((a,b)=>a.fps<b.fps?a:b)
      message('All six flights complete. Lowest average on '+slowest.route+' at '+display(slowest.fps)+' fps.')
    }
  }catch(error){
    const reason=run.stop||error.message
    message(reason+(run.finished?' Completed results saved.':''),!run.stop)
  }finally{
    lock?.release().catch(()=>{})
    current=null
    $('stage').hidden=true
    $('dashboard').hidden=false
    document.body.classList.remove('running')
    if(selection!==profile())recall(false)
    else entries.forEach((entry,i)=>paint(i))
    if(indices.length===1&&run.finished){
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
$('build').textContent='Build '+build
$('download').onclick=download
$('stop').onclick=()=>interrupt('Stopped.')
$('run').onclick=()=>run(routes.map((_,i)=>i))
$('run').disabled=false
for(const input of document.querySelectorAll('input[name=budget]'))input.onchange=()=>recall()
document.addEventListener('keydown',e=>{if(e.key==='Escape')interrupt('Stopped.')})
document.addEventListener('visibilitychange',()=>{
  if(document.hidden)interrupt('Page hidden. Current flight discarded.')
})
window.addEventListener('resize',()=>{
  if(current&&current.profile!==profile())interrupt('Screen changed. Current flight discarded.')
  else if(!current&&selection!==profile())recall()
})
recall()
