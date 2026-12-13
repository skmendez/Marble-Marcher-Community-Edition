// The same camera and pixel centres as direct rendering. Every phase
// selects a different *display pixel* within each small block.
struct Reprojection {
    grid:vec4f,       // stride.xy and phase.xy in display pixels
    output:vec4f,     // width, height, history valid, moving solar gates
    right:vec4f,      // previous camera and projection
    up:vec4f,
    forward:vec4f,
    hull:vec4f,       // current world normal to previous world normal
    offsets:array<vec4f,7>, // planet translations, previous ship centre, sky, star
}
@group(1) @binding(0) var<uniform> prev:Reprojection;
@group(1) @binding(1) var hits:texture_2d<u32>;
fn pixel_at(p:vec2f)->vec2f {
    return floor(p)*prev.grid.xy+prev.grid.zw+.5;
}
fn ray_uv(pixel:vec2f)->vec2f {
    return (pixel/prev.output.xy-.5)*vec2f(2.,-2.);
}
@fragment fn geometry(in:Screen)->@location(0) vec2u {
    let a=primary(direction(ray_uv(pixel_at(in.clip.xy))));
    // Keep full precision for the hit distance. Only the local pigment
    // distance is half precision. Kinds and iteration counts fit in bytes.
    let bits=pack2x16float(vec2f(a.stone,0.)) | (u32(a.steps)<<16u) | (a.kind<<24u) | select(0u,0x80000000u,a.glass);
    return vec2u(bitcast<u32>(a.t),bits);
}
struct Sample {
    @location(0) colour:vec4f,
    @location(1) movement:vec4f,
}
@fragment fn lighting(in:Screen)->Sample {
    let pixel=pixel_at(in.clip.xy);
    let uv=ray_uv(pixel);
    let rd=direction(uv);
    let packed=textureLoad(hits,vec2i(in.clip.xy),0).xy;
    let a=Hit(bitcast<f32>(packed.x),(packed.y>>24u)&127u,f32((packed.y>>16u)&255u),unpack2x16float(packed.y).x,(packed.y>>31u)!=0u);
    let c=illuminate(rd,uv,pixel,in.hullLight,a);

    // Reproject hits relative to the body, including orbital motion.
    // Sky rays are at infinity. Hull points rotate with the spacecraft.
    let offset=prev.offsets[c.kind].xyz;
    var old=rd*c.t+offset;
    var signZ=1.;
    if c.kind==N {
        let q=rd*c.t-f.pearl.xyz;
        let v=prev.hull.xyz;
        old=offset+q+2.*cross(v,cross(v,q)+prev.hull.w*q);
        signZ=-1.;
    }
    let z=dot(old,prev.forward.xyz);
    let plane=vec2f(dot(old,prev.right.xyz)/prev.right.w,dot(old,prev.up.xyz));
    let before=plane*(prev.forward.w/max(.00001,z));
    let velocity=select(vec2f(4.),(before-uv)*vec2f(.5,-.5),z>0.);
    return Sample(vec4f(c.colour,1.),vec4f(velocity,signZ*c.t,signZ*length(old)));
}
