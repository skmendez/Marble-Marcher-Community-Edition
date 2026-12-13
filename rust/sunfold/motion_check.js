
// Fixed output and matched paths. Do not mix the number of display
// pixels with the number of freshly traced samples in timing reports.
async function motionCheck(run,repeatAmber){
  const {gpu,target}=renderer
  const flights=[],rows=[],steps=[]
  try{
    // Keep the entire sequence at the same cost for the sustained test.
    // The comparison alternates which renderer goes first on each path.
    const plan=repeatAmber
      ?Array(6).fill([passes1080.find(route=>route.scene===4),4])
      :passes1080.flatMap((route,i)=>(i%2?[1,4]:[4,1]).map(n=>[route,n]))
    for(const [route,phases] of plan){
      const pilot=new Flight()
      flights.push(pilot)
      const advance=movingFlight(pilot,route.scene)
      steps.push({route,pilot,advance,phases})
    }
    const results=[]
    for(const [index,step] of steps.entries()){
      const {pilot,route,advance,phases}=step
      const mode=phases===1?'Native':'Rebuilt'
      const [aspect,height]=displayView(canvas,target,gpu,phases,true)
      gpu.forget_view()
      const kpx=Math.round(rayPixels(target,phases)/1000)
      $('title').textContent=route.name
      $('counter').textContent='1080p · '+mode+' · '+(index+1)+' / '+steps.length
      $('rate').textContent='Warming up'
      $('resolution').textContent=target.width+' × '+target.height
      const row=counters(route.scene,'adaptive')
      let previous=0,start=0,lastPaint=0,warm=0,pending=false
      const gaps=[]
      function collect(){
        const ms=gpu.motion_ms()
        if(pending&&ms>0){
          row.probes++
          row.queue+=ms
          row.qmax=Math.max(row.qmax,ms)
          pending=false
        }
      }
      const duration=4500
      const setup=performance.now()
      while(true){
        await frame()
        check(run)
        if(performance.now()-(previous||setup)>30000)throw Error('Renderer stalled. Try again.')
        if(gpu.busy())continue
        collect()
        const before=performance.now()
        if(warm&&before-warm>=1000&&!start)start=before
        if(start)advance(Math.min(before-start,duration)/1000)
        const draw=performance.now()
        if(!gpu.fly(pilot,aspect,height,false,start?3:0))continue
        const now=performance.now()
        if(!start){
          if(!warm)warm=now
          continue
        }
        if(gpu.sampled_pass())pending=true
        submission(row,before,draw,now,previous,kpx,kpx)
        if(previous)gaps.push(now-previous)
        previous=now
        if(now-lastPaint>180){
          $('rate').textContent=gaps.length?display(gaps.length*1000/row.ms)+' fps':'Measuring'
          $('fill').style.transform='scaleX('+((index+Math.min(1,(before-start)/duration))/steps.length)+')'
          lastPaint=now
        }
        if(before-start>=duration&&gaps.length)break
      }
      traceWindow('1080p · '+route.name+' · '+mode+(repeatAmber?' · '+(index+1):''),start,previous)
      while(pending&&performance.now()-previous<500){
        await frame()
        check(run)
        collect()
      }
      const result=summarize(row,gaps,0,target===canvas?'WebGPU':'Software')
      // For diagnostic reports queue stores GPU timestamps, not callback lag.
      results.push({route:route.name,mode,fps:result.fps,p95:result.p95,worst:row.worst,
        pass:row.probes?row.queue/row.probes:null,samples:row.probes,kpx,frames:row.n})
      rows.push(row)
    }
    const report={build,width:target.width,height:target.height,date:Date.now(),results}
    try{localStorage.setItem(repeatAmber?amberStore:motionStore,JSON.stringify(report))}catch{}
    if(repeatAmber){
      amberResult=report
      showAmber()
    }else{
      motionResult=report
      showMotion()
    }
    const sent=log?.diagnostic(rows)
    if(sent)run.uploads.push(sent)
    run.finished++
  }finally{
    gpu.phases(1)
    for(const pilot of flights)pilot.free()
  }
}

function showAmber(){
  const box=$('amberResults')
  box.hidden=!amberResult
  if(!amberResult)return
  const {width,height,results}=amberResult
  $('amberSize').textContent=width+' × '+height+' · '+
    (amberResult.build===build?'Rebuilt':'Earlier build '+amberResult.build)
  const table=box.querySelector('table')
  table.replaceChildren()
  const header=table.createTHead().insertRow()
  for(const name of ['Run','FPS','GPU ms','P95 gap'])cell(header,'th',name)
  const body=table.createTBody()
  for(const [i,r] of results.entries()){
    const row=body.insertRow()
    cell(row,'th',String(i+1))
    cell(row,'td',display(r.fps))
    cell(row,'td',r.pass==null?'—':display(r.pass))
    cell(row,'td',display(r.p95)+' ms')
  }
}

function showMotion(){
  const box=$('motionResults')
  box.hidden=!motionResult
  if(!motionResult)return
  const {width,height,results}=motionResult
  $('motionSize').textContent=width+' × '+height+' · '+
    (motionResult.build===build?'Same controls in both runs':'Earlier build '+motionResult.build)
  const table=box.querySelector('table')
  table.replaceChildren()
  const header=table.createTHead().insertRow()
  for(const name of ['','Native','Rebuilt'])cell(header,'th',name)
  const body=table.createTBody()
  for(const {name} of passes1080){
    const pair=['Native','Rebuilt'].map(mode=>results.find(r=>r.route===name&&r.mode===mode))
    for(const [label,key,unit] of [[name,'fps',' fps'],['GPU time','pass',' ms'],['P95 gap','p95',' ms']]){
      const row=body.insertRow()
      if(key==='fps')row.className='routeRate'
      cell(row,'th',label)
      for(const r of pair)cell(row,'td',r[key]==null?'—':display(r[key])+unit)
    }
  }
}
