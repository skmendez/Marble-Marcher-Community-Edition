struct Display {
    grid:vec4f, output:vec4f, right:vec4f, up:vec4f, forward:vec4f,
    unused:array<vec4f,8>, centre:vec4f, previous:vec4f, rotation:vec4f,
    axle:vec4f, rolling:vec4f,
}
@group(0) @binding(0) var<uniform> d:Display;
@group(0) @binding(1) var fresh:texture_2d<f32>;
@group(0) @binding(2) var motion:texture_2d<f32>;
@group(0) @binding(3) var history:texture_2d<f32>;
@group(0) @binding(4) var smoothFilter:sampler;
@vertex fn vertex(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{
    return vec4f(vec2f(f32(i&1u),f32(i>>1u))*4.-1.,0.,1.);
}
struct Image { @location(0) outColour:vec4f, @location(1) next:vec4f }
fn store(c:vec3f,z:f32)->Image{
    return Image(vec4f(c,1.),vec4f(c,z));
}
@fragment fn resolve(@builtin(position) coord:vec4f)->Image{
    let size=d.output.xy;
    let samplePos=(floor(coord.xy)-d.grid.zw)/d.grid.xy;
    let hi=vec2i(textureDimensions(fresh))-1;
    let nearest=clamp(vec2i(floor(samplePos+.5)),vec2i(0),hi);
    var m=textureLoad(motion,nearest,0);
    // A real ray at this pixel always wins, even at a silhouette.
    if all(vec2f(nearest)==samplePos){
        return store(textureLoad(fresh,nearest,0).rgb,m.z);
    }
    let base=vec2i(floor(samplePos));
    let a=textureLoad(fresh,clamp(base,vec2i(0),hi),0).rgb;
    let b=textureLoad(fresh,clamp(base+vec2i(1,0),vec2i(0),hi),0).rgb;
    let c=textureLoad(fresh,clamp(base+vec2i(0,1),vec2i(0),hi),0).rgb;
    let e=textureLoad(fresh,clamp(base+1,vec2i(0),hi),0).rgb;
    let k=fract(samplePos);
    var spatial=mix(mix(a,b,k.x),mix(c,e,k.x),k.y);
    // Reconstruct the analytic silhouette at display resolution. A
    // neighbouring sample can belong to the sky on the far side of the
    // rim. Never use that velocity to move paint across the hull.
    let plane=(coord.xy/size-.5)*vec2f(2.*d.right.w,-2.);
    let focal=d.forward.w;
    let centre=d.centre.xyz;
    let radius=d.centre.w;
    if radius>0. && all(abs(plane*(-centre.z)-centre.xy*focal)<vec2f(2.*radius*focal)){
        let rd=normalize(vec3f(plane,-focal));
        let along=dot(rd,centre);
        let det=radius*radius-dot(centre,centre)+along*along;
        if det>0. && (m.z<0. || m.z>along-sqrt(det)) {
            let t=along-sqrt(det);
            let q=rd*t-centre;
            let cap=abs(dot(q,d.axle.xyz))>=d.axle.w*radius;
            let turn=select(d.rotation,d.rolling,cap);
            let v=turn.xyz;
            let old=d.previous.xyz+q+2.*cross(v,cross(v,q)+turn.w*q);
            let prior=old.xy*(focal/max(-old.z,.00001));
            m=vec4f((prior-plane)*vec2f(.5/d.right.w,-.5),-t,-length(old));
        }else if det<=0. && m.z<0. && d.output.z>0. {
            let background=textureLoad(history,vec2i(coord.xy),0);
            if background.w>0. {return store(background.rgb,background.w);}
        }
    }
    let uv=coord.xy/size+m.xy;
    if d.output.z==0. || any(uv<=vec2f(0.)) || any(uv>=vec2f(1.)){
        return store(spatial,m.z);
    }
    let displacement=m.xy*size;
    // Snap near integral displacements to avoid repeated subpixel filtering
    // of the same rocks. Else interpolate in the old full-resolution image.
    let shift=fract(displacement+.5)-.5;
    let snapped=uv-shift*(1.-smoothstep(vec2f(.02),vec2f(.28),abs(shift)))/size;
    let old=textureSampleLevel(history,smoothFilter,snapped,0.);
    let error=abs(old.w-m.w)/max(abs(m.w),.0001);
    let speed=length(displacement);
    let moving=max(d.output.w,smoothstep(.03,.32,speed));
    let trust=1.-smoothstep(.012,.065,error);
    // Reject disoccluded history. Limit old radiance to local colours on
    // moving edges, while a stationary surface retains exact phase samples.
    let lo=min(min(a,b),min(c,e))-.02;
    let high=max(max(a,b),max(c,e))+.02;
    let clipped=clamp(old.rgb,lo,high);
    let confidence=mix(1.,trust*.93,moving);
    let colour=mix(spatial,mix(old.rgb,clipped,moving),confidence);
    return store(colour,mix(m.z,old.w,1.-moving));
}
