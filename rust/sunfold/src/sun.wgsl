// The prelude is produced by marble-csg. Positions passed to march_scene,
// map, col_stone and the normal probes are in the chosen island's frame.
struct Body {
    sphere:vec4f,
    slots:Slots,
}
struct Branch { start:vec4f, line:vec4f }
struct Fissure { axis:vec4f, right:vec4f, cuts:array<Branch,SEGMENTS> }
struct Field {
    eye:vec4f,       // xyz, focal length
    right:vec4f,     // xyz, aspect
    up:vec4f,        // xyz, reference pixel angle
    forward:vec4f,   // xyz, current pixel angle for material filtering
    pearl:vec4f,     // xyz, visible radius
    light:vec4f,     // survey sun angle or flight eclipse mask, wave, phase, voices
    touch:vec4f,     // survey pick and resonance, or flight contact normal and time
    worlds:array<Body,N>,
    vents:array<Fissure,VENTS>,
    openings:vec4f,  // inner petals in w
    horizonUp:vec4f, // xyz reflection horizon, w seconds since ignition
    airflow:vec4f,   // relative velocity direction, entry heat
    links:array<vec4f,3>, // seat pin and unit axis, shared by both discs
    orb:vec4f,       // roll, seat displacement, visor correction, clock
    star:vec4f,      // camera relative position and radius, zero in survey
    rotation:vec4f,  // inverse hull orientation
    engine:vec4f,    // thruster vector and ground clearance in hull radii
}
@group(0) @binding(0) var<uniform> f: Field;
@group(0) @binding(1) var depthLut:texture_2d<f32>;
@group(0) @binding(2) var linearFilter:sampler;

const GEOMETRY_ONLY=TEST_BOUNDS || TEST_RAYS || TEST_NORMALS;
const PAINT_HULL=FLIGHT && !GEOMETRY_ONLY && !TEST_HULL;

struct Screen {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) hullLight:f32,
}
@vertex fn vertex(@builtin(vertex_index) i:u32)->Screen{
    let p=vec2f(f32(i&1u),f32(i>>1u))*4.-1.;
    // Every point on the hull uses the same ray from the ship's centre.
    // Evaluate it on the fullscreen triangle, before shading the pixels.
    var hullLight=1.;
    if PAINT_HULL && f.pearl.w>0. {hullLight=eclipse(f.pearl.xyz,N);}
    return Screen(vec4f(p,0.,1.),p,hullLight);
}

// Two layers of pigment and the colour of the underlying material.
const moss=array<vec3f,4>(vec3f(.035,.154,.145),vec3f(.061,.039,.066),vec3f(.054,.11,.14),vec3f(.20,.052,.025));
const stone=array<vec3f,4>(vec3f(.61,.55,.34),vec3f(.89,.46,.217),vec3f(.39,.73,.81),vec3f(.80,.51,.24));
const core=array<vec3f,4>(vec3f(.047,.23,.21),vec3f(.051,.22,.21),vec3f(.044,.17,.29),vec3f(.193,.050,.042));
const fire=array<vec3f,4>(vec3f(1.,.51,.19),vec3f(.89,.38,.17),vec3f(.27,.75,.76),vec3f(1.,.69,.27));

fn hash(q:vec2f)->f32{
    var t=fract(q.xyx*vec3f(.1031,.103,.0973));
    t+=dot(t,t.yzx+33.33);
    return fract((t.x+t.y)*t.z);
}
fn noise(q:vec2f)->f32{
    if TEST_NOISE {return .5;}
    let p=floor(q);
    let b=fract(q);
    let s=b*b*(3.-2.*b);
    return mix(mix(hash(p),hash(p+vec2f(1,0)),s.x),
               mix(hash(p+vec2f(0,1)),hash(p+1.),s.x),s.y);
}
// Interpolate adjacent, decorrelated slices so the flecks have the
// same scale on ceilings, on cut walls and along a grazing view.
fn dust(q:vec3f)->f32{
    if TEST_NOISE {return 0.;}
    let p=floor(q.z);
    let z=fract(q.z);
    let a=q.xy+vec2f(37.,17.)*p;
    // Form a shared slice identically from either side. Adding the
    // offset to a rounded address can shift a high-frequency sample.
    let b=q.xy+vec2f(37.,17.)*(p+1.);
    return mix(noise(a),noise(b),z*z*(3.-2.*z))-.5;
}
// A narrow stripe covers part of a coarse pixel. Replace just the
// unresolved portion by its average coverage instead of losing its light.
fn stripe(value:f32,mean:f32,limits:vec2f,h:f32,footprint:f32)->f32{
    let coverage=1.-smoothstep(limits.x,limits.y,h);
    let resolved=1.-smoothstep(limits.x,limits.y,footprint);
    return mean*coverage+(value-mean)*resolved;
}
// Skylight and aerial perspective share a horizon. A broad source
// warms the air toward the light even when the surface is in shadow.
fn sky(rd:vec3f,sun:vec3f)->vec3f{
    if FLIGHT {return night(rd);}
    let h=rd.y;
    let light=.5+.5*dot(rd,sun);
    let mist=vec3f(.92,.86,.72)*(.57+.57*light);
    let high=vec3f(.11,.246,.34)*(.73+.59*light);
    let low=vec3f(.09,.165,.175);
    let gradient=mix(mist,select(low,high,h>0.),1.-exp(-abs(h)*2.46));
    return gradient+vec3f(.46,.29,.12)*pow(light,7.);
}

// A CSG difference whose interior follows the grain of the buried fold.
// Mirrors Island::de. Both subtrees are evaluated just once per march step.
fn rounded_max(a:f32,b:f32)->f32{
    let h=max(0.,LIP-abs(a-b));
    return max(a,b)+h*h*(.25/LIP);
}
// march_scene returns from the map evaluation that satisfies its hit
// threshold. Save the uncut distance there for the inlay on that face.
var<private> lastStone:f32;
fn de_scene(p:vec4f)->f32{
    let stone=de_stone(p);
    lastStone=stone;
    if GALLERY {return stone;}
    let cut=de_cuts(p);
    return rounded_max(stone,rounded_max(-cut,-mix(cut,stone,RELIEF)));
}

fn normal(p:vec3f,h:f32)->vec3f{
    let k=vec2f(1.,-1.);
    let n=k.xyy*map(p+k.xyy*h)+k.yyx*map(p+k.yyx*h)
         +k.yxy*map(p+k.yxy*h)+k.xxx*map(p+k.xxx*h);
    return n*inverseSqrt(max(1.e-20,dot(n,n)));
}
fn visibility(p:vec3f,n:vec3f,light:vec3f,h:f32)->f32{
    if TEST_SHADOWS {return 1.;}
    var t=h*3.;
    var v=1.;
    let start=p+n*h*2.;
    for(var i=0;i<18;i++){
        let d=map(start+light*t);
        v=min(v,10.*d/t);
        t+=max(d,h);
        if v<.02 || t>2.8 {break;}
    }
    return clamp(v,0.,1.);
}

fn surface(k:u32,p:vec3f,rd:vec3f,t:f32,sun:vec3f,steps:f32,stoneAtHit:f32)->vec3f{
    let h=max(.000018,t*f.up.w*.77);
    if SIROCCO {
        let n=normal(p,max(.00010,h*.85));
        return sand_surface(p,n,rd,max(h,t*f.forward.w*.6),sun,h);
    }
    let n=normal(p,h*1.65);
    // Only the first folds set the pigment. The full orbit contains
    // subpixel features that otherwise glitter with every camera movement.
    let count=params[9].x;
    params[9].x=select(4.,min(3.,count),TERRAIN);
    let orbit=col_stone(vec4f(p,1.)).xyz;
    params[9].x=count;
    let pigment=dot(orbit,vec3f(.7,.47,.58));
    let grain=noise(p.xz*12.+p.y*6.);
    let vein=.5+.5*cos(pigment*5.87+.73*p.y+.3*grain);
    let mineral=smoothstep(.04,.96,vein);
    var base=mix(moss[k],stone[k],.105+.73*mineral+.125*abs(n.y))*(.92+.12*grain);
    // Deposit a few thin strata along the folded shape. Attenuate each
    // octave before it becomes smaller than the ray footprint.
    let footprint=max(h,t*f.forward.w*.77);
    var speck=0.;
    var sand=0.;
    if footprint<.0012 {speck=dust(p*432.)*(1.-smoothstep(.00035,.0012,footprint));}
    if footprint<.00034 {sand=dust(p*1480.)*(1.-smoothstep(.00009,.00034,footprint));}
    let tooth=speck+.67*sand;
    let layer=vec3f(1.04,1.3,1.6)*pigment+p*vec3f(.37,2.1,.4)+.17*grain;
    let thread=.5+.5*cos(layer.y*34.+1.8*sin(layer.x*5.)+.72*tooth);
    // Mean of ((1 + cos(x))/2)^n is binomial(2n,n) / 4^n.
    let ribbon=stripe(pow(thread,7.),.20947,vec2f(.0004,.0032),h,footprint);
    let shell=smoothstep(.03,.34,vein)*(1.-smoothstep(.5,.91,vein));
    // On Bloom, the lower terraces collect verdigris. Fine streaks of
    // opal follow the tide line, with the peaks left in the sun.
    if !GALLERY && k==1u {
        let pool=length(p)-3.30+.032*grain+.0011*tooth+.033*mineral;
        let water=1.-smoothstep(-.14,.20,pool);
        let tide=pool*143.+2.*grain+.51*tooth+.82*dust(p*95.);
        let ridge=.5+.5*cos(tide+.46*sin(tide*2.7));
        let seam=stripe(pow(ridge,6.),.22559,vec2f(.001,.004),h,footprint)
                 *(1.-smoothstep(.0,.3,abs(pool)));
        let coral=mix(vec3f(.125,.042,.022),vec3f(.93,.52,.245),mineral);
        let teal=mix(vec3f(.009,.039,.061),vec3f(.063,.275,.232),mineral);
        base=mix(coral,teal,water);
        base=mix(base,vec3f(.95,.83,.57),.24*seam);
    }
    if GALLERY {
        let r=length(p);
        let shade=.19+.68*mineral+.1*grain;
        if k==0u {
            let gold=select(vec3f(.046,.45,.52),vec3f(.98,.51,.14),abs(length(p.xy-vec2f(.935,0.))-1.87)<.78 && abs(p.z)<.78);
            base=mix(gold,vec3f(.96,.85,.58),.45*shade);
        } else if k==1u {
            let edge=smoothstep(3.42,3.79,r+.035*grain);
            base=mix(mix(vec3f(.05,.008,.037),vec3f(.61,.092,.084),shade),
                     vec3f(.92,.5,.18),edge);
        } else if k==2u {
            let cold=smoothstep(1.8,3.36,r);
            base=mix(vec3f(1.,.32,.08),mix(vec3f(.004,.04,.16),vec3f(.29,.69,.97),shade*shade),cold);
        } else {
            base=mix(vec3f(.13,.006,.136),vec3f(1.,.32,.08),shade);
        }
    }
    if TERRAIN {
        let r=length(p);
        let rise=smoothstep(3.21,3.69,r);
        let face=clamp(dot(n,p/r),0.,1.);
        let colour=clamp(.68*rise+.22*face+.1*mineral,0.,1.);
        if k==0u {
            base=mix(vec3f(.003,.011,.036),vec3f(.02,.33,.31),smoothstep(.31,.60,colour));
            base=mix(base,vec3f(.84,.72,.44),smoothstep(.72,.93,colour));
        } else if k==1u {
            base=mix(vec3f(.065,.009,.021),vec3f(.77,.175,.038),colour);
            base=mix(base,vec3f(1.,.72,.35),smoothstep(.57,.93,colour));
        } else if k==2u {
            base=mix(vec3f(.02,.003,.055),vec3f(.84,.105,.15),colour*colour);
            base=mix(base,vec3f(.88,.52,.21),smoothstep(.66,.93,colour));
        } else {
            base=mix(vec3f(.022,.014,.11),vec3f(.055,.105,.46),colour);
            base=mix(base,vec3f(.63,.89,1.),smoothstep(.56,.94,colour));
        }
    }
    if VOYAGE!=0u {
        // Pigments follow physical height, creases, and local orientation.
        let id=(max(1u,VOYAGE)-1u)*4u+k;
        let r=length(p);
        let edge=abs(dot(n,p/max(r,.001)));
        let facet=dot(abs(n),vec3f(.28,.44,.17));
        var s=.45+.21*facet+.16*mineral+.06*grain;
        var dark=vec3f(.008,.04,.055);
        var light=vec3f(.1,.79,.52);
        var accent=vec3f(1.,.75,.28);
        switch id {
            case 0u: {
                s+=.18*sin(5.*r+2.*p.y);
                if abs(length(p.xz)-2.08)<.33 && abs(p.y)<.33 {light=vec3f(.96,.43,.09);}
            }
            case 1u: {
                dark=vec3f(.086,.009,.025); light=vec3f(.95,.29,.03);
                s=.26+.57*smoothstep(3.30,3.54,r)+.095*grain+.09*edge;
            }
            case 2u: {
                dark=vec3f(.028,.004,.12); light=vec3f(.6,.11,.67); accent=vec3f(1.,.61,.64);
                s=.17+.59*smoothstep(2.85,4.05,r)+.15*edge;
            }
            case 3u: {
                dark=vec3f(.02,.012,.057);light=vec3f(.16,.47,.74);accent=vec3f(1.,.78,.53);
                s=.32+.5*abs(n.y)+.11*grain+.065*sin(r*21.);
            }
            case 4u: {
                light=vec3f(.05,.71,.67); accent=vec3f(1.,.58,.22);
                s+=.25*sin(8.*p.y+3.*r);
            }
            case 5u: {
                dark=vec3f(.017,.014,.042);light=vec3f(.52,.39,.20);accent=vec3f(.55,.94,1.);
                s=.12+.48*smoothstep(2.2,3.4,r)+.30*facet+.12*grain;
            }
            case 6u: {
                dark=vec3f(.006,.011,.13);light=vec3f(.16,.54,.91);accent=vec3f(.82,1.,1.);
                s+=.18*cos(6.*r);
            }
            case 7u: {
                dark=vec3f(.09,.002,.025);light=vec3f(.84,.07,.085);
                s=.16+.58*smoothstep(2.73,3.4,r)+.1*grain+.14*facet;
                if r<2.6 {s=.97;}
            }
            case 8u: {
                let v=normalize(p.xz);
                let d=vec2f(length(p.xz)-2.65,p.y);
                let strand=vec2f(dot(d,vec2f(v.x*v.x-v.y*v.y,-2.*v.x*v.y)),dot(d,vec2f(2.*v.x*v.y,v.x*v.x-v.y*v.y)));
                light=select(vec3f(.05,.56,.63),vec3f(.93,.12,.19),strand.y>.0);
                if strand.x>.18 {light=vec3f(1.,.53,.042);}
                s+=.085*cos(r*10.);
            }
            case 9u: {
                dark=vec3f(.033,.008,.032);light=vec3f(.79,.23,.038);
                s=.47+.12*grain+.31*edge;
                if r<2.5 {light=vec3f(.02,.46,.74);}
            }
            case 10u: {
                dark=vec3f(.002,.026,.046);light=vec3f(.045,.6,.47);
                s=.1+.75*smoothstep(3.075,3.268,r)+.09*edge;
            }
            default: {
                dark=vec3f(.024,.009,.068);light=vec3f(.38,.22,.85);accent=vec3f(.84,.74,1.);
                s+=.23*sin(4.*r);
            }
        }
        base=mix(dark,light,smoothstep(.19,.89,s));
        base=mix(base,accent,smoothstep(.77,1.,s));
    }
    let lamp=f.pearl.xyz-f.worlds[k].sphere.xyz-p;
    let dist=length(lamp);
    let polyp=length(p);
    // On the exposed faces the colour still comes from the original orbit.
    // Grain runs through the lip. A narrow, polished edge catches the light.
    let buried=max(0.,-stoneAtHit);
    let inside=smoothstep(0.,max(.5*LIP,2.1*h),buried);
    let polish=inside*exp(-buried*130.);
    let fibre=.5+.5*cos(pigment*6.+1.8*grain+buried*91.);
    let jade=core[k]*(.82+.6*grain);
    let band=smoothstep(.34,.98,fibre)*.57+.12*grain;
    let interior=mix(jade,stone[k],band);
    let albedo=mix(base,interior,inside)*(.83+.34*tooth+.34*grain);
    let line=ribbon*(.1+.85*shell)*(.3+.7*grain);
    let fleck=smoothstep(.15,.43,speck+.26*sand);
    var nacre=mix(albedo,mix(stone[k],vec3f(.94,.88,.68),.66),.54*line+.115*fleck);

    if TERRAIN || VOYAGE!=0u {nacre=base*(.95+.09*grain+.11*tooth);}
    // Occlusion at three physical scales plus the local convergence rate.
    let a=max(.006,4.*h);
    var occ=1.;
    if !TEST_OCCLUSION {
        occ=clamp(.39*map(p+n*a)/a+.33*map(p+n*a*4.)/(4.*a)+.28*map(p+n*a*16.)/(16.*a),0.,1.);
    }
    var ao=pow(.05+.95*occ,2.4)*exp(-.012*steps);
    if TERRAIN || VOYAGE!=0u {ao=pow(.14+.86*occ,1.7)*exp(-.006*steps);}
    let facing=max(0.,dot(n,sun));
    var shadow=0.;
    if facing>.001 {shadow=visibility(p,n,sun,h);}
    let r=f.pearl.w;
    let along=dot(lamp,sun);
    var beam=along>0.;
    var spreadAngle=.135;
    var hemi=mix(vec3f(.13,.105,.17),vec3f(.28,.50,.92),n.y*.5+.5);
    var warm=vec3f(1.,.86,.68)*1.59;
    if FLIGHT {
        let world=f.worlds[k].sphere.xyz+p;
        let to=f.star.xyz-world;
        let radial=p/max(.0001,polyp);
        let daylight=smoothstep(-.26,.15,dot(radial,sun));
        var direct=irradiance(to);
        if GALLERY {direct=clamp(direct,.92,1.52);}
        beam=beam && along<length(to)-f.star.w;
        spreadAngle=f.star.w*inverseSqrt(max(.001,dot(to,to)-f.star.w*f.star.w));
        if (u32(f.light.x)&(1u<<k))!=0u {
            let transmission=eclipse(world,k);
            direct*=transmission;
            // The residual glow in a total eclipse has no direct beam.
            beam=beam && transmission==1.;
        }
        // Keep hollow airless structures open to direct illumination.
        let open=select(daylight,1.,air_radius(k)==0.);
        warm=vec3f(1.7,1.53,1.34)*sunlight(k,p,sun)*direct*open;
        hemi=mix(vec3f(.09,.079,.084),vec3f(.25,.39,.59),dot(radial,n)*.5+.5)
               *(.08+daylight*min(1.65,direct)*select(.27,.96,air_radius(k)>0.));
    }
    // Only the visible direct beam can be intercepted by the hull.
    // The projected solar disk widens with distance from the receiver.
    if !TEST_SHADOWS && shadow>0. && r>0. && beam {
        let across=length(lamp-sun*along);
        let penumbra=spreadAngle*along+h;
        let cover=1.-smoothstep(r-penumbra,r+penumbra,across);
        let ratio=min(1.,r/penumbra);
        shadow*=1.-cover*ratio*ratio;
    }
    if SAND && k==1u {
        return sand_surface(p,n,rd,footprint,warm*facing*shadow,ao);
    }
    if GALLERY {hemi+=vec3f(.119,.15,.23);}
    if TERRAIN || VOYAGE!=0u {
        hemi+=vec3f(.12,.12,.17);
        warm*=.74;
        let fill=normalize(-rd+vec3f(-.35,.67,.23));
        hemi+=max(0.,dot(fill,n))*vec3f(.48,.44,.47);
    }
    let diffuse=(hemi*ao+warm*facing*shadow*(.26+.74*ao));
    let point=fire[k]*(.5+.5*dot(n,-p/max(.0001,polyp)))*.21/(.33+polyp*polyp);
    var c=nacre*(diffuse+point+.044);
    if GALLERY && !TERRAIN && VOYAGE==0u && k==3u {
        let ember=1.-smoothstep(.42,1.43,length(vec2f(length(p.xz)-2.47,p.y)));
        c+=ember*ember*vec3f(1.1,.145,.012);
    }
    let fres=pow(1.-clamp(dot(n,-rd),0.,1.),3.);
    let gloss=pow(max(0.,dot(reflect(rd,n),sun)),34.)*(1.+tooth*.6);
    c+=warm*shadow*gloss*(.10+.17*inside)+hemi*ao*fres*(.086+.19*polish);
    c+=stone[k]*polish*.064;
    // Only the translucent survey marble has an inlay and a lamp.
    let awake=(u32(f.light.w)&(1u<<k))!=0u;
    let glint=pow(vein,15.)*(.25+.75*ao);
    let warmth=select(vec3f(.98,.65,.23),vec3f(.57,.84,.83),k==2u);
    c+=warmth*glint*select(0.,.16,awake);
    if FLIGHT {return c;}
    let inv=1./max(.000001,dist);
    let gap=r*inv;
    let incidence=max(0.,dot(n,lamp*inv));
    let bounce=vec3f(.22,.48,.5)*min(.35,4.*gap*gap)*max(.08,incidence);
    c+=nacre*bounce;
    let plane=length(lamp-sun*along)/(r+h);
    let rim=(plane-.72)*5.;
    if along>0. {
        c+=vec3f(1.,.61,.19)*exp(-rim*rim)*facing*shadow*smoothstep(.12,.52,gap)*.32;
    }

    // A touch picks out the same mineral seam from different viewpoints.
    let centre=length(f.touch.xyz-f.worlds[k].sphere.xyz-p);
    let spread=clamp(length(f.touch.xyz-f.eye.xyz),.04,3.);
    let front=centre/spread-(1.-f.touch.w)*.92;
    let echo=f.touch.w*exp(-front*front*55.);
    c+=warmth*echo*(.084+glint*.93+polish*.24);
    c+=vec3f(.98,.48,.12)*albedo*min(1.4,gap*gap*5.)*incidence*f.light.z;
    let haze=1.-exp(-.053*t-.003*t*t);
    return mix(c,sky(rd,sun),haze);
}
// Only rays on the marble pay for a second, coarser terrain intersection.
// Near objects appear in the glaze and block the sky on the facing side.
fn reflection(origin:vec3f, rd:vec3f, sun:vec3f)->vec3f{
    let air=sky(rd,sun);
    for(var i=0u;i<N;i++){
        let body=f.worlds[i].sphere;
        if SIROCCO && i!=1u {continue;}
        let local=origin-body.xyz;
        let flight=FLIGHT;
        let dist=length(local);
        if dist>body.w+select(1.,5.,flight) {continue;}
        let start=select(0.,max(0.,dist-body.w),flight);
        params=f.worlds[i].slots;
        let stop=select(min(2.,f.pearl.w*68.),dist+2.,flight);
        let hit=march_scene(local,rd,start,.012,stop,26);
        if hit.hit {
            let at=local+rd*hit.t;
            let n=normal(at,max(f.pearl.w*.075,hit.t*.034));
            if SIROCCO {return vec3f(.49,.215,.084)*(.21+.65*max(0.,dot(n,sun)));}
            let rock=mix(moss[i],stone[i],.45+.35*max(0.,n.y));
            let lit=rock*(.17+.65*max(0.,dot(n,sun)));
            if flight {
                return mix(lit,air,smoothstep(7.,9.5,dist));
            }
            return mix(lit,air,smoothstep(.55*stop,stop,hit.t));
        }
    }
    return air;
}
fn ball(rd:vec3f,n:vec3f,sun:vec3f)->vec3f{
    let r=reflect(rd,n);
    let edge=1.-clamp(dot(n,-rd),0.,1.);
    let lat=n.y+.18*n.z+.08*n.x;
    var inlay=1.-smoothstep(.025,.056,abs(lat));
    for(var i=0u;i<4u;i++){
        if (u32(f.light.w)&(1u<<i))!=0u {
            let line=.13+.067*f32(i);
            inlay+=.64*(1.-smoothstep(.007,.028,abs(lat+line)));
        }
    }
    let band=noise((n.xy+.1*n.z)*3.6);
    let polar=smoothstep(.71,.74,abs(lat));
    let glaze=mix(vec3f(.003,.031,.038),vec3f(.026,.135,.144),band);
    // A warm pearl is the visual cue that the marble can enter matter.
    let copper=mix(vec3f(.26,.061,.018),vec3f(.79,.40,.10),band);
    let shell=mix(glaze,copper,f.light.z);
    inlay+=f.light.z*.85*(polar-smoothstep(.76,.79,abs(lat)));
    let metal=vec3f(.84,.63,.31);
    let pigment=mix(shell,metal,inlay);
    let key=.24+max(0.,dot(n,sun))+f.light.z*.19*max(0.,n.y+.2);
    let gleam=pow(max(0.,dot(r,sun)),126.);
    let env=reflection(f.pearl.xyz+n*f.pearl.w,r,sun);
    return pigment*key+env*(.134+.14*f.light.z+.62*pow(edge,3.))+vec3f(2.4,2.,1.5)*gleam+vec3f(.19,.16,.12)*pow(edge,4.);
}
fn film(c:vec3f)->vec3f{
    let x=max(c*.74,vec3f(0.));
    return pow(clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),vec3f(0.),vec3f(1.)),vec3f(.4545));
}

// Kind 0..N-1 is a planet, N the ship, N+1 the sky, N+2 the star.
struct Hit { t:f32, kind:u32, steps:f32, stone:f32, glass:bool }
fn direction(uv:vec2f)->vec3f{
    return normalize(f.forward.xyz*f.eye.w+f.right.xyz*(uv.x*f.right.w)+f.up.xyz*uv.y);
}
fn primary(rd:vec3f)->Hit{
    let ro=f.eye.xyz;
    let flight=FLIGHT;
    let angle=f.up.w*select(.56,.28,TERRAIN || SIROCCO);
    let limit=select(MAX_DIST,4096.,flight);
    var nearest=limit;
    var selected=N+1u;
    var steps=0.;
    var stoneAtHit=0.;
    var glass=false;
    let marble=ray_sphere_clip(ro,rd,f.pearl.xyz,max(.00001,f.pearl.w));
    if f.pearl.w>0. && marble.x>0. && marble.x<marble.y {
        // Rays through both panes still see the real scene behind the ship.
        if flight {glass=throughOrb(rd,marble.xy);}
        if !glass {
            nearest=marble.x;
            selected=N;
        }
    }
    for(var i=0u;i<N;i++){
        let body=f.worlds[i].sphere;
        if SIROCCO && i!=1u {continue;}
        let range=clip_body(ro,rd,body.xyz,body.w+.01);
        let end=min(nearest,range.y);
        if range.x>=end {continue;}
        if TEST_BOUNDS {
            nearest=range.x;
            selected=i;
            continue;
        }
        params=f.worlds[i].slots;
        var hit=march_scene(ro-body.xyz,rd,range.x,angle,end,156);
        if (TERRAIN || SIROCCO) && !hit.hit && hit.iters==155 {
            // Grazing several compressed layers can exhaust the march.
            // If we have a sign bracket, refine a real crossing instead
            // of allowing stars to shine through the planet's solid core.
            let origin=ro-body.xyz;
            var lo=hit.t;
            var hi=min(end,-dot(origin,rd));
            if hi>lo && map(origin+hi*rd)<0. {
                for(var j=0;j<20;j++){
                    let mid=(lo+hi)*.5;
                    if map(origin+mid*rd)>0. {lo=mid;} else {hi=mid;}
                    if hi-lo<max(.00001,angle*hi) {break;}
                }
                hit=MarchResult(lo,true,155);
                lastStone=0.;
            }
        }
        if hit.hit && hit.t<nearest {
            nearest=hit.t;
            selected=i;
            steps=f32(hit.iters);
            stoneAtHit=lastStone;
        }
    }
    return Hit(nearest,selected,steps,stoneAtHit,glass);
}
struct Painted { colour:vec3f, t:f32, kind:u32 }
fn illuminate(rd:vec3f,uv:vec2f,pixel:vec2f,hullLight:f32,hit:Hit)->Painted {
    let flight=FLIGHT;
    let ro=f.eye.xyz;
    let limit=select(MAX_DIST,4096.,flight);
    var nearest=hit.t;
    var selected=hit.kind;
    let steps=hit.steps;
    let stoneAtHit=hit.stone;
    var sun=normalize(vec3f(sin(f.light.x),.6+.34*sin(f.light.x),-cos(f.light.x)));
    if flight{sun=normalize(f.star.xyz+1e-8);}
    var result=vec3f(0.);
    if selected==N {
        let n=normalize(ro+rd*nearest-f.pearl.xyz);
        if PAINT_HULL {result=hull(rd,n,sun,hullLight);}
        if !flight {result=ball(rd,n,sun);}
    }
    var gas=vec4f(0.,0.,0.,1.);
    if flight {
        let stellar=stellar_ray(rd,nearest);
        if stellar.depth<nearest {result=stellar.light;nearest=stellar.depth;selected=N+2u;}
        else {gas=vec4f(stellar.light,stellar.transmission);}
    }
    if selected<N {
        if flight {sun=normalize(f.star.xyz-rd*nearest+1e-8);}
        params=f.worlds[selected].slots;
        result=surface(selected,ro-f.worlds[selected].sphere.xyz+rd*nearest,rd,nearest,sun,steps,stoneAtHit);
    } else if nearest>=limit {
        result=sky(rd,sun);
    }
    // Analytic light sources, occluded by the marched surface.
    for(var i=0u;i<N;i++){
        if SIROCCO {break;}
        let to=f.worlds[i].sphere.xyz-ro;
        let t=dot(rd,to);
        if t<0. || t>nearest+.08 {continue;}
        let d=length(to-t*rd);
        let lit=(u32(f.light.w)&(1u<<i))!=0u;
        let color=select(fire[i],vec3f(.25,.68,.57),lit);
        result+=color*(.002/(.002+d*d)+exp(-abs(d-.18)*240.)*.28);
        result+=vec3f(.93,.85,.67)*(1.-smoothstep(.072,.083,d));
        result+=color*f.light.y*exp(-abs(d-.18-(1.-f.light.y)*.65)*86.);
    }
    if flight {
        result=atmosphere(rd,nearest,result*gas.w+gas.xyz+corona(rd,nearest));
        if PAINT_HULL && hit.glass {
            let t=ray_sphere_clip(ro,rd,f.pearl.xyz,f.pearl.w).x;
            if t<nearest {
                let n=normalize(rd*t-f.pearl.xyz);
                result=glazing(result*.77,rd,n,horizon(reflect(rd,n),f.horizonUp.xyz));
                nearest=t;
                selected=N;
            }
        }
        if PAINT_HULL && f.pearl.w>0. {
            result=drive(rd,nearest,result);
            if f.airflow.w>.035 {result+=entry(rd,nearest);}
        }
    }
    let colour=film(result*(1.-.042*dot(uv,uv)))+(hash(pixel)-.5)*.009;
    return Painted(colour,nearest,selected);
}
@fragment fn fragment(in:Screen)->@location(0) vec4f{
    let rd=direction(in.uv);
    let ro=f.eye.xyz;
    let hit=primary(rd);
    let nearest=hit.t;
    let steps=hit.steps;
    let selected=hit.kind;
    // Geometry-only passes write depth and iteration count so the
    // optimizer must keep the actual hits. Ship silhouette still clips
    // those rays. All lighting, hull paint and solar detail are unused.
    if GEOMETRY_ONLY {
        if TEST_NORMALS && selected<N {
            params=f.worlds[selected].slots;
            let p=ro-f.worlds[selected].sphere.xyz+rd*nearest;
            let h=max(.000018,nearest*f.up.w*.77);
            return vec4f(.5+.5*normal(p,h*1.65),1.);
        }
        return vec4f(1./(1.+nearest),steps/156.,f32(selected)/f32(N),1.);
    }
    return vec4f(illuminate(rd,in.uv,in.clip.xy,in.hullLight,hit).colour,1.);
}
