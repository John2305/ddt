// Matte cubes in the light of a warm sun and a cool sky. Fire and contact
// shadows come from a small map of the field instead of separate lights, so
// their number does not matter.
import bevy_pbr::render::{
    mesh_functions,
    mesh_view_bindings::{globals, view},
    shadows::fetch_directional_shadow,
    view_transformations::position_world_to_clip,
};

struct Weather {
    // Toward the sun.
    sun: vec4<f32>,
    warm: vec4<f32>,
    sky: vec4<f32>,
    ground: vec4<f32>,
    // Corner of the map and one over its size.
    map: vec4<f32>,
    // Strength of the drifting shade of clouds, of the wind.
    air: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> weather: Weather;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var map_sampler: sampler;

struct Corner {
    @builtin(instance_index) instance: u32,
    @location(0) position: vec3<f32>,
    @location(1) facing: vec4<f32>,
    @location(2) tint: vec4<f32>,
    // Sky seen, own light halved, sway.
    @location(3) trait_: vec4<f32>,
}
struct Point {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec4<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tint: vec3<f32>,
    @location(3) sky: f32,
    @location(4) glow: f32,
    @location(5) gloss: f32,
    @location(6) local: vec4<f32>,
}

@vertex
fn vertex(in: Corner) -> Point {
    var out: Point;
    let place = mesh_functions::get_world_from_local(in.instance);
    var p = mesh_functions::mesh_position_local_to_world(place, vec4(in.position, 1.0));
    let gust = sin(globals.time * 1.1 + p.x * 0.6 + p.z * 0.35) + 0.5 * sin(globals.time * 2.7 + p.x * 1.7);
    p.x += in.trait_.z * weather.air.y * gust;
    out.world = p;
    out.position = position_world_to_clip(p.xyz);
    out.normal = mesh_functions::mesh_normal_local_to_world(in.facing.xyz, in.instance);
    out.tint = pow(in.tint.rgb, vec3(2.2));
    out.sky = in.trait_.x;
    out.local = vec4(in.position * 40.0, in.facing.w * 127.0);
    out.gloss = in.trait_.w;
    out.glow = in.trait_.y * 2.0;
    return out;
}

// A faint warped stratification in the soil and separate hewn stone blocks.
fn geology(p: vec3<f32>, base: vec3<f32>, kind: i32) -> vec3<f32> {
    let vein = sin(8.0 * p.y + 0.49 * sin(p.x * 2.9) + 0.65 * sin(p.x * 0.6));
    let speck = fract(52.9829189 * fract(dot(floor(p.xy*58.0),vec2(0.06711056,0.00583715))));
    if kind == 2 {
        let row = floor(p.y*2.6);
        let q = abs(fract(vec2(p.x*1.14+row*0.38, p.y*2.6))-0.5);
        let seam = smoothstep(0.435,0.49,max(q.x,q.y));
        return base * (1.2-0.56*seam+0.16*speck+0.12*vein);
    }
    return base * (0.93+0.13*vein+0.13*speck);
}
@fragment
fn fragment(in: Point) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let p = in.world;

    let kind = i32(round(in.local.w));
    if kind == -3 {
        let light = max(0.0, dot(n,weather.sun.xyz));
        let lum = sqrt(dot(in.tint,vec3(0.23,0.62,0.15)));
        let striae = 0.96 + 0.065*sin(67.0*p.y+42.0*p.x);
        return vec4(mix(vec3(0.09,0.1,0.14),vec3(0.74,0.72,0.75),lum)*striae*(0.62+light*0.68),1.0);
    }
    if kind == -2 {
        let rim=pow(1.0-abs(n.z),2.0);
        let lum=dot(in.tint,vec3(0.23,0.62,0.15));
        let shade=0.85+0.23*n.y;
        let body=mix(vec3(0.03,0.18,0.32),vec3(0.52,0.95,1.0),sqrt(lum));
        return vec4(shade*body+vec3(0.49,0.76,0.86)*rim,1.0);
    }
    if kind == -1 {
        let eye = vec3(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z);
        let softness = clamp(dot(n,eye),0.0,1.0);
        let noise=fract(52.9829189*fract(dot(in.position.xy,vec2(0.06711056,0.00583715))));
        if noise>0.18+0.72*softness {discard;}
        let cloud = mix(vec3(0.17,0.13,0.15),vec3(0.78,0.68,0.55),0.38+0.43*dot(n,weather.sun.xyz));
        return vec4(cloud,1.0);
    }
    if kind >= 6 {
        // Light the vault in the same projected plane as the sconces.
        let uv = (p.xy - vec2(0.0, p.z * 0.176327) - weather.map.xy)*weather.map.zw;
        let lamp = textureSampleLevel(map,map_sampler,vec2(clamp(uv.x,0.01,0.99)*0.5,uv.y),0.0).rgb;
        let edge = 0.21 + 0.31 * max(0.0, dot(n,weather.sun.xyz)) + 0.12*n.y;
        let bounce = weather.sky.rgb * (edge + 0.41);
        let light = lamp*(2.9+edge*1.8)/(1.0+max(0.0,-p.z-5.0)*0.14);
        let emissive = select(0.0, 0.31 + in.glow, kind == 7);
        let surface = in.tint * (bounce+light+emissive)*select(1.0,1.91,kind==8);
        let air = lamp*0.16*max(0.0,1.0+p.z*0.03);
        return vec4(surface+air,1.0);
    }
    if kind >= 3 {
        let shape = max(0.0, dot(n, weather.sun.xyz));
        let shade = vec3(0.57,0.69,0.85) + shape*vec3(0.85,0.74,0.57);
        let distance = clamp((-p.z-2.0)*0.009,0.018,0.28);
        let sunfleck=sin(2.5*p.x+sin(p.y*3.1))*sin(p.y*2.4+0.32*p.x);
        let air = mix(in.tint * shade * (0.96+sunfleck*0.25), vec3(0.57,0.78,0.74),distance);
        return vec4(select(air,in.tint,kind==3),1.0);
    }
    var sun = dot(n, weather.sun.xyz);
    if sun > 0.0 {
        let depth = dot(vec4(
            view.view_from_world[0].z,
            view.view_from_world[1].z,
            view.view_from_world[2].z,
            view.view_from_world[3].z,
        ), p);
        sun *= fetch_directional_shadow(0u, p, n, depth, in.position.xy);
        let t = globals.time * 0.06;
        let cloud = sin(p.x * 0.31 + t * 2.3) * sin(p.z * 0.27 - t * 1.7 + 0.8 * sin(p.x * 0.17 - t));
        sun *= 1.0 - weather.air.x * smoothstep(0.0, 0.7, cloud);
    } else {
        sun = 0.0;
    }

    // The left half of the map holds light and closeness, the right half the
    // shade below things in the air.
    let spot = (p.xy + n.xy * 0.02 - weather.map.xy) * weather.map.zw;
    let near = textureSampleLevel(map, map_sampler, vec2(clamp(spot.x, 0.01, 0.99) * 0.5, spot.y), 0.0);
    let close = 1.0 - 0.62 * near.a * (1.0 - smoothstep(0.05, 0.62, p.y));
    if n.y > 0.5 && abs(p.z) < 0.65 {
        let shade = textureSampleLevel(map, map_sampler, vec2(0.5 + clamp(spot.x, 0.01, 0.99) * 0.5, spot.y), 0.0).r;
        sun *= 1.0 - shade;
    }

    let fill = mix(weather.ground.rgb, weather.sky.rgb, 0.5 + 0.5 * n.y);
    let fire = near.rgb * 3.0 / (1.0 + 0.2 * abs(p.z));
    var light = weather.warm.rgb * sun + fill * in.sky * close + fire * (0.55 + 0.45 * in.sky);
    if in.glow > 0.0 {
        light = light * 0.35 + in.glow;
    }
    let eye = vec3(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z);
    let h = normalize(eye + weather.sun.xyz);
    let s = max(dot(n,h),0.0);
    let rim = pow(clamp(1.0-dot(eye,n),0.0,1.0),3.0);
    let sheen = in.gloss * (weather.warm.rgb * sun * (0.33*pow(s,41.0)+0.1*pow(s,9.0)) + weather.sky.rgb * rim * 0.22);
    if kind == 1 || kind == 2 {
        return vec4(geology(p.xyz,in.tint,kind) * (0.65*light+0.25),1.0);
    }
    if kind == -4 {
        // Only the surface facing the eye contributes. The prize and facial
        // features already wrote to depth in the opaque pass.
        if dot(n,eye) <= 0.0 { discard; }
        let wet = vec3(0.42,0.87,1.0) * (rim + 0.76*pow(s,56.0));
        return vec4(in.tint * (light+0.18) + wet + sheen, 0.45);
    }
    return vec4(in.tint * light + sheen, 1.0);
}
