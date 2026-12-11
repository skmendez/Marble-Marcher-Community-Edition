// A tempo-locked pentatonic ostinato with brighter harmonics at speed.
// The Web Audio clock keeps notes even when a frame is late.
let ctx, master, next = 0, beat = 0
export function enable(on) {
  try {
    if (!ctx && on) {
      ctx = new AudioContext()
      master = ctx.createGain()
      master.connect(ctx.destination)
    }
    if (!ctx) return
    if (on) ctx.resume()
    master.gain.setTargetAtTime(on ? .38 : 0, ctx.currentTime, .02)
  } catch { ctx = null }
}
function note(hz, duration, volume, end = hz, delay = 0, type = 'sine') {
  if (!ctx) return
  const t = ctx.currentTime + delay
  const osc = ctx.createOscillator(), gain = ctx.createGain()
  osc.type = type
  osc.frequency.setValueAtTime(hz, t)
  osc.frequency.exponentialRampToValueAtTime(end, t + duration)
  gain.gain.setValueAtTime(0, t)
  gain.gain.linearRampToValueAtTime(volume, t + .008)
  gain.gain.exponentialRampToValueAtTime(.0001, t + duration)
  osc.connect(gain).connect(master)
  osc.start(t)
  osc.stop(t + duration)
}
export function score(level, boost) {
  if (!ctx || ctx.state !== 'running') return
  const root = 110 * 2 ** (level / 12)
  if (next < ctx.currentTime) next = ctx.currentTime
  while (next < ctx.currentTime + .12) {
    const at = next - ctx.currentTime
    const base = [1, .75, .8333, .6667][(beat >> 3) % 4] * root
    const freq = base * [2,3,4,6,5,4,3,4][beat % 8]
    if (!(beat % 4)) {
      note(base, .94, .24, base, at, 'triangle')
      note(135, .23, .36, 36, at)
    }
    if (boost || !(beat % 2)) note(freq, .46, .10, freq, at)
    if (boost) note(freq * 2, .19, boost*.06, freq * 2, at)
    next += .158
    beat++
  }
}
export function sound(event, count = 0) {
  if (event & 1) note(250, .21, .22, 800)
  if (event & 2) note(590, .19, .2, 70, 0, 'triangle')
  if (event & 4) note(124, .19, .46, 44)
  if (event & 8) {
    const pitch = [660,740,880,990,1320][(count-1)%5]
    note(pitch, .62, .32)
    note(pitch*1.5, .47, .12, pitch*1.5, .07)
  }
  if (event & 16) [440,660,880].forEach((v,i)=>note(v,.5,.18,v,.07*i))
  if (event & 32) note(280, .6, .25, 55, 0, 'triangle')
  if (event & 128) [330,440,554,660,880,1320].forEach((v,i)=>note(v,1,.29,v,.093*i))
}
