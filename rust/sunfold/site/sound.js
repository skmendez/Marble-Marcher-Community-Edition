// One slowly beating pair per island, in just intonation around D.
// The nearest unawakened note can already be heard through the rock.
const notes = [146.83, 220.25, 367.08, 489.43, 293.66]

export class Choir {
  enabled = false

  start() {
    this.ctx = new AudioContext()
    const ctx = this.ctx
    this.mix = ctx.createGain()
    this.mix.gain.value = 0
    this.mix.connect(ctx.destination)
    // Let high partials come forward as the space between stone and
    // marble closes. The envelope moves with the player's scale.
    this.bridge = ctx.createGain()
    this.bridge.gain.value = 0
    this.bridge.connect(this.mix)
    const overtone = ctx.createOscillator()
    overtone.frequency.value = 146.83 * 4
    overtone.connect(this.bridge)
    overtone.start()
    this.motor = ctx.createGain()
    this.motor.gain.value=0
    this.motor.connect(this.mix)
    const hum=ctx.createOscillator()
    this.hum=hum
    hum.type='triangle'
    hum.frequency.value=55
    hum.connect(this.motor)
    hum.start()
    this.parts = notes.map((frequency, index) => {
      const part = ctx.createGain()
      part.gain.value = 0
      part.connect(this.mix)
      for (const detune of [0, .13 + index * .031]) {
        const voice = ctx.createOscillator()
        voice.frequency.value = frequency + detune
        voice.connect(part)
        voice.start()
      }
      return part.gain
    })
  }

  toggle() {
    if (!this.ctx) this.start()
    this.enabled = !this.enabled
    this.focus(!document.hidden)
    return this.enabled
  }

  focus(visible) {
    if (!this.ctx) return
    if (visible && this.enabled) this.ctx.resume()
    else this.ctx.suspend()
  }

  listen(me) {
    if (!this.enabled) return
    const t = this.ctx.currentTime
    const contact = 1 / (1 + me.clearance_in_radii() ** 2)
    this.bridge.gain.setTargetAtTime(.052 * contact, t, .14)
    this.mix.gain.setTargetAtTime(.29, t, .45)
    this.parts.forEach((volume, i) => {
      if(i===4 && typeof me.clock!=='function')return
      const echo = me.nearest() === i ? .044 : .003
      const gain = (me.voices() & (1 << i) ? .054 : 0) + echo + .087 / (1 + me.distance(i) ** 2)
      volume.setTargetAtTime(gain, t, .32)
    })
  }

  engines(power,impact) {
    if(!this.enabled)return
    const t=this.ctx.currentTime
    this.motor.gain.setTargetAtTime(.14*power,t,.085)
    if(impact<.06)return
    const note=this.ctx.createOscillator(),gain=this.ctx.createGain()
    note.frequency.setValueAtTime(116,t)
    note.frequency.exponentialRampToValueAtTime(28,t+.19)
    gain.gain.setValueAtTime(Math.min(.67,impact),t)
    gain.gain.exponentialRampToValueAtTime(.0001,t+.32)
    note.connect(gain).connect(this.mix)
    note.start(t)
    note.stop(t+.34)
  }

  // Wheel speed drives the motor note. Wash out the rolling noise as
  // the tyres leave the ground, retaining the quieter rush of air.
  drive(speed,throttle,turn,contact,impact) {
    if(!this.enabled)return
    const ctx=this.ctx
    if(!this.wash){
      const samples=ctx.createBuffer(1,ctx.sampleRate,ctx.sampleRate)
      const data=samples.getChannelData(0)
      for(let i=0;i<data.length;i++)data[i]=Math.random()*2-1
      const source=ctx.createBufferSource()
      source.buffer=samples
      source.loop=true
      this.wash=ctx.createGain()
      this.wash.gain.value=0
      this.filter=ctx.createBiquadFilter()
      this.filter.type='bandpass'
      this.filter.Q.value=.75
      source.connect(this.filter).connect(this.wash).connect(this.mix)
      source.start()
    }
    const t=ctx.currentTime
    const v=Math.min(speed/75,1.3)
    const power=contact*Math.min(1,Math.abs(throttle))
    const slip=contact*Math.min(1,Math.abs(turn))*v
    this.mix.gain.setTargetAtTime(.32,t,.1)
    this.hum.frequency.setTargetAtTime(40+86*v+power*19,t,.09)
    this.filter.frequency.setTargetAtTime(160+320*v+760*slip,t,.065)
    this.wash.gain.setTargetAtTime(.24*v+.21*slip,t,.065)
    this.engines(.54*power+.31*v*contact,impact)
  }

  touch(index, distance) {
    if (!this.enabled) return
    const ctx = this.ctx
    const t = ctx.currentTime
    const pluck = ctx.createOscillator()
    const envelope = ctx.createGain()
    pluck.frequency.value = notes[index] * (distance < .8 ? 2 : 1)
    envelope.gain.setValueAtTime(0,t)
    envelope.gain.linearRampToValueAtTime(.12,t+.074)
    envelope.gain.exponentialRampToValueAtTime(.0001,t+2.3)
    pluck.connect(envelope).connect(this.mix)
    pluck.start(t)
    pluck.stop(t+2.3)
  }

  chime(index) {
    if (!this.enabled) return
    const ctx = this.ctx
    for (const [j, ratio] of [1, 1.5, 2, 3].entries()) {
      const t = ctx.currentTime + j * .23
      const bell = ctx.createOscillator()
      const envelope = ctx.createGain()
      bell.frequency.value = notes[index] * ratio
      envelope.gain.setValueAtTime(0, t)
      envelope.gain.linearRampToValueAtTime(.16 / (1 + j), t + .06)
      envelope.gain.exponentialRampToValueAtTime(.0001, t + 5)
      bell.connect(envelope).connect(this.mix)
      bell.start(t)
      bell.stop(t + 5)
    }
  }
}
