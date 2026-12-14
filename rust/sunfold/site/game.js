import init, {Explorer, Flight} from './sunfold.js'
import {makeRenderer,viewportFor,displayView,rayPixels} from './renderer.js'
import {Choir} from './sound.js'
import {performanceLog,motionBudget,flightBudget,sampleBudget} from './performance.js'

const $ = id => document.getElementById(id)
const places = ['The Choir', 'Bloom Sea', 'Blue Lace', 'Amber Vault']
const photos = ['choir.jpg', 'bloom.jpg', 'glacier.jpg', 'amber.jpg']
const search = new URLSearchParams(location.search)
const practice = search.has('drive')
const crossing = !practice && search.has('crossing')
const rollOnly = crossing || practice
const solarTour = !rollOnly && search.has('sun')
const sandTour = !rollOnly && !solarTour && search.has('sand')
const sirocco = !rollOnly && !solarTour && !sandTour && search.has('sirocco')
const localTour = solarTour || sandTour || sirocco
const world = Number(search.get('voyage'))
const voyage = !rollOnly && !localTour && search.has('voyage') ? (Number.isInteger(world) && world>=1 && world<=12 ? world : 2) : 0
const systemIndex = Math.floor((voyage-1)/4)
const relief = !rollOnly && !localTour && !voyage && search.has('relief')
const planetoids = sirocco || sandTour || voyage>0 || relief || (!rollOnly && !solarTour && search.has('planetoids'))
const canvas = $('world')
const choir = new Choir()
const perf = performanceLog('__SUNFOLD_BUILD__')
let target = canvas
const homeSun = -1.86
const clamp = (x, a, b) => Math.min(b, Math.max(a, x))
const down = new Set()
const fingers = new Map()
const stick = {x:0, y:0, id:null}
const savedKey = sirocco ? 'sunfold.sirocco1' : sandTour ? 'sunfold.sand1' : voyage ? 'sunfold.voyage1.'+systemIndex : relief ? 'sunfold.relief1' : planetoids ? 'sunfold.planetoids1' : 'sunfold.atlas1'
let me, gpu, sun = homeSun, memory = {pins:[], voices:0}
let panel, quiet = false, seek = null, breath = null, pulse = 0, resonance = 0
let notice, dirty = true, settled = false, lastChange = 0, lastFrame = 0
const motionPixels = motionBudget()
let budget = 330000, scheduled = false

function warn(message) {
  clearTimeout(notice)
  $('error').textContent = message
  $('error').hidden = false
  notice = setTimeout(() => $('error').hidden = true, 2500)
}
function acknowledge(button) {
  const icon = button.querySelector('use')
  const original = icon.getAttribute('href')
  if (original === '#tick') return
  icon.setAttribute('href','#tick')
  button.classList.add('ack')
  setTimeout(() => {
    icon.setAttribute('href', original)
    button.classList.remove('ack')
  }, 950)
}
function tools(open) {
  $('tools').hidden = !open
  $('open').setAttribute('aria-expanded', String(open))
  $('open').querySelector('use').setAttribute('href', open ? '#close' : '#rose')
}
function persist() {
  try {
    localStorage.setItem(savedKey, JSON.stringify(memory))
  } catch {
    warn('Storage unavailable')
  }
}
function valid(view) {
  return Array.isArray(view) && (view.length === 12 || view.length === 28) && view.every(Number.isFinite)
}
function load() {
  try {
    const data = JSON.parse(localStorage.getItem(savedKey))
    if (Array.isArray(data?.pins)) {
      memory.pins = data.pins.filter(pin => pin && valid(pin.view) && places[pin.place])
      me.restore_voices(data.voices)
      memory.voices = me.voices() | (data.voices & 16)
    }
  } catch { /* Private browsing can disable storage. */ }
}
// Request a fresh texture only when pinning. Take its thumbnail before the
// browser presents the canvas. The numeric pose alone is enough for replay.
function thumbnail() {
  try {
    if (canvas === target && !render(true)) return
    const tile = document.createElement('canvas')
    tile.width = 160
    tile.height = 120
    const ctx = tile.getContext('2d')
    const fit = Math.max(tile.width/canvas.width, tile.height/canvas.height)
    const w = canvas.width*fit, h = canvas.height*fit
    ctx.drawImage(canvas,(tile.width-w)/2,(tile.height-h)/2,w,h)
    if (!ctx.getImageData(80,60,1,1).data[3]) return
    return tile.toDataURL('image/jpeg',.78)
  } catch { return }
}
function pin() {
  const view = [...me.pose(), sun]
  memory.pins.unshift({place:me.nearest(), view, photo:thumbnail()})
  acknowledge($('pinView'))
  persist()
}
function restore(view) {
  if (!valid(view) || !me.restore(new Float32Array(view.slice(0,-1)))) {
    warn('View unavailable')
    return
  }
  sun = clamp(view.at(-1), -Math.PI, Math.PI)
  arrive()
}
function openLink() {
  const encoded = new URLSearchParams(location.hash.slice(1)).get('view')
  if (encoded) restore(encoded.split(',').map(Number))
}
function iconButton(name, icon, action) {
  const button = document.createElement('button')
  button.title = name
  button.setAttribute('aria-label', name)
  button.innerHTML = '<svg viewBox="0 0 24 24"><use href="#'+icon+'"/></svg>'
  button.onclick = action
  return button
}
function atlas() {
  $('islands').replaceChildren()
  for (const i of [1,0,2,3]) {
    const b = document.createElement('button')
    b.id = 'land'+i
    b.innerHTML = '<img alt="" src="'+photos[i]+'"><span>'+places[i]+'</span>'
    if (memory.voices & (1<<i)) b.innerHTML += '<b aria-label="Awake">✦</b>'
    b.onclick = () => {
      me.visit(i)
      sun = homeSun
      arrive()
    }
    $('islands').append(b)
  }
  $('pins').replaceChildren()
  memory.pins.forEach(({place,view,photo}, i) => {
    const row = document.createElement('div')
    row.className = 'saved'
    const jump = document.createElement('button')
    jump.textContent = places[place]
    if (typeof photo === 'string' && photo.startsWith('data:image/jpeg;base64,')) {
      const tile = new Image()
      tile.alt = ''
      tile.src = photo
      jump.prepend(tile)
    }
    jump.onclick = () => restore(view)
    const share = iconButton('Copy link', 'share', async () => {
      const link = location.href.split('#')[0]+'#view='+view.join(',')
      try {
        await navigator.clipboard.writeText(link)
        acknowledge(share)
      } catch {
        prompt('Link', link)
      }
    })
    const remove = iconButton('Unpin', 'close', () => {
      memory.pins.splice(i,1)
      persist()
      atlas()
    })
    row.append(jump, share, remove)
    $('pins').append(row)
  })
}
function stopBreath() {
  breath = null
  pressed('breathe', false)
}
function arrive() {
  stopBreath()
  seek = null
  pulse = resonance = 0
  setPanel(null)
  change()
}
function resetPad() {
  Object.assign(stick, {x:0,y:0,id:null})
  $('stick').firstElementChild.style.transform = ''
}
function release() {
  down.clear()
  fingers.clear()
  resetPad()
  me.halt()
}
function setPanel(name) {
  perf?.pause()
  release()
  tools(false)
  panel = name
  for (const id of ['studio','manual','chart']) $(id).hidden = name !== id
  $('shade').hidden = !name
  $('hud').hidden = !!name || quiet
  if (name === 'chart') atlas()
  if (name === 'studio') {
    $('cut').value = me.excavation()
    $('fold').value = me.tuning()
    $('sun').value = sun
    $('radius').value = me.scale()
    $('scale').textContent = scaleLabel(me.scale())
  }
  if (name) $('dismiss').focus({preventScroll:true})
  else document.activeElement?.blur()
  if (breath || seek) wake()
}
function pressed(id, state) {
  const button = $(id)
  if (button.getAttribute('aria-pressed') !== String(state)) button.setAttribute('aria-pressed',String(state))
}
function scaleLabel(log) {
  return (2**log).toLocaleString('en-US', {maximumSignificantDigits:2})+'×'
}
function instruments() {
  if (panel === 'studio') $('scale').textContent = scaleLabel(me.scale())
  pressed('phase', me.phased())
  pressed('seek', seek !== null)
}
function quietView() {
  quiet = !quiet
  setPanel(null)
  change()
}
function phase() {
  me.toggle_phase()
  change()
}
function compass() {
  if (seek === null) {
    resonance = 0
    me.centre()
    seek = 'centre'
  } else seek = null
  change()
}
function pick(x,y) {
  if (quiet) return quietView()
  if (seek !== null) seek = null
  else if (me.pick(x/innerWidth*2-1, 1-y/innerHeight*2, innerWidth/innerHeight)) {
    seek = 'surface'
    resonance = 1
    choir.touch(me.picked_island(), me.range())
  }
  change()
}
function look(x,y) {
  if (seek !== null) me.orbit(-x,-y,0)
  else me.look(x,y)
  change()
}
function zoom(delta) {
  if (seek !== null) {
    me.orbit(0,0,delta)
    change()
  } else resize(delta)
}
function resize(delta) {
  me.resize(delta)
  change()
}
function audio() {
  try {
    const enabled = choir.toggle()
    pressed('audio', enabled)
    $('audio').querySelector('use').setAttribute('href', enabled ? '#speaker' : '#muted')
    choir.listen(me)
  } catch {
    warn('Sound unavailable')
  }
}
function slide(id, fn) {
  $(id).oninput = e => {
    fn(e.target.valueAsNumber)
    change()
  }
}
function bindUI() {
  $('open').onclick = () => tools($('tools').hidden)
  $('atlas').onclick = () => setPanel('chart')
  $('help').onclick = () => setPanel('manual')
  $('tune').onclick = () => setPanel('studio')
  $('dismiss').onclick = () => setPanel(null)
  $('shade').onclick = e => { if (e.target === $('shade')) setPanel(null) }
  $('pinView').onclick = pin
  $('audio').onclick = audio
  $('hide').onclick = quietView
  $('phase').onclick = phase
  $('seek').onclick = compass
  slide('fold', v => { stopBreath(); me.tune(v) })
  slide('cut', v => me.carve(v))
  slide('sun', v => { sun = v })
  slide('radius', v => me.resize(v - me.scale()))
  $('breathe').onclick = () => {
    if (breath) stopBreath()
    else {
      breath = {island:me.nearest(), angle:Math.asin(me.tuning())}
      pressed('breathe', true)
    }
    change()
  }
  $('reset').onclick = () => {
    stopBreath()
    sun = homeSun
    me.tune(0)
    me.carve(0)
    me.resize(-me.scale())
    setPanel('studio')
    change()
  }
}

function span() {
  const [a,b] = fingers.values()
  return Math.max(12, Math.hypot(a.x-b.x, a.y-b.y))
}
function bindFlight() {
  const pad = $('stick')
  function steer(e) {
    if (stick.id !== e.pointerId) return
    const box = pad.getBoundingClientRect()
    const r = box.width / 2
    const x = e.clientX - box.left - r, y = e.clientY - box.top - r
    const norm = Math.max(r*.68, Math.hypot(x,y))
    stick.x = x / norm
    stick.y = y / norm
    pad.firstElementChild.style.transform = 'translate('+stick.x*r*.57+'px,'+stick.y*r*.57+'px)'
    wake()
  }
  pad.onpointerdown = e => {
    if (stick.id !== null) return
    pad.setPointerCapture(e.pointerId)
    stick.id = e.pointerId
    tools(false)
    steer(e)
  }
  pad.onpointermove = steer
  pad.onlostpointercapture = e => { if (stick.id === e.pointerId) resetPad() }
  canvas.onpointerdown = e => {
    if (panel) return
    const canPick = $('tools').hidden
    tools(false)
    canvas.setPointerCapture(e.pointerId)
    for (const f of fingers.values()) f.tap = false
    fingers.set(e.pointerId, {x:e.clientX, y:e.clientY, tap:canPick && !fingers.size, drag:0})
  }
  canvas.onpointermove = e => {
    const f = fingers.get(e.pointerId)
    if (!f) return
    const zooming = fingers.size === 2
    const before = zooming ? span() : 1
    const x = e.clientX - f.x, y = e.clientY - f.y
    f.x += x
    f.y += y
    f.drag += Math.hypot(x,y)
    if (zooming) return zoom(-Math.log2(span()/before)*2.5)
    if (fingers.size === 1 && f.drag > 2) {
      const gain = Math.PI / Math.max(420, Math.min(900, innerWidth))
      look(x*gain, -y*gain)
    }
  }
  canvas.onpointerup = e => {
    const f = fingers.get(e.pointerId)
    if (f?.tap && f.drag < 4) pick(f.x,f.y)
  }
  canvas.onlostpointercapture = e => fingers.delete(e.pointerId)
  canvas.onwheel = e => {
    e.preventDefault()
    zoom(-clamp(e.deltaY * (e.deltaMode ? .05 : .004), -.6,.6))
  }
  const commands = {Space:phase, KeyP:pin, KeyT:$('tune').onclick, KeyM:$('atlas').onclick,
    KeyF:audio, Slash:$('help').onclick, KeyC:compass, KeyH:quietView,
    Minus:()=>resize(-.5), Equal:()=>resize(.5)}
  const flying = ['KeyW','KeyS','KeyA','KeyD','KeyE','KeyQ','ArrowUp','ArrowDown',
    'ArrowLeft','ArrowRight','ShiftLeft','ShiftRight']
  window.onkeydown = e => {
    if (e.altKey || e.ctrlKey || e.metaKey) return
    const code = e.code
    if (code === 'Escape') {
      if (!$('tools').hidden) tools(false)
      else if (panel) setPanel(null)
      else if (quiet) quietView()
      else { seek = null; stopBreath(); release(); change() }
      return
    }
    if (panel) {
      if (!e.repeat && ({studio:'KeyT',chart:'KeyM',manual:'Slash'})[panel] === code) setPanel(null)
      return
    }
    if (code in commands) {
      e.preventDefault()
      if (!e.repeat) commands[code]()
    } else if (flying.includes(code)) {
      e.preventDefault()
      tools(false)
      down.add(code)
      wake()
    }
  }
  window.onkeyup = e => down.delete(e.code)
  window.onblur = release
  window.onresize = change
  window.onhashchange = openLink
  document.onvisibilitychange = () => {
    release()
    choir.focus(!document.hidden)
    if (!document.hidden) change()
  }
}
function wake() {
  if (scheduled || document.hidden) return
  scheduled = true
  requestAnimationFrame(frame)
}
function change() {
  dirty = true
  wake()
}
function axis(positive, negative) {
  return Number(down.has(positive)) - Number(down.has(negative))
}
function fly(dt) {
  const turn = axis('ArrowRight','ArrowLeft'), tilt = axis('ArrowUp','ArrowDown')
  if (turn || tilt) look(turn*dt*1.72,tilt*dt*1.48)
  if (seek === 'centre' && me.range()<.72) {
    seek = null
    release()
    dirty = true
  }
  if (seek && me.face(1-Math.exp(-7*dt))) dirty = true
  const moving = me.advance(dt, axis('KeyD','KeyA')+stick.x, axis('KeyE','KeyQ'),
    axis('KeyW','KeyS')-stick.y, down.has('ShiftLeft') || down.has('ShiftRight'))
  if ((memory.voices & 15) !== me.voices()) {
    const i = me.nearest()
    memory.voices = me.voices() | (memory.voices & 16)
    choir.chime(i)
    pulse = 1
    persist()
  }
  if (moving) {
    // Let travel leave a picked detail behind. Centre guidance stays
    // engaged so the player can fly into a chamber by feel.
    if (seek === 'surface') seek = null
    dirty = true
  }
  return moving || down.size || stick.id !== null
}
function sculpt(dt) {
  if (breath && breath.island !== me.nearest()) stopBreath()
  if (breath && (!panel || panel === 'studio')) {
    breath.angle += dt * .16
    me.tune(Math.sin(breath.angle))
    if (panel) $('fold').value = me.tuning()
    dirty = true
  }
}
function adapt(ms) {
  budget = motionPixels(ms,settled)
}
function viewport(detail) {
  return viewportFor(canvas,target,gpu,budget,detail)
}
function render(detail) {
  const [aspect,height]=viewport(detail)
  return gpu.draw(me,aspect,height,quiet,sun,pulse,resonance)
}
function frame(now) {
  scheduled = false
  if (document.hidden) return
  const started=perf?.time()
  const ms = lastFrame ? now-lastFrame : 16
  lastFrame = now
  const dt = clamp(ms/1000,.001,.16)
  const flying = !panel && fly(dt)
  sculpt(dt)
  if (resonance > 0) {
    resonance = Math.max(0,resonance-dt*.72)
    dirty = true
  }
  if (pulse > 0) {
    pulse = Math.max(0,pulse-dt*1.25)
    dirty = true
  }
  if (dirty) {
    if (target === canvas) adapt(ms)
    instruments()
    choir.listen(me)
    lastChange = now
    settled = false
  }
  const refine = !settled && now-lastChange >= 220
  if ((dirty || refine) && !gpu.busy()) {
    try {
      const draw=perf?.time()
      dirty = !render(refine)
      settled = refine && !dirty
      perf?.frame(started,draw,target,me,refine,!dirty)
    } catch (e) {
      return gallery(e)
    }
  } else if (dirty || refine) perf?.skip()
  if (flying || !settled) wake()
  else {lastFrame = 0; perf?.pause()}
}

function gallery(error) {
  perf?.flush(!navigator.gpu?'unavailable':gpu?'render_failed':'init_failed')
  if (error) console.warn('WebGPU unavailable', error)
  $('loading').hidden = $('hud').hidden = $('shade').hidden = true
  $('gallery').hidden = false
  $('film').poster = photos[1]
  $('film').src = 'studies.mp4'
  $('reason').textContent = isSecureContext ? 'WebGPU unavailable' : 'HTTPS required for WebGPU'
  for (const i of [1,0,2,3]) {
    const a = document.createElement('a')
    a.href = photos[i]
    a.innerHTML = '<img alt="'+places[i]+'" src="'+a.href+'">'
    $('photos').append(a)
  }
}
async function start() {
  if (!isSecureContext || !navigator.gpu) return gallery()
  await init()
  me = new Explorer()
  me.visit(1)
  if (!rollOnly) load()
  const survey = !rollOnly && (search.has('atlas') || location.hash.startsWith('#view='))
  if (practice) {
    document.title = 'Drive · Sirocco'
    me.use_drive()
  } else if (crossing) {
    document.title = 'The Crossing · Sirocco'
    me.use_crossing()
  } else if (planetoids && !survey) {
    document.title = voyage ? 'Voyage · Sunfold' : relief ? 'Fractal surfaces · Sunfold' : 'Planetoids · Sunfold'
    if(sirocco)me.use_sirocco()
    else if(sandTour)me.use_sand()
    else if(voyage)me.use_voyage(systemIndex)
    else if(relief)me.use_relief()
    else me.use_planetoids()
  }
  const renderer = await makeRenderer(canvas,me,survey,!survey)
  target = renderer.target
  gpu = renderer.gpu
  if(target!==canvas)budget=100000
  perf?.renderer(target,target!==canvas)
  if (!survey) {
    const params=new URLSearchParams(location.search)
    const native=params.has('native')
    let detail=!native&&(target===canvas || params.has('reconstruct'))&&!params.has('classic')
    if(detail){
      try{await gpu.enable_detail(me)}
      catch(e){detail=false;console.warn('Reconstruction unavailable',e)}
    }
    startFlight(detail,native)
    return
  }
  $('toFlight').onclick = () => location.assign('/')
  bindUI()
  bindFlight()
  $('hud').hidden = false
  openLink()
  $('loading').hidden = true
  document.body.dataset.ready = 'true'
  change()
}
start().catch(gallery)
