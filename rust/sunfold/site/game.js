import init, {Explorer, create_renderer} from './sunfold.js'
import {Choir} from './sound.js'

const $ = id => document.getElementById(id)
const places = ['The Choir', 'Bloom Sea', 'Blue Lace', 'Amber Vault']
const notes = [
  'Fly down the bore, then look back through the rings.',
  'Look for small crowns growing under larger ones.',
  'Move the fold angle just a little to twist the fluting.',
  'Carve into the wall and see how the cells repeat.'
]
const photos = ['choir.jpg', 'bloom.jpg', 'glacier.jpg', 'amber.jpg']
const canvas = $('world')
const choir = new Choir()
let target = canvas
const homeSun = -1.86
const clamp = (x, a, b) => Math.min(b, Math.max(a, x))
const down = new Set()
const fingers = new Map()
const stick = {x:0, y:0, id:null}
const touch = matchMedia('(pointer:coarse)').matches
const savedKey = 'sunfold.atlas1'
let me, gpu, sun = homeSun, memory = {pins:[], voices:0}
let panel, quiet = false, seek = null, breath = null, pulse = 0
let notice, dirty = true, settled = false, lastChange = 0, lastFrame = 0
let budget = 330000, samples = 0, elapsed = 0, scheduled = false

function toast(text) {
  clearTimeout(notice)
  $('toast').textContent = text
  $('toast').classList.add('open')
  notice = setTimeout(() => $('toast').classList.remove('open'), 2500)
}
function persist() {
  try {
    localStorage.setItem(savedKey, JSON.stringify(memory))
  } catch {
    toast('No storage. Saved for this visit only.')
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
      memory.voices = me.voices()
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
  toast('Pinned in your atlas')
  persist()
}
function restore(view) {
  if (!valid(view) || !me.restore(new Float32Array(view.slice(0,-1)))) {
    toast('This viewpoint is unavailable')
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
  button.innerHTML = '<svg><use href="#'+icon+'"/></svg>'
  button.onclick = action
  return button
}
function atlas() {
  const count = places.filter((_,i) => memory.voices & (1<<i)).length
  $('voices').textContent = count + ' of 4 voices'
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
    const entry = document.createElement('div')
    const note = document.createElement('p')
    note.textContent = notes[i]
    entry.append(b,note)
    $('islands').append(entry)
  }
  $('pins').replaceChildren()
  if (!memory.pins.length) $('pins').textContent = 'Pin a view to keep the light, folds and position.'
  memory.pins.forEach(({place,view,photo}, i) => {
    const row = document.createElement('div')
    row.className = 'saved'
    const jump = document.createElement('button')
    jump.textContent = places[place]+'  ·  '+(memory.pins.length-i).toString().padStart(2,'0')+'  /  '+scaleLabel(view[5])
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
        toast('View link copied')
      } catch {
        prompt('Copy this link to share your view', link)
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
  pulse = 0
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
  release()
  panel = name
  for (const id of ['studio','manual','chart']) $(id).hidden = name !== id
  $('shade').hidden = !name
  $('hud').hidden = !!name || quiet
  $('hint').hidden = true
  if (name === 'chart') atlas()
  if (name === 'studio') {
    $('subject').textContent = places[me.nearest()]
    $('cut').value = me.excavation()
    $('fold').value = me.tuning()
    $('sun').value = sun
    $('radius').value = me.scale()
  }
  if (name) $('dismiss').focus({preventScroll:true})
  else document.activeElement?.blur()
  if (breath || seek) wake()
}
function pressed(id, state) {
  $(id).setAttribute('aria-pressed', String(state))
}
function scaleLabel(log) {
  return (2**log).toLocaleString('en-US', {maximumSignificantDigits:2})+'×'
}
function instruments() {
  $('place').textContent = places[me.nearest()]
  $('scale').textContent = scaleLabel(me.scale())
  pressed('phase', me.phased())
  pressed('seek', seek !== null)
  $('guide').hidden = seek === null
  if (seek !== null) {
    const status = seek === 'surface' ? 'Tap to release' : 'Centre '+me.range().toFixed(2)+' m'
    $('guide').textContent = 'Drag to orbit   ·   '+status
  }
}
function quietView() {
  quiet = !quiet
  setPanel(null)
  change()
  $('toast').classList.remove('open')
  if (quiet) toast('Tap or press H to return')
}
function phase() {
  const before = me.phased()
  const after = me.toggle_phase()
  $('hint').hidden = true
  if (!quiet && after) toast(before ? 'Fly clear of the rock to close Phase' : 'You can fly through the rock now')
  change()
}
function compass() {
  $('hint').hidden = true
  if (seek === null) {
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
    toast('Sound is unavailable in this browser')
  }
}
function slide(id, fn) {
  $(id).oninput = e => {
    fn(e.target.valueAsNumber)
    change()
  }
}
function bindUI() {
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
  $('smaller').onclick = () => resize(-1)
  $('larger').onclick = () => resize(1)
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
    $('hint').hidden = true
    steer(e)
  }
  pad.onpointermove = steer
  pad.onlostpointercapture = e => { if (stick.id === e.pointerId) resetPad() }
  canvas.onpointerdown = e => {
    if (panel) return
    canvas.setPointerCapture(e.pointerId)
    $('hint').hidden = true
    for (const f of fingers.values()) f.tap = false
    fingers.set(e.pointerId, {x:e.clientX, y:e.clientY, tap:!fingers.size, drag:0})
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
    $('hint').hidden = true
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
      if (panel) setPanel(null)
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
      down.add(code)
      $('hint').hidden = true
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
  if (memory.voices !== me.voices()) {
    const i = me.nearest()
    memory.voices = me.voices()
    choir.chime(i)
    pulse = 1
    if (!quiet) toast(places[i]+'  ·  '+['D','A','F♯','B'][i])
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
// During sustained motion, adjust the pixel budget from batches of frame
// intervals. Exclude the first frame after a resize or a full-quality still.
function adapt(ms) {
  if (settled || ms > 300) {
    samples = elapsed = 0
    return
  }
  samples++
  if (samples > 1) elapsed += ms
  if (samples < 10) return
  const avg = elapsed / (samples-1)
  samples = elapsed = 0
  if (avg > 26) budget = Math.max(85000, Math.round(budget * .70))
  if (avg < 18.5) budget = Math.min(810000, Math.round(budget * 1.18))
}
function render(detail) {
  const w = canvas.clientWidth || 1, h = canvas.clientHeight || 1
  const maxPixels = detail ? (target === canvas ? 2150000 : 560000) : budget
  const ratio = Math.min(4096/Math.max(w,h), Math.sqrt(maxPixels/(w*h)),
                         detail ? Math.max(devicePixelRatio,1.3) : devicePixelRatio)
  const width = Math.max(1, Math.round(w * ratio)), height = Math.max(1, Math.round(h * ratio))
  if (width !== target.width || height !== target.height) {
    target.width = width
    target.height = height
    gpu.resize(width,height)
  }
  return gpu.draw(me,detail,quiet,sun,pulse)
}
function frame(now) {
  scheduled = false
  if (document.hidden) return
  const ms = lastFrame ? now-lastFrame : 16
  lastFrame = now
  const dt = clamp(ms/1000,.001,.16)
  const flying = !panel && fly(dt)
  sculpt(dt)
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
      dirty = !render(refine)
      settled = refine && !dirty
    } catch (e) {
      return gallery(e)
    }
  }
  if (flying || !settled) wake()
  else lastFrame = 0
}

function gallery(error) {
  if (error) console.warn('WebGPU unavailable', error)
  $('loading').hidden = $('hud').hidden = $('shade').hidden = true
  $('gallery').hidden = false
  $('film').poster = photos[1]
  $('film').src = 'studies.mp4'
  $('reason').textContent = isSecureContext ?
    'This browser could not start WebGPU. Open in a WebGPU browser to fly through these islands.' :
    'Open over HTTPS in a WebGPU browser to fly. These four views were captured in the game.'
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
  load()
  // SwiftShader can lack the browser's shared swapchain. Let Rust
  // present the same WGSL frame through a staging buffer in that case.
  const info = (await navigator.gpu.requestAdapter())?.info
  if (info?.isFallbackAdapter || info?.architecture === 'swiftshader') {
    target = document.createElement('canvas')
    budget = 100000
  }
  gpu = await create_renderer(target, me, target === canvas ? undefined : canvas.getContext('2d'))
  bindUI()
  bindFlight()
  $('hud').hidden = false
  $('hint').textContent = touch ? 'Pad to fly  ·  Drag to look  ·  Tap a fold to orbit' :
    'WASD to fly  ·  Drag to look  ·  Click a fold to orbit'
  openLink()
  $('loading').hidden = true
  document.body.dataset.ready = 'true'
  change()
}
start().catch(gallery)
