import init, {Race, course_name, course_count, par, create_renderer} from './sunfold.js'
import {enable, score, sound} from './sound.js'

const $ = selector => document.querySelector(selector)
const canvas = $('#world')
const key = 'marble.sunfold.v1'
const coarse = matchMedia('(pointer:coarse)')
const labels = new Map()
const two = n => String(n).padStart(2, '0')
const seconds = t => t.toFixed(2) + ' s'
let gpu, run, course, records, muted, view = 'boot'
let lastDraw = 0, last = 0, clock = 0, menu = 1, ready = 0, noticeUntil = 0
let drag, jump, scale = 1, slow = 0, fast = 0
const keys = new Set()

function label(selector, value) {
  if (labels.get(selector) === value) return
  labels.set(selector, value)
  $(selector).textContent = value
}
function load() {
  let data
  try { data = JSON.parse(localStorage.getItem(key)) } catch {}
  records = Array.from({length:course_count()}, (_,i) => {
    const record = data?.courses?.[i]
    const trace = record?.trace
    return {best: Number.isFinite(record?.best) ? record.best : 0, marks:record?.marks & 7,
      trace: Array.isArray(trace) && trace.length<=7200 ? trace : []}
  })
  muted = data?.muted === true
  const next = records.findIndex(r=>!r.best)
  course = next < 0 ? 0 : next
  updateAudio()
}
function save() {
  try { localStorage.setItem(key, JSON.stringify({courses:records,muted})) } catch {}
}
function updateAudio() {
  $('#audio').classList.toggle('muted', muted)
  $('#audio').ariaLabel = muted ? 'Enable audio' : 'Mute'
}
function clearInput() {
  keys.clear()
  drag = null
  jump = false
}
function show(next) {
  clearInput()
  document.activeElement?.blur()
  view = next
  document.body.dataset.view = view
  for (const section of document.querySelectorAll('section,#boot')) section.hidden = section.id !== view
  $('#audio').hidden = view === 'boot'
}
function instructions() {
  const touch = coarse.matches || innerWidth <= 640
  const help = touch ? 'Drag to steer · Tap to jump · Tap again to dive' :
    '<span><kbd>A</kbd><kbd>D</kbd> Steer</span><span><kbd>Space</kbd> Jump / Dive</span><span><kbd>R</kbd> Restart</span>'
  for (const el of document.querySelectorAll('.instructions')) el.innerHTML = help
}
function home() {
  run?.free()
  run = new Race(course)
  const medals = records.reduce((sum,r)=>sum+[1,2,4].filter(bit=>r.marks&bit).length,0)
  label('#courseNumber', 'Course '+two(course+1))
  label('#courseName',course_name(course))
  label('#medals',medals+' / '+records.length*3)
  label('#play',records[course].best ? 'Race again' : 'Start run')
  show('home')
}
function browse() {
  const list = $('#levels')
  list.replaceChildren()
  records.forEach(({best,marks},i) => {
    const btn = document.createElement('button')
    btn.disabled = i>0 && !records[i-1].best
    const lights = [1,2,4].map(bit=>'<i class="'+(marks&bit?'lit':'')+'"></i>').join('')
    const right = btn.disabled ? 'Locked' : best ? seconds(best) : 'Play'
    btn.innerHTML = '<b>'+two(i+1)+'</b>'+course_name(i)+'<small>'+right+'</small><span class="marks">'+lights+'</span>'
    btn.onclick = () => {course=i; start()}
    list.append(btn)
  })
  show('map')
}
function start() {
  enable(!muted)
  run.free()
  run = new Race(course)
  run.race_against(new Int16Array(records[course].trace))
  ready = .88
  last = performance.now()
  label('#where',two(course+1)+' · '+course_name(course))
  show('running')
  notice(course_name(course), ready)
  updateHUD()
  sound(16)
}
function pause() {
  if (view !== 'running') return
  label('#paused h2',course_name(course))
  show('paused')
}
function resume() {
  last = performance.now()
  ready = .5
  show('running')
}
function finish() {
  const time = run.seconds(), record = records[course], marks = run.marks()
  const best = !record.best || time<record.best
  if (best) {
    record.best = time
    record.trace = Array.from(run.trace())
  }
  record.marks |= marks
  save()
  const final = course === records.length-1
  label('#results .eyebrow',final ? 'Sunfold complete' : course_name(course)+' · Complete')
  label('#results h2',seconds(time))
  label('#record',best ? 'New personal best' : 'Best  '+seconds(record.best))
  const rows = [
    ['Finish',run.falls() === 1 ? '1 fall' : run.falls()+' falls'],
    ['All shards',run.collected()+' / '+run.total()],
    ['Beat par',seconds(par(course))],
  ]
  $('#score').innerHTML = rows.map(([name,value],i)=>
    '<div class="row '+(marks&(1<<i)?'lit':'')+'">'+name+'<strong>'+value+'</strong></div>').join('')
  label('#next', final ? 'All courses' : 'Next course')
  show('results')
}
function notice(text, duration) {
  label('#notice',text)
  noticeUntil = clock+duration
}
function updateHUD() {
  const t = run.seconds()
  label('#time',t.toFixed(2))
  label('#count',run.collected()+' / '+run.total())
  label('#speed b',run.speed().toFixed(1))
  $('#bar i').style.transform='scaleX('+run.progress()+')'
  const diving = run.airborne()
  $('#jump').classList.toggle('dive', diving)
  label('#jump span', diving ? 'Dive' : 'Jump')
  if (clock>=noticeUntil) label('#notice','')
  const tips = [
    'Steer through gold shards to boost',
    'Jump at the orange arrows',
    'Hug the outer edge or jump the holes',
    'Dive onto the track for a burst',
    'Take the outside line',
    'Chain your landings'
  ]
  let tip = t<3.6 ? (records[course].trace.length ? 'Beat your cyan ghost' : tips[course]) : ''
  if (course===0 && run.progress()>.48 && run.progress()<.67) tip='Pick a side at the fork'
  if (course===1 && t>=4 && t<6.9) tip='Jump again in the air to dive'
  if (run.takeoff()) tip='Jump now'
  $('#tip').classList.toggle('urgent',run.takeoff())
  label('#tip',tip)
}
function race(dt) {
  if (ready>0) {
    ready = Math.max(0,ready-dt)
    if (!ready) notice('Go',.44)
    return
  }
  const left = keys.has('KeyA') || keys.has('ArrowLeft')
  const right = keys.has('KeyD') || keys.has('ArrowRight')
  const steer = drag ? (drag.target-run.x())*1.85 : Number(right)-Number(left)
  const events = run.advance(dt,steer,jump)
  jump = false
  score(course,run.boost())
  if (events) sound(events,run.collected())
  if (events & 8) notice('Shard  +  Boost', .52)
  if (events & 16) notice('Checkpoint', .72)
  if (events & 32) notice('Back to gate', .75)
  if (events & 64) { clearInput(); ready=.55 }
  updateHUD()
  if (events & 128) finish()
}

function bind() {
  $('#play').onclick = start
  $('#browse').onclick = browse
  $('#pause').onclick = pause
  $('#resume').onclick = resume
  $('#next').onclick = () => {if (course+1===records.length) browse(); else {course++;start()}}
  for (const btn of document.querySelectorAll('.back')) btn.onclick=home
  for (const btn of document.querySelectorAll('.restart')) btn.onclick=start
  $('#audio').onclick = () => { muted=!muted; updateAudio(); enable(!muted); save(); if (!muted) sound(16) }
  $('#jump').onpointerdown = e => { e.preventDefault(); jump=true }
  $('#jump').onclick = e => { if (!e.detail) jump=true }
  canvas.onpointerdown = e => {
    if (view!=='running') return
    if (drag) {jump=true;return}
    canvas.setPointerCapture(e.pointerId)
    drag = {id:e.pointerId,x:e.clientX,origin:run.x(),target:run.x(),moved:false,down:e.timeStamp}
  }
  canvas.onpointermove = e => {
    if (drag?.id!==e.pointerId) return
    const dx=e.clientX-drag.x
    if (Math.abs(dx)>5) drag.moved=true
    drag.target = drag.origin+dx/Math.min(56,innerWidth/10)
  }
  canvas.onpointerup = e => {
    if (drag?.id!==e.pointerId) return
    if (!drag.moved && e.timeStamp-drag.down<220) jump=true
    drag=null
  }
  canvas.onlostpointercapture = e => { if (drag?.id===e.pointerId) drag=null }
  window.addEventListener('keydown',e=>{
    if (e.repeat || e.altKey || e.ctrlKey || e.metaKey) return
    if (e.code==='Escape') {
      if (view==='paused') resume()
      else if (view==='map') home()
      else pause()
      return
    }
    if (e.code==='KeyR' && ['running','paused','results'].includes(view)) {start();return}
    if (view==='running') {
      if (['Space','ArrowUp','KeyW'].includes(e.code)) {e.preventDefault(); jump=true}
      keys.add(e.code)
    } else if (['Enter','Space'].includes(e.code) && e.target===document.body) {
      e.preventDefault()
      if (view==='home') start()
      else if (view==='paused') resume()
      else if (view==='results') $('#next').click()
    }
  })
  window.addEventListener('keyup',e=>keys.delete(e.code))
  window.addEventListener('blur',pause)
  document.addEventListener('visibilitychange',()=>{ if (document.hidden) pause() })
  window.addEventListener('resize',resize)
}

// Keep type and touch targets at CSS resolution even when the 3D view
// steps down. Hysteresis avoids repeatedly allocating depth textures.
function resize() {
  const px = scale*Math.min(devicePixelRatio,2,Math.sqrt(1500000/(innerWidth*innerHeight)))
  const w=Math.max(1,Math.round(innerWidth*px)), h=Math.max(1,Math.round(innerHeight*px))
  if (canvas.width!==w || canvas.height!==h) {
    canvas.width=w
    canvas.height=h
    gpu?.resize(w,h)
    lastDraw = 0
  }
  instructions()
}
function adapt(dt) {
  slow = dt>.024 ? slow+1 : Math.max(0,slow-2)
  fast = dt<.018 ? fast+1 : Math.max(0,fast-3)
  if ((slow>=26 && scale>.6) || (fast>=180 && scale<1)) {
    scale = Math.min(1,Math.max(.55,scale+(slow>=26?-.15:.075)))
    slow=fast=0
    resize()
  }
}
function frame(now) {
  const dt = Math.max(0, Math.min(.25,(now-last)*.001))
  last = now
  if (view!=='paused') clock+=dt
  const title = view==='home' || view==='map'
  const move = dt*2.15
  menu = Math.max(0,Math.min(1,menu+(title?move:-move)))
  if (view==='running') race(dt)
  // Static pause screen. Let slower ambient movement tick at 30 Hz.
  const playing = view==='running'
  if (playing || !lastDraw || (view!=='paused' && now-lastDraw>=32)) {
    if (gpu.draw(run,clock,menu*menu*(3-2*menu))) {
      if (playing && lastDraw) adapt((now-lastDraw)*.001)
      lastDraw = now
    }
  }
  requestAnimationFrame(tick)
}
function tick(now) {
  try { frame(now) } catch (e) { fail(e) }
}
function fail(error) {
  console.error(error)
  show('boot')
  const boot = $('#boot')
  boot.textContent = String(error)
  const video = document.createElement('video')
  video.controls = true
  video.playsInline = true
  video.preload = 'none'
  video.poster = 'jump.png'
  video.src = 'cloudbreak.mp4'
  video.setAttribute('aria-label','Watch a run through Cloudbreak')
  boot.append(video)
}
async function boot() {
  if (!isSecureContext) throw 'Open Sunfold over HTTPS to enable WebGPU.'
  if (!navigator.gpu) throw 'Sunfold needs a WebGPU browser. Try a current version of Chrome or Safari.'
  resize()
  await init()
  load()
  run = new Race(course)
  gpu = await create_renderer(canvas,run)
  resize()
  bind()
  home()
  last=performance.now()
  requestAnimationFrame(tick)
}
boot().catch(fail)
