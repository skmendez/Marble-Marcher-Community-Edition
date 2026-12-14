// At this scale aerial perspective is as important as the silhouette.
// Keep the highest contrast on the closest slips and on the rim of the gate.
fn sand_surface(p:vec3f,n:vec3f,rd:vec3f,pixel:f32,sun:vec3f,h:f32)->vec3f {
    let up=normalize(p);
    let dune=sample_dune(p);
    let local=p-vec3f(0.,45.,0.);

    let horizon=dot(up,sun);
    let day=smoothstep(-.09,.22,horizon);
    let facing=max(0.,dot(n,sun));
    var shadow=0.;
    let eps=max(h,.00012);
    if horizon>-.05 && facing>0. {
        shadow=visibility(p,n,sun,eps);
        let lamp=f.pearl.xyz-f.worlds[1].sphere.xyz-p;
        let along=dot(lamp,sun);
        if along>0. && f.pearl.w>0. {
            let width=along*.034+eps;
            let cover=1.-smoothstep(f.pearl.w-width,f.pearl.w+width,length(lamp-along*sun));
            shadow*=1.-cover*min(1.,f.pearl.w*f.pearl.w/(width*width));
        }
    }
    let reach=max(.015,pixel*2.);
    let occlusion=clamp(.65*map(p+n*reach)/reach+.35*map(p+n*reach*6.)/(6.*reach),0.,1.);
    let dusk=clamp(.65+.35*dot(n,normalize(vec3f(.73,.02,.69))),0.,1.);
    let ambient=mix(vec3f(.038,.062,.131)*dusk,vec3f(.17,.21,.33),day)*(.19+.81*occlusion);
    let beam=vec3f(2.40,1.84,1.17)*shadow*facing*day;
    let spec=pow(max(0.,dot(n,normalize(sun-rd))),48.)*shadow*day;
    if PRACTICE {
        // Keep the circuit flat-coloured, including its banks and markings.
        let ship=f.pearl.xyz-f.worlds[1].sphere.xyz;
        let shade=.27+.73*smoothstep(.017,.048,distance(ship,p));
        let m=local*100.;
        if abs(m.x)<280. && abs(m.z)<600. && de_course(vec4f(local,1.))<dune.distance {
            let r=length(vec2f(m.x,max(abs(m.z)-315.,0.)));
            var albedo=vec3f(.47,.59,.63);
            if r>190. {albedo=vec3f(.08,.34,.43);}
            if abs(r-190.)<1.6 || abs(r-101.)<2. || r>267. { albedo=vec3f(.94,.83,.62); }
            if abs(m.x)<65. && r<129. {albedo=vec3f(.84,.72,.52);}
            if abs(m.x-136.)<14. && abs(m.z)<250. && m.y>48.05 {
                albedo=vec3f(.15,.43,.48);
            }
            // Spaced distance marks keep speed visible along the banks.
            let around=select(abs(m.z),315.+178.*atan2(abs(m.z)-315.,abs(m.x)),abs(m.z)>315.);
            let mark=abs(fract(around/26.+.5)-.5);
            if mark<.063 && (abs(r-186.)<3. || abs(r-153.)<3.) {albedo=vec3f(.97,.90,.72);}
            let posts=abs(m.z)<280. && abs(abs(abs(m.x)-163.)-51.)<1.8 && abs(fract(m.z/65.+.5)-.5)<.027;
            let pylons=min(length(m.xz+vec2f(181.,0.)),length(vec2f(m.x+162.,abs(m.z)-210.)))<4.8;
            let hoop=abs(m.x)<35. && abs(m.z-43.)<2.;
            if posts || pylons || hoop {
                albedo=vec3f(1.08,.14,.046);
                if m.y>62. || hoop {albedo=vec3f(1.,.49,.08);}
            }
            let fill=vec3f(.19,.20,.25)*(.6+.4*n.y);
            return (albedo*(fill+ambient+beam)+.06*spec)*shade;
        }
        return windblown_sand(p,dune,n,rd,pixel,sun,ambient,beam,spec)*shade;
    }
    let stone=precinct(local);
    if CROSSING && de_course(vec4f(local,1.))<min(stone,dune.distance) {
        return crossing_stone(local,n,ambient,beam,spec,pixel);
    }
    if stone<dune.distance {
        let fleck=dust(local*34.);
        var tile=local-vec3f(0.,.595,0.);
        let post=abs(local.z)>.38;
        for(var i=0;i<2;i++){
            if abs(tile.x)>.8 {
                tile=vec3f(abs(tile.x)-1.235,tile.y+.305,tile.z-.18)*1.92;
            }
        }
        let radius=length(tile.xy);
        let edge=abs(radius-.486);
        let inlay=smoothstep(.092,.098,abs(tile.z))*(1.-smoothstep(.485,.490,radius));
        let brass=vec3f(.68,.30,.043);
        let limestone=vec3f(.81,.573,.326)*(.95+.14*fleck);
        let glaze=vec3f(.015,.133,.188)*(.92+.26*fleck);
        var base=limestone;
        var metal=0.;
        let u=abs(tile.x);
        if post {
            let collar=abs(local.y-.405);
            let rib=abs(abs(local.x)-.42);
            let seam=abs(fract(local.y*23.+.5)-.5);
            base=mix(limestone,glaze,smoothstep(.27,.29,local.y));
            base*=.74+.26*smoothstep(.0,.08,seam);
            metal=max(1.-smoothstep(.005,.007,collar),smoothstep(.468,.474,local.y));
            metal=max(metal,(1.-smoothstep(.002,.004,rib))*smoothstep(.185,.3,local.y));
        }else{
            let inset=1.-smoothstep(.038,.038+pixel,abs(radius-.551));
            let flute=1.-smoothstep(.023,.026,abs(u-.686));
            base=mix(base,glaze,max(inset,flute));
            metal=max(inlay,1.-smoothstep(.009,.009+pixel,abs(radius-.606)));
            metal=max(metal,step(.75,tile.y));
            let markers=abs(fract(atan2(tile.x,tile.y)*10.1859+.5)-.5);
            metal=max(metal,(1.-smoothstep(.06,.11,markers))*(1.-smoothstep(.008,.010,edge)));
            let grout=abs(fract(tile.y*7.+.5)-.5);
            base*=1.-.33*(1.-smoothstep(.008,.015+pixel*3.,grout))*(1.-smoothstep(.003,.019,pixel));
        }
        let bounce=smoothstep(-.9,.85,dot(n,normalize(vec3f(.7,.47,.4))));
        base=mix(base,brass,metal);
        let relief=clamp(.64+dot(n,normalize(vec3f(-.68,.7,.21)))*.74,.1,1.4);
        let fill=vec3f(.085,.124,.197)+vec3f(.48,.33,.23)*bounce*relief+vec3f(.26,.14,.08)*metal;
        var colour=base*(fill*(.14+.86*occlusion)+beam)+vec3f(1.4,.95,.4)*spec*(.08+.91*metal);
        if CROSSING && abs(local.x)<.65 && !post && f.light.z>2.5 {
            colour+=vec3f(2.1,1.1,.35)*(metal*.8+exp(-abs(radius-.455)*33.));
        }
        return colour;
    }
    return windblown_sand(p,dune,n,rd,pixel,sun,ambient,beam,spec);
}

// The two ridges cross. Blend their relief by each ridge's contribution
// to the smooth maximum, never their angles or wrapped coordinates.
fn windblown_sand(p:vec3f,dune:Dune,n:vec3f,rd:vec3f,pixel:f32,sun:vec3f,
                   ambient:vec3f,beam:vec3f,spec:f32)->vec3f {
    let up=normalize(p);
    let q=up*45.;
    let primary=clamp(.5+(dune.heights.x-dune.heights.y)*(.5/.055),0.,1.);
    let weights=vec2f(primary,1.-primary);
    // Each profile peaks at .66 turns. Beyond the crest, dry sand
    // slides down the steep face and leaves a quieter, darker slope.
    let ridge=fract(dune.cycles-.16)-.5;
    let lee=smoothstep(vec2f(-.015),vec2f(.048),ridge)*
           (1.-smoothstep(vec2f(.24),vec2f(.44),ridge));
    let slip=dot(weights,lee);
    let lip=dot(weights,1.-smoothstep(vec2f(.002),vec2f(.064),abs(ridge)));
    let height=smoothstep(-.26,.32,length(p)-45.);
    let banks=dust(q*2.7);
    let warm=mix(vec3f(.54,.137,.052),vec3f(1.07,.53,.215),
                 clamp(.24+.53*height+.45*lip+.41*banks-.28*slip,0.,1.));

    // Estimate a pixel's extent along the surface, including foreshortening.
    // Avoid screen-space derivatives across unrelated ray hits.
    let cosine=clamp(-dot(rd,n),0.,1.);
    let span=2.5*pixel/max(.09,cosine);
    var detail=1.;
    if span<.010 {
        let variation=dust(q*12.7);
        let eddy=dust(q*34.);
        let warp=2.1*banks+1.82*variation+.66*eddy;
        // Whole numbers of ripples per parent wave keep both phase seams
        // continuous as the planet turns through its wind cycle.
        let wave=sin(6.2831853*fract(dune.cycles*vec2f(142.,112.)+warp));
        let fine=sin(6.2831853*fract(dune.cycles*vec2f(184.,146.)+warp+variation));
        // Slight differences in spacing let individual ripples fork.
        let roll=mix(wave,fine,smoothstep(-.16,.33,eddy-.7*variation));
        let ripple=roll+.32*(1.-2.*roll*roll)*(1.-smoothstep(.001,.003,span));
        let light=abs(dot(sun,vec3f(.8,0.,.6)));
        let relief=dot(weights*(1.-.84*lee),ripple);
        let strength=(.066+.165*light)*smoothstep(-.38,.13,variation+.42*eddy);
        let lit=smoothstep(0.,.56,beam.x);
        detail+=strength*relief*(.5+.5*lit)*(1.-smoothstep(.0015,.006,span));
        detail+=(.19*variation+.09*eddy)*(1.-smoothstep(.005,.010,span));
    }
    if span<.002 {
        let grains=dust(q*1118.);
        let glint=.56*smoothstep(.31,.49,grains)*min(1.,beam.x);
        detail+=(.39*grains+glint)*(1.-smoothstep(.0004,.002,span));
    }
    let rim=pow(1.-cosine,4.);
    let day=smoothstep(-.09,.22,dot(up,sun));
    let fill=vec3f(.137,.132,.21)*day;
    return warm*detail*(ambient+fill+beam)+vec3f(1.,.72,.44)*(.065*spec+.10*rim*day)
         + vec3f(.014,.028,.063)*(1.-day);
}
fn sand_air(d:vec3f,t:f32,incoming:vec3f)->vec3f {
    let centre=f.worlds[1].sphere.xyz;
    let span=clip_body(vec3f(0.),d,centre,48.4);
    let ds=(min(span.y,t)-span.x)/10.;
    if ds<=0. {return incoming;}
    let sun=normalize(f.star.xyz-centre);
    let cosine=max(0.,dot(d,sun));
    let forward=pow(cosine,14.)+pow(cosine,120.)*1.4;
    var total=vec3f(0.);
    var trans=1.;
    for(var i=0;i<10;i++){
        let q=d*(span.x+(f32(i)+.5)*ds)-centre;
        let h=length(q);
        let alt=max(0.,h-45.);
        let density=exp(-alt*1.06)*smoothstep(0.,1.35,48.4-h);
        let haze=exp(-alt*3.6);
        let a=exp(-ds*(.115*density+.055*haze));
        let mu=dot(q/h,sun);
        let day=smoothstep(-.17,.23,mu);
        let blue=mix(vec3f(.052,.230,.49),vec3f(.26,.65,.92),density);
        let dustLight=vec3f(1.65,.85,.39)+vec3f(.89,.38,.099)*forward;
        let sky=mix(vec3f(.014,.019,.058),mix(blue,dustLight,clamp(.66*haze+.23*forward,0.,1.)),day);
        total+=trans*(1.-a)*sky;
        trans*=a;
    }
    var light=incoming;
    if CROSSING {light=gate_light(centre,d,t,light);}
    return total+trans*light;
}
