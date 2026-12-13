import {create_renderer} from './sunfold.js'

// The benchmark and the game use the same presentation path. SwiftShader
// sometimes needs the staging buffer instead of a browser swapchain.
export async function makeRenderer(canvas,explorer,survey=false,timings=false){
  const adapter=await navigator.gpu.requestAdapter()
  if(!adapter)throw Error('WebGPU adapter unavailable')
  const info=adapter.info
  const software=info?.isFallbackAdapter||info?.architecture==='swiftshader'
  const target=software?document.createElement('canvas'):canvas
  const gpu=await create_renderer(target,explorer,software?canvas.getContext('2d'):undefined,survey,timings)
  return {gpu,target}
}

export function dimensions(canvas,target,budget,detail=false,fixed=false){
  const w=canvas.clientWidth||1,h=canvas.clientHeight||1
  const maxPixels=target===canvas?2150000:560000
  const limit=4096/Math.max(w,h)
  const full=Math.min(limit,Math.sqrt(maxPixels/(w*h)),Math.max(devicePixelRatio,1.3))
  const motion=Math.sqrt(budget/(w*h))
  const ratio=fixed?Math.min(limit,motion):detail?full:Math.min(full,motion,devicePixelRatio)
  const width=Math.max(1,Math.round(w*ratio)),height=Math.max(1,Math.round(h*ratio))
  // Geometry tolerances and lighting stay independent of the motion budget.
  return {width,height,aspect:w/h,reference:Math.max(1,Math.round(h*full))}
}

export function viewportFor(canvas,target,gpu,budget,detail=false,fixed=false){
  const {width,height,aspect,reference}=dimensions(canvas,target,budget,detail,fixed)
  if(width!==target.width || height!==target.height){
    target.width=width
    target.height=height
    gpu.resize(width,height)
  }
  return [aspect,reference]
}
