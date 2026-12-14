
// The meter never wakes the renderer or waits for a query.
function flightMeter(){
  if(new URLSearchParams(location.search).get('gpu')!=='1')return null
  const node=document.createElement('div')
  node.id='gpuMeter'
  $('cover').after(node)
  const label=target===canvas?'GPU pass':'Software pass'
  let size, start, painted, frames, rate, cost, age
  return (reset,sample,phases)=>{
    const now=performance.now()
    const dimensions=target.width+' × '+target.height+(phases>1?' · '+Math.round(rayPixels(target,phases)/1000)+'k rays':' · native')
    if(!start || reset){
      start=now
      frames=0
      rate='—'
      size=null
    }else{
      frames++
      if(now-start>=500){
        rate=(1000*frames/(now-start)).toFixed(1)
        frames=0
        start=now
      }
    }
    // Samples arrive before viewport changes. Never label the previous
    // frame's timing with the new dimensions.
    if(size!==dimensions){
      cost=age=0
      painted=-Infinity
      size=dimensions
    }else{
      if(sample>0){cost=sample;age=0}
      else age++
    }
    if(now-painted<250)return
    painted=now
    const timing=age>30?'unavailable':cost?cost.toFixed(1)+' ms':'—'
    node.textContent=label+'  '+timing+'\n'+rate+' fps  ·  '+size
  }
}

// Flight and survey share the renderer, audio device and saved voices.
// Only one input loop runs. Flight never changes the survey's camera.
function startFlight(detail,native) {
  const samples=sampleBudget()
  const ship = new Flight()
  ship.seed_sun(crypto.getRandomValues(new Uint32Array(1))[0])
  if(practice)ship.use_drive(driveStart())
  else if(crossing)ship.use_crossing(savedCrossing())
  else if(sirocco)ship.use_sirocco()
  else if(sandTour)ship.use_sand()
  else if(voyage)ship.use_voyage(systemIndex)
  else if(relief)ship.use_relief()
  else if(planetoids)ship.use_planetoids()
  if(!rollOnly)ship.restore_voices(memory.voices)
  const speed = $('velocity')
  const control = $('drive')
  const modes = $('driveModes')
  const pad = $('thumbstick')
  const axle = {turn:0,gas:0}
  const meter = flightMeter()
  const interval = target===canvas || meter ? 6 : 0
  const fingers = new Map()
  const archive = sirocco ? 'sunfold.sirocco-pins1' : sandTour ? 'sunfold.sand-pins1' : voyage ? 'sunfold.voyage-pins1.'+systemIndex : relief ? 'sunfold.relief-pins1' : planetoids ? 'sunfold.landing1' : 'sunfold.orbits1'
  let pins = []
  if(!rollOnly)try { pins = JSON.parse(localStorage.getItem(archive)||'[]').filter(p=>Array.isArray(p.state)&&[19,21,23,32,34].includes(p.state.length)) } catch {}
  let modal = null, first = false, tracking = false, hold, previous, stamp = 0
  let rate = 1, queued = false, lastMode = '', lastSound = 0
  let course, finalFrames=0
  const chart = rollOnly ? null : flightChart(ship, dismiss, n=>{tracking=n}, logbook)
  const bodyName = i=>ship.name(i)
  const tour = $('tour')
  let chapter=1, onGround=false, forwardHeld=false
  const picker=$('voyage')
  const zoomable=()=>ship.relief_overview()||ship.sun_overview()||ship.sand_overview()
  const stops=['Sun Gate','Slip Face','Low orbit','High Drift']
  const routeCount=sirocco?stops.length:sandTour?5:solarTour?8:12
  const routeName=i=>sirocco?stops[i]:sandTour?ship.sand_name(i):solarTour?ship.sun_name(i):ship.voyage_name(i)
  const tourKey=sirocco?'sirocco':sandTour?'sand':solarTour?'sun':'relief'
  if(sirocco){
    $('flight').classList.add('sirocco')
    tour.setAttribute('aria-label','Sirocco')
    picker.setAttribute('aria-label','Start a flight on Sirocco')
    $('prevMoon').setAttribute('aria-label','Previous view')
    $('nextMoon').setAttribute('aria-label','Next view')
    $('arrive').title='Launch into orbit or land (L)'
  }
  let windRate=1
  if(sandTour){
    tour.setAttribute('aria-label','Sirocco')
    picker.setAttribute('aria-label','Choose a dune route')
    $('prevMoon').setAttribute('aria-label','Previous route')
    $('nextMoon').setAttribute('aria-label','Next route')
    $('arrive').title='Land or return to orbit (L)'
    $('depth').title='Watch the dunes in real time or time-lapse'
    $('depth').onclick=()=>{
      windRate=windRate===1?4:windRate===4?12:1
      $('depth').textContent='Wind '+windRate+'×'
      wakeShip()
    }
    $('zoom').oninput=()=>zoomBy(0)
  }
  if(solarTour){
    tour.setAttribute('aria-label','Solar tour')
    picker.setAttribute('aria-label','Choose a solar route')
    $('prevMoon').setAttribute('aria-label','Previous route')
    $('nextMoon').setAttribute('aria-label','Next route')
    $('arrive').title='Dive or return to orbit (L)'
    $('depth').textContent='Drop in'
    $('depth').title='Fly toward the centre of your view. Gold means the outer shell is clear.'
    $('depth').onclick=()=>{
      ship.drop_in()
      gpu.forget_view()
      wakeShip()
    }
    $('zoom').oninput=()=>zoomBy(0)
  }
  if(voyage){
    $('voyageLink').href='?planetoids'
    $('voyageLink').textContent='First gallery ↗'
  }
  if(voyage||localTour){
    tour.classList.add('voyaging')
    for(let i=0;i<routeCount;i++){
      const label=String(i+1).padStart(2,'0')+'  '+routeName(i)
      picker.add(new Option(label,i))
    }
    picker.hidden=false
    picker.onchange=()=>{
      visit(Number(picker.value)-(localTour?0:4*systemIndex))
      picker.blur()
    }
  }
  function visit(index,land=false) {
    if(voyage){
      const id=(4*systemIndex+index+12)%12
      const url=new URL(location.href)
      url.searchParams.set('voyage',id+1)
      url.hash=''
      if(Math.floor(id/4)!==systemIndex)return location.assign(url)
      if(!$('flight').hidden||!location.hash.startsWith('#flight='))history.replaceState(null,'',url)
    }
    clearInput()
    tracking=false
    rate=1
    first=false
    setTools(false)
    if(localTour){
      chapter=(index+routeCount)%routeCount
      if(sirocco)ship.visit_sirocco(chapter)
      else if(sandTour){
        windRate=1
        $('depth').textContent='Wind 1×'
        ship.visit_sand(chapter)
      }else ship.visit_sun(chapter)
      const url=new URL(location.href)
      url.searchParams.set(tourKey,chapter+1)
      url.hash=''
      if(!$('flight').hidden||!location.hash.startsWith('#flight='))history.replaceState(null,'',url)
    }else{
      chapter=(index+4)%4
      ship.visit(chapter,land)
    }
    if(relief||localTour)$('zoom').value=0
    showChapter(chapter,ship.parked())
    gpu.forget_view()
    stamp=0
    wakeShip()
  }
  function showChapter(index,land) {
    chapter=index
    onGround=land
    if(localTour){
      picker.value=chapter
      $('moon').textContent=routeName(chapter)
      document.title=routeName(chapter)+' · Sunfold'
      $('roll').title='Hold to move forward (W)'
      return
    }
    $('moon').textContent=bodyName(chapter)
    if(voyage){
      picker.value=4*systemIndex+chapter
      document.title=bodyName(chapter)+' · Sunfold'
    }
    $('arrive').textContent=land?'Wide view':'Land'
    $('roll').hidden=!land
  }
  function zoomBy(amount){
    const slider=$('zoom')
    slider.value=Number(slider.value)+amount
    if(solarTour)ship.zoom_sun(Number(slider.value)/1000)
    else ship.zoom_relief(Number(slider.value)/1000)
    gpu.forget_view()
    wakeShip()
  }
  let levels=9
  if(relief){
    $('otherWorlds').href='?planetoids'
    $('otherWorlds').textContent='First gallery ↗'
    $('zoom').oninput=()=>zoomBy(0)
    $('depth').onclick=()=>{
      levels=({1:2,2:3,3:5,5:9,9:1})[levels]
      ship.relief_levels(levels)
      $('depth').textContent=levels===1?'1 fold':levels+' folds'
      gpu.forget_view()
      wakeShip()
    }
  }
  if(planetoids||localTour){
    $('prevMoon').onclick=()=>visit(chapter-1)
    $('nextMoon').onclick=()=>visit(chapter+1)
    $('arrive').onclick=()=>{
      clearInput()
      if(sirocco){
        tracking=false
        rate=1
        if(ship.mode()==='Orbit burn'||ship.mode()==='Landing')ship.manual(true)
        else if(ship.can_descend()&&ship.distance(1)>ship.reference_radius(1)+1.85)ship.descend()
        else ship.orbit()
        wakeShip()
      }else if(sandTour){
        if(ship.sand_overview())ship.land_sand()
        else{
          ship.orbit_sand()
          $('zoom').value=0
          showChapter(0,false)
          const url=new URL(location.href)
          url.searchParams.set('sand',1)
          url.hash=''
          history.replaceState(null,'',url)
        }
        gpu.forget_view()
        wakeShip()
      }else if(solarTour)visit(ship.sun_overview()?7:0)
      else visit(chapter,!onGround)
    }
    const roll=$('roll')
    function holdForward(){
      if(ship.parked()||ship.mode()==='Rolling')chooseDrive('Roll')
      roll.dataset.held=''
      forwardHeld=true
      wakeShip()
    }
    roll.onpointerdown=e=>{
      roll.setPointerCapture(e.pointerId)
      holdForward()
    }
    roll.onlostpointercapture=roll.onpointercancel=roll.onpointerup=releaseForward
    roll.oncontextmenu=e=>e.preventDefault()
    roll.onkeydown=e=>{if(e.key==='Enter'&&!e.repeat)holdForward()}
    roll.onkeyup=e=>{if(e.key==='Enter')releaseForward()}
    roll.onblur=releaseForward
    const slot=Number(search.get(tourKey))-1
    if(localTour)visit(Number.isInteger(slot)&&slot>=0&&slot<routeCount?slot:0)
    else visit(voyage?(voyage-1)%4:relief?(Number.isInteger(slot)&&slot>=0&&slot<4?slot:2):1)
  }
  // Orbital altitude is relative to the reference sphere. The down arrow
  // on the speed readout is clearance above the actual folded terrain.
  function telemetry() {
    if(course)return course.update()
    const mode=ship.mode(), i=ship.view_body()
    const heading=mode==='Transfer'||(tracking&&mode!=='Parked')
    const targetHeight=ship.target_altitude()
    const relative=heading&&targetHeight<0?ship.target():i
    if(mode!==lastMode) {
      $('flight').classList.toggle('driving',mode==='Roll')
      // Passive ground contact can occur in either flight mode.
      const label=mode==='Rolling'?(ship.assisted()?'Assist':'Coast'):mode
      control.dataset.mode=label
      $('mode').textContent=label
      lastMode=mode
    }
    let value = mode==='Parked' ? ship.name(i) : (ship.speed(relative)*100).toFixed(1)+' m/s'
    if(sirocco && mode!=='Parked' && targetHeight<0 && mode!=='Coast to burn'){
      const h=ship.distance(1)-ship.reference_radius(1)
      if(h>1.9)value+=' · '+distanceText(h)
      else if(mode!=='Roll'||ship.clearance()>.005)value+=' · ↧ '+distanceText(ship.radar_height())
    }else if(['Assist','Landing','Coast'].includes(mode)){
      const gap=ship.clearance()*100
      if(gap<35)value+=' · ↧ '+gap.toFixed(1)+' m'
    }
    if (speed.textContent !== value) speed.textContent=value
    const cue=$('bearing')
    const waiting=mode==='Coast to burn'||mode==='Transfer arc'
    const warp=waiting||mode==='Coast'||mode==='Transfer'
    if(!warp || (waiting&&ship.countdown()<1))rate=1
    $('warp').hidden=first||!warp
    if(!$('warp').hidden){
      $('warp').textContent=rate+'×'
      pressed('warp',rate>1)
    }
    cue.hidden=first||(!heading && !warp && targetHeight<0 && !['Burn','Orbit burn','Landing','Ingress'].includes(mode))
    if(!cue.hidden) {
      cue.firstElementChild.textContent=bodyName(relative)
      const height=ship.distance(relative)-ship.reference_radius(relative)
      const clock=waiting?'T − '+ship.countdown().toFixed(1)+' s':''
      const altitude=distanceText(height)
      cue.lastElementChild.textContent=targetHeight>=0?
        altitude+' → '+Math.round(targetHeight)+' m'+(waiting?' · '+clock:''):
        clock||(mode==='Coast'&&height>=0&&height<=3?altitude+' altitude':
          distanceText(ship.distance(relative))+' to centre')
    }
    $('readout').hidden=first
    if(sirocco){
      const busy=mode==='Orbit burn'||mode==='Landing'
      const action=busy?'Stop':ship.can_descend()&&ship.distance(1)>ship.reference_radius(1)+1.85?'Land':'Orbit'
      const drive=ship.parked()||mode==='Rolling'||mode==='Roll'?'Roll':'Fly'
      tour.hidden=first
      cue.hidden=first||(!waiting&&targetHeight<0)
      $('roll').hidden=busy||warp||mode==='Burn'
      if($('arrive').textContent!==action)$('arrive').textContent=action
      if($('roll').textContent!==drive)$('roll').textContent=drive
    }else if(localTour){
      tour.hidden=first||!cue.hidden||!$('warp').hidden
      $('relief').hidden=tour.hidden||!zoomable()||!$('instruments').hidden||!modes.hidden
      const wide=zoomable()
      if(solarTour && wide){
        const drop=$('depth')
        const clear=ship.sun_entry_clear()
        if(drop.classList.contains('clearEntry')!==clear){
          drop.classList.toggle('clearEntry',clear)
          drop.textContent=clear?'↓ Drop in':'Drop in'
          drop.setAttribute('aria-label',clear?'Drop in through open fissure':'Drop in')
        }
      }
      if(chapter===0 && !wide){
        const name=sandTour&&ship.parked()?'Sirocco':'Free flight'
        if($('moon').textContent!==name)$('moon').textContent=name
      }
      const action=sandTour?(wide?'Land':'Orbit'):(wide?'Dive':'Sun')
      const drive=ship.parked()||mode==='Rolling'||mode==='Roll'?'Roll':'Fly'
      if($('arrive').textContent!==action)$('arrive').textContent=action
      $('roll').hidden=wide
      if($('roll').textContent!==drive)$('roll').textContent=drive
    }else if(planetoids){
      if(i<4 && chapter!==i)showChapter(i,ship.parked())
      if(ship.parked() && i<4 && !onGround)showChapter(i,true)
      tour.hidden=first||!cue.hidden||!$('warp').hidden
      if(relief)$('relief').hidden=tour.hidden||!ship.relief_overview()||!$('instruments').hidden||!modes.hidden
    }
  }
  function setTools(open){
    if(open)setModes(false)
    $('instruments').hidden=!open
    if(relief||localTour)$('relief').hidden=open||tour.hidden||!zoomable()
    $('roseKey').setAttribute('aria-expanded',String(open))
    $('roseKey').querySelector('use').setAttribute('href',open?'#close':'#rose')
  }
  function releaseForward(){
    forwardHeld=false
    delete $('roll').dataset.held
  }
  function clearInput() {
    releaseForward()
    releasePad()
    setModes(false)
    down.clear()
    fingers.clear()
    previous=null
    clearTimeout(hold)
  }
  function dismiss(){
    gpu.forget_view()
    modal=null
    $('cover').hidden=true
    $('planner').hidden=$('guide').hidden=true
    clearInput()
    stamp=0
    rate=1
    wakeShip()
  }
  function openPanel(id){
    perf?.pause()
    clearInput()
    choir.engines(0,0)
    setTools(false)
    modal=id
    $('cover').hidden=false
    $('guide').hidden=id!=='guide'
    $('planner').hidden=id!=='planner'
    if (id==='planner') chart.open()
  }
  function logbook(){
    $('logbook').replaceChildren()
    pins.forEach(({state,name},i)=>{
      const row=document.createElement('div')
      row.className='saved'
      const btn=document.createElement('button')
      btn.textContent=name
      btn.onclick=()=>{
        if(ship.restore(state)){tracking=false;dismiss()}
      }
      const link=iconButton('Copy link','share',async ()=>{
        const url=location.origin+location.pathname+(sirocco?'?sirocco':sandTour?'?sand':voyage?'?voyage='+(systemIndex*4+Math.min(state[1],3)+1):relief?'?relief':planetoids?'?planetoids':'')+'#flight='+state.join(',')
        try {await navigator.clipboard.writeText(url); acknowledge(link)}
        catch { prompt('Link',url) }
      })
      const del=iconButton('Remove pin','close',()=>{
        pins.splice(i,1)
        save()
        logbook()
      })
      row.append(btn,link,del)
      $('logbook').append(row)
    })
  }
  function save() {
    try {localStorage.setItem(archive,JSON.stringify(pins))}
    catch {warn('Storage unavailable')}
  }
  function pinShip(){
    const state=Array.from(ship.snapshot())
    pins.unshift({name:ship.name(state[1])+' · '+ship.mode(),state})
    save()
    acknowledge($('bookmark'))
  }
  function link(){
    const view=new URLSearchParams(location.hash.slice(1)).get('flight')
    if(view && !ship.restore(view.split(',').map(Number))) warn('View unavailable')
    tracking=false
    dismiss()
  }
  function setModes(open){
    modes.hidden=!open
    control.setAttribute('aria-expanded',String(open))
    if(open){
      pressed('driveAssist',ship.assisted())
      pressed('driveCoast',ship.mode()==='Coast'||(ship.mode()==='Rolling'&&!ship.assisted()))
      pressed('driveRoll',ship.rolling())
    }
  }
  function chooseDrive(mode){
    clearInput()
    rate=1
    tracking=false
    if(mode==='Roll'){
      first=false
      if(solarTour&&ship.sun_overview())visit(1)
      ship.start_roll()
    }else ship.manual(mode==='Assist')
    lastMode=''
    setTools(false)
    telemetry()
    gpu.forget_view()
    wakeShip()
  }
  function brake(){
    clearInput()
    rate=1
    tracking=false
    ship.brake()
  }
  function cockpit(){
    gpu.forget_view()
    first=!first
    setTools(false)
  }
  function listen(){
    try{
      const on=choir.toggle()
      $('listen').querySelector('use').setAttribute('href',on?'#speaker':'#muted')
      pressed('listen',on)
      if(!practice)choir.listen(ship)
    } catch {warn('Sound unavailable')}
  }
  control.onclick=()=>{
    const open=modes.hidden
    setTools(false)
    setModes(open)
  }
  for(const name of ['Assist','Coast','Roll']){
    $('drive'+name).onclick=()=>chooseDrive(name)
  }
  document.addEventListener('pointerdown',e=>{
    if(!modes.hidden&&!control.contains(e.target)&&!modes.contains(e.target))setModes(false)
  },true)
  $('warp').onclick=()=>{
    if(!$('warp').hidden)rate=rate===1?4:rate===4?12:1
  }
  $('plot').onclick=()=>openPanel('planner')
  $('roseKey').onclick=()=>setTools($('instruments').hidden)
  $('flightHelp').onclick=()=>openPanel('guide')
  $('listen').onclick=listen
  $('visor').onclick=cockpit
  if(document.fullscreenEnabled){
    const button=$('fullscreen')
    function syncScreen(){
      const full=!!document.fullscreenElement
      button.title=full?'Exit fullscreen':'Enter fullscreen'
      button.setAttribute('aria-label',button.title)
      button.querySelector('path').setAttribute('d',full?
        'M4 9h5V4m6 0v5h5M4 15h5v5m6 0v-5h5':'M9 4H4v5m11-5h5v5M4 15v5h5m6 0h5v-5')
      clearInput()
    }
    document.addEventListener('fullscreenchange',syncScreen)
    button.hidden=false
    button.onclick=async()=>{
      try{
        if(document.fullscreenElement)await document.exitFullscreen()
        else await document.documentElement.requestFullscreen({navigationUI:'hide'})
        setTools(false)
      }catch{warn('Fullscreen unavailable. Try opening in Chrome.')}
    }
  }
  $('bookmark').onclick=pinShip
  $('survey').onclick=()=>location.assign('?atlas')
  function home(){
    if(localTour)return visit(0)
    if(planetoids)return visit(relief?2:1)
    ship.home()
    tracking=false
    gpu.forget_view()
  }
  $('home').onclick=()=>{home();dismiss()}
  $('back').onclick=dismiss
  $('cover').onclick=e=>{if(e.target===$('cover'))dismiss()}

  // Pair by pointer ID. Read translation, log-free span change and roll
  // together. A paired update consumes the two displacement samples once.
  function snapshot() {
    return [...fingers.values()].slice(0,2).map(p=>[p.x,p.y])
  }
  function releasePad(){
    pad.hidden=true
    axle.turn=axle.gas=0
  }
  function steer(p) {
    const dx=p.x-p.startX, up=p.startY-p.y
    const r=p.radius, length=Math.max(r,Math.hypot(dx,up))
    const x=dx/length,y=up/length
    // Independent dead zones keep long straight drives and pivots precise.
    const response=v=>Math.sign(v)*Math.max(0,(Math.abs(v)-.10)/.90)
    axle.turn=response(x)
    axle.gas=response(y)
    pad.firstElementChild.style.transform='translate('+x*r*.72+'px,'+(-y*r*.72)+'px)'
  }
  function engagePad(p) {
    const r=clamp(Math.min(innerWidth,innerHeight)*.15,46,74)
    p.startX=p.x;p.startY=p.y;p.radius=r
    pad.style.width=pad.style.height=2*r+'px'
    pad.style.transform='translate('+(p.x-r)+'px,'+(p.y-r)+'px)'
    pad.hidden=false
    steer(p)
  }
  function gestures(){
    const now=snapshot()
    const old=previous
    previous=now
    if(!old||old.length!==now.length||!now.length)return
    if(now.length===1){
      if(ship.rolling())return
      const dx=now[0][0]-old[0][0],dy=now[0][1]-old[0][1]
      if(dx||dy){tracking=false;ship.look(dx*.006,dy*.006,0)}
      return
    }
    const pair=([a,b])=>{
      const dx=b[0]-a[0],dy=b[1]-a[1]
      return [(a[0]+b[0])/2,(a[1]+b[1])/2,Math.hypot(dx,dy),Math.atan2(dy,dx)]
    }
    const a=pair(old),b=pair(now)
    if(Math.min(a[2],b[2])<16)return
    if(ship.rolling()){
      ship.zoom_roll(b[2]/a[2])
      return
    }
    const angle=Math.atan2(Math.sin(b[3]-a[3]),Math.cos(b[3]-a[3]))
    if(Math.abs(angle)>2.3)return
    if(zoomable()){
      zoomBy(370*Math.log(b[2]/a[2]))
      return
    }
    const span=b[2]-a[2]
    let x=b[0]-a[0],y=a[1]-b[1]
    // Aim a burn with one finger. Parallel fingers translate in the
    // displayed axes, including when the pilot has rolled the camera.
    if(Math.hypot(x,y)<.65*(Math.abs(span)+Math.abs(angle)*b[2]))x=y=0
    const gain=2.3/Math.min(innerHeight,innerWidth)
    ship.look(0,0,angle)
    if(x||y||span){
      rate=1
      ship.gesture(x*gain,y*gain,span*gain)
    }
  }
  canvas.onpointerdown=e=>{
    if(modal||course?.finished()||fingers.size>=2)return
    setTools(false)
    canvas.setPointerCapture(e.pointerId)
    gestures()
    const p={x:e.clientX,y:e.clientY,moved:0,solo:!fingers.size}
    fingers.set(e.pointerId,p)
    previous=snapshot()
    clearTimeout(hold)
    if(fingers.size>1){
      // A paired gesture owns both contacts until both have lifted.
      releasePad()
      for(const finger of fingers.values())finger.solo=false
    }
    else if(ship.rolling())engagePad(p)
    else if(!zoomable() && !first && Math.hypot(e.clientX-innerWidth*.5,e.clientY-innerHeight*.62)<Math.max(52,innerHeight*.11)){
      hold=setTimeout(brake,320)
    }
  }
  canvas.onpointermove=e=>{
    const p=fingers.get(e.pointerId)
    if(!p)return
    p.moved+=Math.hypot(e.clientX-p.x,e.clientY-p.y)
    if(p.moved>4)clearTimeout(hold)
    p.x=e.clientX;p.y=e.clientY
    if(p.solo&&!pad.hidden)steer(p)
  }
  function end(e){
    const p=fingers.get(e.pointerId)
    if(!p)return
    clearTimeout(hold)
    if(e.type==='pointerup'){
      gestures()
      if(p.solo&&p.moved<4&&first)cockpit()
    }
    fingers.delete(e.pointerId)
    releasePad()
    previous=snapshot()
  }
  canvas.onpointerup=canvas.onpointercancel=canvas.onlostpointercapture=end
  canvas.onwheel=e=>{
    if(modal)return
    e.preventDefault()
    rate=1
    if(ship.rolling())return ship.zoom_roll(Math.exp(clamp(-e.deltaY*.0015,-1,1)))
    if(zoomable())return zoomBy(-e.deltaY*.55)
    ship.gesture(0,0,clamp(-e.deltaY*.001,-.28,.28))
  }
  document.onkeydown=e=>{
    if(e.metaKey||e.ctrlKey||e.altKey)return
    if(course)return course.key(e)
    if(e.code==='Escape'){
      if(modal)dismiss()
      else if(first)cockpit()
      else if(!modes.hidden)setModes(false)
      else setTools(false)
      return
    }
    if(modal||e.target===picker)return
    if(e.target===$('zoom')&&e.code.startsWith('Arrow'))return
    if(e.code==='Space'||e.code.startsWith('Arrow'))e.preventDefault()
    if(e.repeat)return
    const one={Space:()=>chooseDrive(ship.assisted()?'Coast':'Assist'),
      KeyG:()=>chooseDrive(ship.rolling()?'Assist':'Roll'),
      KeyB:brake,KeyP:pinShip,KeyM:()=>openPanel('planner'),
      KeyH:cockpit,KeyF:listen,Slash:()=>openPanel('guide'),KeyR:home,
      KeyT:$('warp').onclick, KeyO:()=>{clearInput();ship.orbit();tracking=!sirocco}}
    if(localTour && /^Digit[1-8]$/.test(e.code) && Number(e.code.slice(-1))<=routeCount)visit(Number(e.code.slice(-1))-1)
    else if(localTour && e.code==='KeyL')$('arrive').click()
    else if(planetoids && /^Digit[1-4]$/.test(e.code))visit(Number(e.code.slice(-1))-1)
    else if(planetoids && e.code==='KeyL')visit(chapter,!onGround)
    else if(one[e.code])one[e.code]()
    else down.add(e.code)
  }
  document.onkeyup=e=>down.delete(e.code)
  window.onblur=clearInput
  if(!rollOnly)window.onhashchange=link
  window.onresize=()=>{
    if(!pad.hidden)clearInput()
    if(modal==='planner')chart.draw()
    if(course?.finished()){finalFrames=0;wakeShip()}
  }
  document.onvisibilitychange=()=>{
    clearInput();stamp=0;gpu.forget_view()
    choir.focus(!document.hidden)
    wakeShip()
  }

  function wakeShip(){
    if(!queued&&!modal&&!document.hidden) {
      queued=true
      requestAnimationFrame(update)
    }
  }
  function update(now){
    queued=false
    if(modal||document.hidden)return
    const started=perf?.time()
    const elapsed=stamp?(now-stamp):0
    const dt=Math.max(0,Math.min(elapsed/1000,.4))
    stamp=now
    gestures()
    const dx=axis('ArrowRight','ArrowLeft'),dy=axis('ArrowUp','ArrowDown'),roll=axis('KeyX','KeyZ')
    const driving=ship.rolling()
    if(!driving&&(dx||dy||roll)){
      tracking=false
      ship.look(dx*dt*1.6,dy*dt*1.6,roll*dt*1.6)
    }
    const x=axis('KeyD','KeyA')+(driving?axle.turn+dx:0),y=driving?0:axis('KeyE','KeyQ')
    const z=forwardHeld?1:axis('KeyW','KeyS')+(driving?axle.gas+dy:0)
    if(x||y||z)rate=1
    const speedup=sandTour&&ship.sand_overview()&&!(x||y||z)?windRate:rate
    const boost=!course&&(down.has('ShiftLeft')||down.has('ShiftRight'))
    ship.advance(Math.min(dt*speedup,rate===1?2:1),x,y,z,boost)
    if(!driving&&ship.rolling()){
      clearInput()
      tracking=first=false
      rate=1
      gpu.forget_view()
    }
    if(tracking&&!sirocco)ship.aim()
    if(!rollOnly&&memory.voices!==ship.voices()){
      memory.voices=ship.voices()
      persist()
      choir.chime(ship.nearest())
    }
    if(now-lastSound>70) {
      if(practice){
        const contact=1/(1+ship.clearance_in_radii()**2)
        choir.drive(ship.speed(1)*100,z,x,contact,ship.landing())
      }else{
        choir.listen(ship)
        choir.engines(ship.power(),ship.landing())
      }
      lastSound=now
    }
    telemetry()
    const draw=perf?.time()
    let submitted=false,phases=1
    if(!gpu.busy()){
      try{
        const passMs=interval?gpu.motion_ms():0
        if(detail)phases=samples(elapsed,!elapsed,passMs)
        else if(target===canvas&&!native)budget=flightBudget(motionPixels,passMs,ship,canvas,elapsed,!elapsed)
        const [aspect,height]=detail||native?displayView(canvas,target,gpu,phases):viewport()
        submitted=gpu.fly(ship,aspect,height,first,interval)
        if(meter&&submitted)meter(!elapsed,passMs,phases)
      }catch(e){$('flight').hidden=true;return gallery(e)}
    }
    perf?.frame(started,draw,target,ship,false,submitted,rayPixels(target,phases))
    if(course?.finished()){
      // Finish the reconstruction before resting on the far dunes.
      if(submitted)finalFrames++
      if(submitted&&finalFrames>=phases)return
    }else finalFrames=0
    wakeShip()
  }
  $('loading').hidden=true
  $('flight').hidden=false
  document.body.dataset.ready='flight'
  if(rollOnly){
    course=rollingControls(ship, clearInput, listen, paused=>{
      modal=paused?'pause':null
      if(practice&&paused)choir.drive(0,0,0,0,0)
      clearInput()
      stamp=0
      wakeShip()
    })
    wakeShip()
  }else link()
}
