// The private preview is the only collector. Each page load starts over.
// Times are milliseconds. Pixel counts are rounded to thousands.
const bounds = [8.6,11.5,14,17.5,20,25,30,34.5,42,50,67,84,100,150,200,250,500]
const origin = 'https://latch.tail68850f.ts.net:8445'
const preference = 'sunfold.performance'
const ms = n => Math.min(60000, Math.max(0, n))
const round = n => Math.round(n*10)/10

// The controlled benchmark and the flight loop use the same sleep interval.
export const idleDelay=460

export function counters(scene,task){
  return {scene,task,n:0,ms:0,worst:0,bins:Array(bounds.length+1).fill(0),
    update:0,draw:0,kpx:0,lo:Infinity,hi:0,resizes:0,queue:0,qmax:0,probes:0}
}

export function submission(row,start,draw,now,previous,size,pixels){
  if(previous){
    const dt=ms(now-previous)
    let bin=0
    while(dt>bounds[bin])bin++
    row.bins[bin]++
    row.ms+=dt
    row.worst=Math.max(row.worst,dt)
  }
  row.n++
  row.update+=ms(draw-start)
  row.draw+=ms(now-draw)
  row.kpx+=size
  row.lo=Math.min(row.lo,size)
  row.hi=Math.max(row.hi,size)
  if(pixels && size!==pixels)row.resizes++
}

// A queue probe includes previously queued work and callback scheduling.
// At most one outstanding probe, and no wait on the rendering path.
export function queueProbe(canvas,software,onLost){
  let queue, outstanding=false, sampledAt=-Infinity
  if(!software){
    try{
      const device=canvas.getContext('webgpu')?.getConfiguration?.()?.device
      if(device?.queue?.onSubmittedWorkDone)queue=device.queue
      device?.lost?.then(onLost)
    }catch{}
  }
  return (now,row,valid)=>{
    if(!queue || outstanding || now-sampledAt<1000)return
    sampledAt=now
    outstanding=true
    try{
      queue.onSubmittedWorkDone().then(()=>{
        if(document.hidden || !valid())return
        const elapsed=ms(performance.now()-now)
        row.queue+=elapsed
        row.qmax=Math.max(row.qmax,elapsed)
        row.probes++
      }).catch(()=>{queue=null}).finally(()=>{outstanding=false})
    }catch{queue=null;outstanding=false}
  }
}

export function performanceLog(build,benchmark=false) {
  if(location.origin!==origin || !isSecureContext) return null
  const params=new URLSearchParams(location.search)
  const option=params.get('perf')
  const test=option==='test'
  // Keep automated runs out of phone reports, including the live smoke tests.
  if(navigator.webdriver && !test) return null
  const mobile=navigator.userAgentData?.mobile ||
    (navigator.maxTouchPoints>0 && matchMedia('(pointer:coarse)').matches &&
      Math.min(screen.width,screen.height)<=800)
  if(!mobile && !test) return null
  const atlas=params.has('atlas')||location.hash.startsWith('#view=')
  // Capture the launch context before any test enters fullscreen.
  const standalone=matchMedia('(display-mode: standalone)').matches
  let enabled=true
  try { enabled=localStorage.getItem(preference)!=='off' } catch {}
  const switches=document.querySelectorAll('[data-performance]')
  let id, seq, timer, previous, pixels, rows, skipped, generation=0
  let probe, backend='unknown'
  let first=true
  function reset(){
    generation++
    id=Array.from(crypto.getRandomValues(new Uint8Array(8)),v=>v.toString(16).padStart(2,'0')).join('')
    rows=new Map()
    seq=skipped=previous=pixels=0
    clearTimeout(timer)
    timer=null
    for(const button of switches){
      button.hidden=false
      button.textContent='Share performance data · '+(enabled?'On':'Off')
      button.setAttribute('aria-pressed',String(enabled))
      button.onclick=()=>set(!enabled)
    }
  }
  function set(value){
    enabled=value
    try { localStorage.setItem(preference,value?'on':'off') } catch {}
    reset()
    if(enabled&&!benchmark)flush('start')
  }
  function flush(event){
    clearTimeout(timer)
    timer=null
    if(!enabled || (!rows.size && event==='sample'))return
    const records=Array.from(rows.values())
    rows.clear()
    for(const row of records){
      for(const field of ['ms','worst','update','draw','queue','qmax'])row[field]=round(row[field])
    }
    const report={v:1,build,id,seq:seq++,source:test?'test':'phone',event,backend,standalone,
      page:benchmark?'benchmark':atlas?'atlas':'flight',age:Math.round(performance.now()),skipped,
      display:Math.round(innerWidth*innerHeight*devicePixelRatio**2/10000)*10,rows:records}
    skipped=0
    // Do not block a frame on network I/O or queue a backlog if disconnected.
    return fetch('/performance',{method:'POST',credentials:'omit',referrerPolicy:'no-referrer',
      mode:'same-origin',keepalive:true,redirect:'error',
      headers:{'Content-Type':'application/json'},body:JSON.stringify(report)}).then(response=>response.ok).catch(()=>false)
  }
  function pause(){
    previous=0
    generation++
  }
  function hide(){
    pause()
    flush('sample')
  }
  addEventListener('pagehide',hide)
  document.addEventListener('visibilitychange',()=>{if(document.hidden)hide()})
  addEventListener('storage',e=>{
    if(e.key===preference && e.newValue==='off'){enabled=false;reset()}
  })
  if(option==='off')set(false)
  else {
    reset()
    if(option==='on')set(true)
    else if(!benchmark)flush('start')
  }
  function renderer(canvas,software){
    backend=software?'software':'webgpu'
    if(!benchmark)probe=queueProbe(canvas,software,()=>flush('lost'))
  }
  function begin(){
    reset()
    flush('start')
  }
  function scenario(row,misses){
    if(!enabled)return
    skipped=misses
    rows.set(row.scene,{...row})
    return flush('sample')
  }
  // A single benchmark ready report holds the browser calibration and
  // completed offscreen batches. Only sample reports describe flight FPS.
  function diagnostic(records){
    if(!enabled || !benchmark)return
    records.forEach((row,i)=>rows.set(i,{...row}))
    return flush('ready')
  }
  function frame(start,draw,canvas,player,detail,submitted,rays){
    if(!enabled || document.hidden)return
    if(!submitted){skipped++;return}
    const now=performance.now()
    const size=Math.round((rays??canvas.width*canvas.height)/1000)
    const near=player.nearest()
    const scene=atlas || player.distance(near)<(near===4?12:6.5)?near:5
    const task=detail?'detail':atlas?'atlas':player.parked()?'look':'flight'
    const key=scene+task
    let row=rows.get(key)
    if(!row){
      row=counters(scene,task)
      rows.set(key,row)
    }
    // Intentional idle refreshes have costs but no motion cadence.
    submission(row,start,draw,now,detail?0:previous,size,pixels)
    previous=detail?0:now
    pixels=size
    if(first){first=false;flush('ready')}
    else {
      const token=generation
      probe(now,row,()=>token===generation&&enabled)
      if(!timer)timer=setTimeout(()=>flush('sample'),6000)
    }
  }
  return {renderer,frame,pause,flush,begin,scenario,diagnostic,skip:()=>{if(enabled)skipped++},time:()=>enabled?performance.now():0}
}

// Only allow the extra tiers when the ship has room to turn. A timing
// from empty space can arrive just as the pilot points at a nearby fold.
export function flightBudget(controller,passMs,ship,canvas,interval,paused){
  const nearest=ship.nearest()
  const distance=ship.distance(nearest)
  const limit=distance<10?810000:distance<13?1080000:distance<16?1440000:2150000
  const display=canvas.clientWidth*canvas.clientHeight*devicePixelRatio**2
  return controller(interval,paused,passMs,Math.min(limit,display))
}

// Motion only. The controller runs locally even when sharing is off.
// Keep a single slow frame from causing a resize, then another slow frame.
// A stable run earns a higher tier. Repeated misses drop a tier faster.
export function motionBudget(){
  const levels=[85,110,145,190,250,330,410,510,640,810,1080,1440,1800,2150]
  const normal=levels.indexOf(810)
  let tier=5, ignore=1, clean=0, hold=0, severe=0
  let count=0, sum=0, late=0, stalls=0, at30=0
  let age=31
  const samples=[]
  function clear(){
    count=sum=late=stalls=at30=0
  }
  function resize(next){
    if(next!==tier){
      samples.length=0
      ignore=2
      hold=next<tier?3:0
      tier=next
    }
    clean=severe=0
    clear()
  }
  return (interval,paused,passMs=0,ceiling=810000)=>{
    if(paused || interval<=0){
      age=31
      samples.length=0
      resize(Math.min(tier,normal))
      ignore=1
      return levels[tier]*1000
    }
    // Keep only measurements of this render size. A delayed or missing
    // query must never block the usual cadence-based control.
    const fresh=passMs>0 && passMs<=60000
    if(fresh){
      age=0
      samples.push(passMs)
      if(samples.length>3)samples.shift()
    }else if(++age>30)samples.length=0
    // The last tier may reach the display's exact size via viewportFor.
    let cap=levels.findIndex(k=>1000*k>=ceiling)
    if(cap<0)cap=levels.length-1
    if(age>30)cap=Math.min(cap,normal)
    if(tier>cap){
      resize(cap)
    }else if(ignore)ignore--
    else{
      const dt=Math.min(interval,90)
      count++
      sum+=dt
      if(dt>25)late++
      if(dt>42)stalls++
      severe=dt>50?severe+1:0
      if(dt>=30 && dt<=36)at30++
      const mean=sum/count
      const peak=Math.max(0,...samples)
      // Reserve time for presentation. Aim for 60 Hz unless we are
      // already seeing a sustained higher refresh rate.
      const target=mean<13?mean*.84:13.6
      const costly=fresh && samples.length>=2 && Math.min(...samples.slice(-2))>15.5
      let step=0
      if(severe>=3)step=-3
      else if(fresh && passMs>27 && tier>5)step=Math.max(-3,5-tier)
      else if(costly)step=-1
      else if(count>=12 && count<24 && !hold && mean<17.8 && !late &&
              samples.length===3 && peak<target*.38 && tier<cap)step=3
      else if(count===12 && mean>27 && late>=6)step=-1
      // When a pan starts missing every third refresh, walk back an
      // earned increase in half a window. Keep the starting tier intact.
      else if(count===12 && tier>5 && at30>=4 && mean>20.5)step=-1
      else if(count===24){
        if(mean>20.5 || stalls>=2 || (late>=5 && mean>17.8))step=-1
        else{
          if(hold)hold--
          if(mean<17.8 && late<=1 && stalls===0)clean++
          else clean=0
          if(!hold && (clean>=2 || (clean===1 && mean<13)))step=1
        }
        if(!step)clear()
      }
      if(step>0 && age<=30){
        // A 60 Hz presentation cadence alone cannot tell a 2 ms and
        // a 16 ms view apart. Promote only after sustained headroom.
        step=Math.min(step,cap-tier)
        if(samples.length<3)step=0
        while(step>0 && peak*levels[tier+step]>target*levels[tier])step--
        if(!step){
          clean=0
          clear()
        }
      }
      if(step){
        // Keep moderate jitter and a fixed 30 Hz browser cadence from
        // driving the resolution to the minimum. Sustained heavier
        // loads can still use the tiers below the starting resolution.
        const mild=mean<23 && !stalls
        const floor=step===-1 && !costly && (mild || at30>=count*.83) ? Math.min(tier,5) : 0
        resize(Math.max(floor,Math.min(cap,tier+step)))
      }
    }
    return levels[tier]*1000
  }
}

// Keep the canvas constant. A phase count means one ray per that many
// display pixels. Only change the lattice on sustained GPU pressure.
// Frame intervals remain a fallback when timestamps are unavailable.
export function sampleBudget(){
  const grids=[1,2,4,6,9]
  let index=2,slow=0,total=0,n=0,clean=0,costs=[]
  function reset(){
    n=slow=total=clean=0
    costs=[]
  }
  return (interval,paused,ms)=>{
    if(paused){
      reset()
      index=Math.max(2,index)
    }else if(interval>0){
      n++
      total+=Math.min(100,interval)
      slow=interval>40?slow+1:0
      if(ms>0){
        costs.push(ms)
        if(costs.length>4)costs.shift()
      }
      const peak=Math.max(0,...costs)
      const floor=Math.min(...costs)
      // The 1080p orbit peaked at 17.1 ms while still holding 60 Hz.
      // The descent averaged 19.23 ms with repeated long gaps. Require
      // several samples over budget before going from four phases to six.
      const limit=index<3?17.2:21
      const sustained=costs.length>=3 && floor>limit
      const late=index===2 && n>=18 && total/n>18.5 &&
        costs.length>=3 && costs.reduce((a,b)=>a+b)/costs.length>17.2
      let next=index
      if(slow>=3 || (ms>38 && index<2))next=Math.max(index+1,2)
      else if(sustained||late)next++
      else if(n>=36){
        const mean=total/n
        if(mean>34 || (!costs.length && mean>23))next++
        else if(index && costs.length>=3 && peak*grids[index]/grids[index-1]<15 && mean<19){
          if(++clean>=2 || peak<5)next--
        }else clean=0
        n=total=0
      }
      if(next!==index){
        index=Math.max(0,Math.min(grids.length-1,next))
        reset()
      }
    }
    return grids[index]
  }
}
