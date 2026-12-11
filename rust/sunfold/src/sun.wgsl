// Display RGB. Fixed palette per course, shared by sky, fog and stone.
struct Frame {
    eye: vec4f,     // xyz + seconds
    ball: vec4f,    // xyz + boost
    lens: vec4f,    // aspect, zoom, pitch, horizontal shift
    state: vec4f,   // course, landing pulse, title camera, dive
}
@group(0) @binding(0) var<uniform> f: Frame;
const zenith = array<vec3f,6>(
    vec3f(.042,.134,.34), vec3f(.13,.15,.43), vec3f(.018,.28,.36),
    vec3f(.095,.065,.30), vec3f(.38,.095,.34), vec3f(.018,.035,.14));
const air = array<vec3f,6>(
    vec3f(.17,.70,.87), vec3f(.81,.55,.90), vec3f(.31,.88,.79),
    vec3f(.31,.41,.88), vec3f(1.,.51,.43), vec3f(.36,.21,.63));
const mist = array<vec3f,6>(
    vec3f(1.,.73,.54), vec3f(1.,.71,.56), vec3f(1.,.94,.69),
    vec3f(.98,.55,.68), vec3f(1.,.83,.47), vec3f(.94,.39,.45));
const brass=vec3f(1.,.686,.24);
const flame=vec3f(1.,.32,.11);
const mint=vec3f(.37,1.,.95);

fn hash(p:vec2f)->f32 {
    var p3=fract(p.xyx*vec3f(.1031,.103,.0973));
    p3+=dot(p3,p3.yzx+33.33);
    return fract((p3.x+p3.y)*p3.z);
}
fn value_noise(p:vec2f)->f32 {
    let a=floor(p);
    let b=fract(p);
    let h=b*b*(3.-2.*b);
    return mix(mix(hash(a),hash(a+vec2f(1,0)),h.x),
               mix(hash(a+vec2f(0,1)),hash(a+1.),h.x),h.y);
}
fn clouds(p:vec2f)->f32 {
    return value_noise(p)*.57+value_noise(p*2.7)*.29+value_noise(p*6.8)*.14;
}
struct Sky {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f
}
@vertex fn sky_vertex(@builtin(vertex_index) id:u32)->Sky {
    let p=vec2f(f32(id & 1u),f32(id >> 1u))*4.-1.;
    return Sky(vec4f(p,1.,1.),p);
}
fn stroke(d:f32,w:f32)->f32 {
    return 1.-smoothstep(w,w+.0025,abs(d));
}
@fragment fn sky_fragment(in:Sky)->@location(0) vec4f {
    let k=u32(f.state.x);
    let t=f.eye.w;
    let q=vec2f((in.uv.x-f.lens.w)*f.lens.x,in.uv.y);
    let h=q.y-f.lens.y*tan(f.lens.z);
    let night=k==5u;
    var c=mix(mist[k],air[k],smoothstep(-.06,.39,h));
    c=mix(c,zenith[k],smoothstep(.2,.82,h));
    let p=q-vec2f(0.,.61-f.state.z*.125);
    let radius=.235*min(1.,f.lens.x*1.65);
    let d=length(p);
    let sun=vec3f(1.,.92,.59);
    c=mix(c,sun,.44*exp(-2.2*d));
    c+=vec3f(1.,.57,.14)*.37*exp(-8.*abs(d-radius));
    let stars=q*39.;
    let st=hash(floor(stars));
    c+=vec3f(.9,.95,1.)*smoothstep(.5,.8,h+.34)*step(.81,st)*
       (1.-smoothstep(.02,.105,length(fract(stars)-.5)))*(.6+.4*sin(st*134.+t*1.6));
    // Golden instrument floating in front of the sun.
    let a=atan2(p.y,p.x+.00001)+t*.024;
    let tick=abs(fract(a*22.9183+.5)-.5);
    let orbit=radius+.103;
    let line=stroke(d-orbit,.001)+stroke(d-radius-.022,.0008)+
        stroke(d-orbit-.116,.0005)*.49+
        step(tick,.045)*step(orbit-.021,d)*step(d,orbit);
    c=mix(c,vec3f(1.,.95,.72),min(.9,line*.91));
    let disk=mix(vec3f(1.,.63,.19),vec3f(1.,1.,.88),smoothstep(-radius,radius*.45,p.y));
    c=mix(c,select(disk,zenith[k],night),1.-smoothstep(radius-.003,radius,d));
    c+=sun*stroke(d-radius,.002);
    let m=a-t*.09;
    let moon=length(vec2f(cos(m),sin(m))*d-vec2f(-orbit,0.));
    c=mix(c,zenith[k],1.-smoothstep(.029,.033,moon));
    c+=sun*stroke(moon-.033,.001);
    // Stretched cloud layers and gold dust above, a sea of mist below.
    let v=vec2f(q.x*2.+t*.012,h*9.);
    let cloud=clouds(v);
    c=mix(c,vec3f(1.,.91,.79),smoothstep(.55,.78,cloud)*.57*smoothstep(-.04,.16,h));
    if h < .075 {
        let water=1./max(.12,-h+.09);
        let uv=vec2f(q.x*water*3.,water*3.+f.eye.z*.026+t*.04);
        let waves=clouds(uv);
        let sea=mix(zenith[k]*.83,air[k],clamp(.65+h*.5+waves*.42,0.,1.));
        let sheen=exp(-abs(q.x)*5.)*smoothstep(.42,.78,waves);
        let fog=mix(sea,mist[k],.8*exp(h*3.1));
        c=mix(c,fog+sun*sheen*.48,1.-smoothstep(-.25,.075,h));
    }
    let vignette=1.-.1*dot(in.uv,in.uv);
    return vec4f(c*vignette+(hash(in.clip.xy)-.5)*.016,1.);
}

struct Pixel {
    @builtin(position) clip: vec4f,
    @location(0) p: vec3f,
    @location(1) n: vec3f,
    @location(2) id: vec2f,
}
@vertex fn world_vertex(@location(0) pos:vec3f,@location(1) normal:vec3f,@location(2) id:vec2f)->Pixel {
    var p=pos;
    if id.x==9. {
        p.z+=id.y*(.29*sin(id.y*10.-f.eye.w*3.+p.x)-.48);
        p.x+=id.y*(.28*sin(id.y*5.-f.eye.w*2.)+.48);
    }
    // Bend course space gently around the local tangent. Keep the physics
    // and road inlay coordinates in metres along the track. Zero slope at
    // the marble, then stronger banks in the later trials.
    let meters=clamp(p.z-f.ball.z,0.,90.);
    let bend=sin(f.ball.z*.049+f.state.x*1.7);
    let sweep=meters*meters/(meters+32.);
    let offset=sweep*(.23+f.state.x*.036)*bend*(1.-f.state.z);
    let v=p+vec3f(offset,-sweep*.052,0.)-f.eye.xyz;
    let cs=cos(f.lens.z);
    let sn=sin(f.lens.z);
    let z=v.z*cs-v.y*sn;
    let y=v.y*cs+v.z*sn;
    let clip=vec4f(v.x*f.lens.y/f.lens.x+z*f.lens.w,y*f.lens.y,z-.09,z);
    return Pixel(clip,p,normal,id);
}

fn road(p:vec3f,v:vec3f,aa:f32)->vec3f {
    let k=u32(f.state.x);
    let delta=p.xz-f.ball.xz;
    let d=length(delta);
    let uv=vec2f(p.x+1.5,p.z)/3.;
    let edge=abs(fract(uv)-.5);
    let seam=.5-max(edge.x,edge.y);
    let stone=hash(floor(uv));
    var c=mix(vec3f(.053,.102,.19),zenith[k],.28+stone*.24);
    let along=abs(fract(uv.x)-.5);
    let reflected=normalize(vec3f(-v.x,v.y,-v.z));
    let shine=pow(max(0.,dot(reflected,normalize(vec3f(0.,.27,1.)))),12.);
    c+=air[k]*.105+mist[k]*shine*(.21+stone*.11);
    let engrave=abs(fract(uv.x+uv.y)-.5);
    c+=vec3f(.05,.07,.092)*(1.-smoothstep(0.,.009+aa,engrave));
    c+=brass*.26*(1.-smoothstep(.001,.006+aa,abs(seam-.034)));
    c=mix(c,vec3f(.025,.061,.14),.87*(1.-smoothstep(.001,.006+aa,seam)));
    let trace=(1.-smoothstep(.003,.011+aa,abs(along-.466)))*step(.12,edge.y);
    c+=vec3f(.31,.57,.72)*trace*.45;
    // Reflected light in the inlay, contact shadow, speed wake, landing wave.
    c+=mint*.27*exp(-4.*abs(abs(p.x)-4.24));
    let wake=exp(-abs(delta.x)*4.5-abs(delta.y)*.27)*step(delta.y,0.);
    c+=vec3f(.96,.24,.055)*wake*(.34+f.ball.w);
    c+=mint*stroke(d-1.6+1.4*f.state.y,.035)*f.state.y;
    let contact=delta+vec2f(.28,.28);
    c*=1.-.44*exp(-dot(contact,contact)*1.7/max(.7,f.ball.y));
    c*=1.-.94*exp(-d*d*3./max(.52,f.ball.y));
    c+=brass*stroke(d-.61,.024)*smoothstep(.6,1.8,f.ball.y);
    return c;
}
fn enamel(n:vec3f,v:vec3f,stripe:f32)->vec3f {
    let r=reflect(-v,n);
    let edge=1.-max(0.,dot(n,v));
    let l=normalize(vec3f(-.5,.76,.4));
    let diffuse=dot(l,n);
    var c=mix(vec3f(.48,.015,.07),vec3f(1.,.22,.066),diffuse*.5+.5);
    c=mix(c,vec3f(1.,.94,.77),1.-smoothstep(.117,.136,abs(stripe)));
    c=mix(c,brass,1.-smoothstep(.018,.026,abs(abs(stripe)-.207)));
    c*=.64+.36*max(0.,n.y)+diffuse*.19;
    c+=vec3f(.25,.32,.52)*smoothstep(.065,.65,r.y);
    let skyline=.18+.23*step(.5,fract(atan2(r.x,r.z)*2.8));
    c*=1.-.33*step(.02,r.y)*step(r.y,skyline);
    c+=vec3f(1.,.58,.22)*pow(edge,2.4)*1.4;
    c+=vec3f(.96,.98,1.)*pow(max(0.,dot(r,normalize(vec3f(-.5,.76,-.55)))),32.)*1.6;
    c+=vec3f(.52,.92,1.)*pow(max(0.,dot(r,vec3f(.8,.6,0.))),18.)*.64;
    c+=f.ball.w*brass*pow(edge,1.5)+mint*f.state.w*edge;
    return c;
}
@fragment fn world_fragment(in:Pixel)->@location(0) vec4f {
    let k=u32(f.state.x);
    let p=in.p;
    let n=normalize(in.n);
    let m=u32(in.id.x+.5);
    let v=normalize(f.eye.xyz-p);
    let light=normalize(vec3f(-.65,.85,-.35));
    let lambert=max(0.,dot(light,n));
    let aa=min(.014,fwidth(p.z)*.11);
    var c=vec3f(0.);
    switch m {
        case 0u: { c=road(p,v,aa); }
        case 1u: { c=zenith[k]*.36+vec3f(.026,.039,.08)+.15*lambert; }
        case 2u: { c=mix(vec3f(.62,.27,.11),brass,.3+lambert)+.19*pow(1.-abs(dot(v,n)),3.); }
        case 3u: { c=mint; }
        case 4u: {
            let outer=in.id.y;
            let block=hash(floor(p.xz*1.2)+floor(p.y));
            let base=mix(zenith[k]*.49,air[k]*.58,lambert);
            c=base*(.36+.52*outer+block*.17);
            c+=mist[k]*outer*lambert*.5;
            c+=vec3f(.37,.37,.31)*max(n.y,0.);
        }
        case 5u: { c=mix(air[k]*.67,vec3f(1.,.91,.72),lambert+.22); }
        case 6u: { c=vec3f(1.,.51,.045)+.16*sin(p.z*2.-f.eye.w*7.); }
        case 7u: { return vec4f(enamel(n,v,in.id.y),1.); }
        case 8u: {
            c=mix(vec3f(.95,.18,.006),vec3f(1.,1.,.65),lambert+.22);
            c+=vec3f(.1,.33,.1)*pow(1.-abs(dot(v,n)),2.);
        }
        case 9u: {
            c=mix(vec3f(.73,.05,.1),flame,.62+.35*sin(in.id.y*10.-f.eye.w*3.+p.x));
            c=mix(c,brass,step(.92,in.id.y));
        }
        case 12u: { c=mint; }
        case 10u: { c=mix(vec3f(.48,.032,.17),vec3f(1.,.38,.21),lambert); }
        default: { c=vec3f(1.,.98,.77); }
    }
    let range=length(p-f.eye.xyz);
    let haze=1.-exp(-.00032*range*range);
    let horizon=mix(air[k],mist[k],smoothstep(-.21,.06,v.y));
    let far=mix(c,horizon,haze*select(.98,.45,m==0u || m==1u || m==8u));
    return vec4f(mix(far,horizon,smoothstep(78.,97.,range)),1.);
}
