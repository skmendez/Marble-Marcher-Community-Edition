// The prelude is produced by marble-csg. Positions passed to march_scene,
// map, col_scene and the normal probes are in the chosen island's frame.
struct Body {
    sphere:vec4f,
    slots:Slots,
}
struct Field {
    eye:vec4f,       // xyz, focal length
    right:vec4f,     // xyz, aspect
    up:vec4f,        // xyz, pixel angle
    forward:vec4f,   // xyz, still-frame quality
    pearl:vec4f,     // xyz, visible radius
    light:vec4f,     // sun angle, wave, phase radius, voices
    worlds:array<Body,N>,
}
@group(0) @binding(0) var<uniform> f: Field;

struct Screen {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
}
@vertex fn vertex(@builtin(vertex_index) i:u32)->Screen{
    let p=vec2f(f32(i&1u),f32(i>>1u))*4.-1.;
    return Screen(vec4f(p,0.,1.),p);
}

const moss=array<vec3f,4>(vec3f(.015,.125,.12),vec3f(.21,.09,.18),vec3f(.075,.105,.28),vec3f(.28,.071,.04));
const stone=array<vec3f,4>(vec3f(.74,.49,.25),vec3f(.85,.37,.22),vec3f(.36,.77,.94),vec3f(.94,.58,.33));
const fire=array<vec3f,4>(vec3f(1.,.43,.074),vec3f(.98,.19,.28),vec3f(.10,.82,1.),vec3f(1.,.74,.22));
const gold=vec3f(1.,.63,.24);

fn hash(q:vec2f)->f32{
    var t=fract(q.xyx*vec3f(.1031,.103,.0973));
    t+=dot(t,t.yzx+33.33);
    return fract((t.x+t.y)*t.z);
}
fn noise(q:vec2f)->f32{
    let p=floor(q);
    let b=fract(q);
    let s=b*b*(3.-2.*b);
    return mix(mix(hash(p),hash(p+vec2f(1,0)),s.x),
               mix(hash(p+vec2f(0,1)),hash(p+1.),s.x),s.y);
}
fn dust(p:vec2f)->f32{
    return .55*noise(p)+.25*noise(p*2.35)+.14*noise(p*5.6)+.06*noise(p*14.);
}
fn stars(q:vec2f)->f32{
    let seed=hash(floor(q));
    let offset=fract(vec2f(5.43,9.97)*seed);
    let p=fract(q)-.18-.64*offset;
    return step(.84,seed)*(.05+.95*pow(seed,18.))*exp(-130.*dot(p,p));
}

fn sky(rd:vec3f,sun:vec3f)->vec3f{
    let h=rd.y;
    let rise=smoothstep(-.3,.25,sun.y);
    let peach=mix(vec3f(.21,.076,.25),vec3f(.95,.44,.20),rise);
    let horizon=exp(-abs(h)*4.1);
    var c=mix(vec3f(.008,.025,.089),vec3f(.037,.23,.32),rise*horizon+.21);
    c=mix(c,peach,horizon*horizon);
    let q=rd.xy+rd.z*vec2f(.43,.14)+vec2f(.77,.48);
    let neb=dust(q*vec2f(2.4,6.1)+dust(q*2.4+.34)*1.3);
    let band=exp(-abs(h-.45*rd.x-.33)*4.);
    c+=mix(vec3f(.08,.47,.52),vec3f(.36,.12,.37),neb)*neb*neb*band;
    c+=vec3f(1.,.91,.73)*(stars(q*90.)+stars(q*210.)*.61+stars(q*36.)*.4)*(1.-horizon);
    let glint=length(rd-sun);
    c+=vec3f(1.,.49,.18)*(.078/(.035+glint*glint)+1.2*exp(-glint*14.));
    c+=vec3f(8.,6.,3.)*(1.-smoothstep(.043,.047,glint));
    // A distant moon and a narrow dust ring, fixed in world space.
    let axis=normalize(vec3f(.36,.28,-1.));
    let x=normalize(cross(axis,vec3f(-.22,1.,.09)));
    let st=vec2f(dot(rd,x),dot(rd,cross(x,axis)));
    let radius=.155;
    let r=length(st);
    if dot(rd,axis)>0. {
        let orbit=length(st*vec2f(1.,6.2));
        let halo=exp(-abs(r-radius)*90.);
        let z=sqrt(max(0.,radius*radius-r*r));
        let lit=max(0.,dot(vec3f(st,z)/radius,normalize(vec3f(-.96,.28,-.48))));
        let moon=vec3f(.021,.055,.11)+peach*(lit*.87+.28*halo);
        c=mix(c,moon,1.-smoothstep(radius-.001,radius+.001,r));
        c+=peach*halo*.33;
        if r>radius || st.y<0. {
            c+=peach*(smoothstep(.205,.217,orbit)-smoothstep(.254,.265,orbit))*(.2+.22*noise(st*130.));
            c+=gold*.33*exp(-abs(orbit-.284)*440.);
        }
    }
    if h<.18 {
        let cloud=dust(rd.xz/(abs(h)+.07)*vec2f(2.4,4.));
        c=mix(c,peach+vec3f(.33,.31,.3),smoothstep(.46,.79,cloud)*(1.-smoothstep(.08,.18,h))*exp(-abs(h+.12)*6.)*.56);
        c=mix(c,vec3f(.008,.029,.056),smoothstep(.14,.83,-h));
    }
    return c;
}

fn normal(p:vec3f,h:f32)->vec3f{
    let k=vec2f(1.,-1.);
    let n=k.xyy*map(p+k.xyy*h)+k.yyx*map(p+k.yyx*h)
         +k.yxy*map(p+k.yxy*h)+k.xxx*map(p+k.xxx*h);
    return n*inverseSqrt(max(1.e-20,dot(n,n)));
}
fn visibility(p:vec3f,n:vec3f,light:vec3f,h:f32)->f32{
    var t=h*3.;
    var v=1.;
    let start=p+n*h*2.;
    let steps=select(7,18,f.forward.w>.5);
    for(var i=0;i<steps;i++){
        let d=map(start+light*t);
        v=min(v,10.*d/t);
        t+=max(d,h);
        if v<.02 || t>2.8 {break;}
    }
    return clamp(v,0.,1.);
}

fn surface(k:u32,p:vec3f,rd:vec3f,t:f32,sun:vec3f,steps:f32)->vec3f{
    let h=max(.000018,t*f.up.w*.77);
    let n=normal(p,h*1.65);
    // Only the first folds set the pigment. The full orbit contains
    // subpixel features that otherwise glitter with every camera movement.
    let count=params[5].x;
    params[5].x=4.;
    let orbit=col_scene(vec4f(p,1.)).xyz;
    params[5].x=count;
    let pigment=dot(orbit,vec3f(.7,.47,.58));
    let vein=.5+.5*cos(pigment*6.+.73*p.y);
    let ridge=pow(vein,14.);
    let mineral=smoothstep(.15,.83,vein);
    let base=mix(moss[k],stone[k],min(.96,mineral*.77+.2*abs(n.y)));
    let lamp=f.pearl.xyz-f.worlds[k].sphere.xyz-p;
    let dist=length(lamp);
    let fixed=params[9].x;
    let edge=min(abs(length(p+params[8].xyz)-fixed),abs(dist-params[7].x));
    let seam=1.-smoothstep(1.7*h,6.*h,edge);
    let polyp=length(p);
    let inner=1.-smoothstep(.96,.97,polyp);
    let trap=abs(length(p.xy)-.31);
    let cut=max(inner,1.-smoothstep(.001,.006,trap));
    let strata=.5+.5*sin(p.y*49.+p.x*21.+5.*sin(p.z*7.));
    var albedo=mix(base,stone[k]*.66+strata*fire[k]*.49,cut);
    var contour=0.;
    if seam>0. {
        // Sample the rock before either subtraction, at the scale of the
        // exposed cut. The contours follow the original folded solid.
        let radius=params[7].x;
        params[7].x=-1.;
        params[9].x=-1.;
        let unit=select(fixed,radius,abs(dist-radius)<6.*h);
        let depth=max(0.,-map(p))/max(.0001,unit);
        params[7].x=radius;
        params[9].x=fixed;
        let bands=.5+.5*cos(depth*51.);
        contour=pow(bands,8.);
        albedo=mix(albedo,mix(base,moss[k],.26)+fire[k]*bands*.19,seam);
    }

    // Occlusion at three physical scales plus the local convergence rate.
    let a=max(.008,4.*h);
    let occ=clamp(.39*map(p+n*a)/a+.33*map(p+n*a*4.)/(4.*a)+.28*map(p+n*a*16.)/(16.*a),0.,1.);
    let ao=pow(.14+.86*occ,1.8)*exp(-.009*steps);
    let facing=max(0.,dot(n,sun));
    var shadow=0.;
    if facing>.001 {shadow=visibility(p,n,sun,h);}
    let skyLight=vec3f(.26,.55,.72)*(.25+.75*max(0.,n.y));
    let warm=vec3f(1.,.72,.46)*1.28*max(.16,sun.y+.51);
    let diffuse=(skyLight+vec3f(.16,.095,.15))*ao+warm*facing*shadow*(.42+.58*ao);
    let point=fire[k]*(.5+.5*dot(n,-p/max(.0001,polyp)))*.56/(.33+polyp*polyp);
    let pearlLight=vec3f(.32,.89,1.)*min(1.7,30.*f.pearl.w*f.pearl.w/max(.00001,dist*dist))*max(.08,dot(n,lamp/max(.0001,dist)));
    var c=albedo*(diffuse+point+pearlLight);
    let fres=pow(1.-clamp(dot(n,-rd),0.,1.),3.);
    let gloss=pow(max(0.,dot(reflect(rd,n),sun)),28.);
    c+=warm*shadow*gloss*.43+vec3f(.15,.4,.49)*ao*fres;
    c+=fire[k]*ridge*ridge*(.017+max(0.,1.-ao)*.08);
    c+=seam*vec3f(.11,.64,.74)*(.11+.42*contour);
    let haze=1.-exp(-.022*t-.0017*t*t);
    let fog=mix(vec3f(.10,.27,.39),vec3f(.8,.41,.27),pow(max(0.,dot(rd,sun)),6.));
    return mix(c,fog,haze);
}
fn ball(rd:vec3f,n:vec3f,sun:vec3f)->vec3f{
    let r=reflect(rd,n);
    let edge=1.-clamp(dot(n,-rd),0.,1.);
    let halo=vec3f(.14,.89,1.);
    let line=pow(max(0.,1.-abs(n.y+.18*n.z+.08*n.x)*10.),2.);
    var c=mix(vec3f(.007,.03,.071),vec3f(.15,.6,.75),smoothstep(.02,.85,r.y));
    c+=sky(r,sun)*vec3f(.09,.32,.45);
    let latitude=abs(n.y+.18*n.z+.08*n.x);
    c+=gold*(line*2.3+.68*exp(-abs(latitude-.14)*120.))+halo*pow(edge,2.4)*1.32;
    c+=vec3f(.3,.95,.95)*pow(max(0.,dot(n,-rd)),9.)*.21;
    c+=vec3f(3.)*pow(max(0.,dot(r,normalize(vec3f(-.5,.7,.5)))),65.);
    return c+gold*3.*pow(max(0.,dot(r,sun)),14.);
}
fn film(c:vec3f)->vec3f{
    let x=max(c*.74,vec3f(0.));
    return pow(clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),vec3f(0.),vec3f(1.)),vec3f(.4545));
}

@fragment fn fragment(in:Screen)->@location(0) vec4f{
    let uv=in.uv;
    let ro=f.eye.xyz;
    let rd=normalize(f.forward.xyz*f.eye.w+f.right.xyz*(uv.x*f.right.w)+f.up.xyz*uv.y);
    let sun=normalize(vec3f(sin(f.light.x),.39+.32*sin(f.light.x*1.6),-cos(f.light.x)));
    let full=f.forward.w>.5;
    let angle=f.up.w*select(.98,.56,full);
    var nearest=MAX_DIST;
    var selected=N;
    var steps=0.;
    var result=vec3f(0.);
    let marble=ray_sphere_clip(ro,rd,f.pearl.xyz,max(.00001,f.pearl.w));
    if f.pearl.w>0. && marble.x>0. && marble.x<marble.y {
        nearest=marble.x;
        result=ball(rd,normalize(ro+rd*nearest-f.pearl.xyz),sun);
    }
    for(var i=0u;i<N;i++){
        let body=f.worlds[i].sphere;
        let range=ray_sphere_clip(ro,rd,body.xyz,body.w+.01);
        let end=min(nearest,range.y);
        if range.x>=end {continue;}
        params=f.worlds[i].slots;
        let hit=march_scene(ro-body.xyz,rd,range.x,angle,end,select(76,156,full));
        if hit.hit && hit.t<nearest {
            nearest=hit.t;
            selected=i;
            steps=f32(hit.iters);
        }
    }
    if selected<N {
        params=f.worlds[selected].slots;
        result=surface(selected,ro-f.worlds[selected].sphere.xyz+rd*nearest,rd,nearest,sun,steps);
    } else if nearest>=MAX_DIST {
        result=sky(rd,sun);
    }
    // Analytic light sources, occluded by the marched surface.
    for(var i=0u;i<N;i++){
        let to=f.worlds[i].sphere.xyz-ro;
        let t=dot(rd,to);
        if t<0. || t>nearest+.08 {continue;}
        let d=length(to-t*rd);
        let lit=(u32(f.light.w)&(1u<<i))!=0u;
        let color=select(fire[i],vec3f(.21,.88,1.),lit);
        result+=color*(.015/(.003+d*d)+exp(-abs(d-.23)*180.)*.81);
        result+=vec3f(2.)*(1.-smoothstep(.089,.105,d));
    }
    if f.pearl.w>0. {
        let to=f.pearl.xyz-ro;
        let d=length(to-dot(rd,to)*rd)/f.pearl.w;
        result+=vec3f(.13,.66,1.)*.145*exp(-abs(d-1.)*3.);
        result+=vec3f(.49,.8,1.)*f.light.y*exp(-abs(d-1.-(1.-f.light.y)*3.)*13.);
    }
    return vec4f(film(result*(1.-.14*dot(uv,uv)))+(hash(in.clip.xy)-.5)*.008,1.);
}
