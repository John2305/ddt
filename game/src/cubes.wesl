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
    // Bounce light and the share of pigment held by the second joker.
    ground: vec4<f32>,
    // Corner of the map and one over its size.
    map: vec4<f32>,
    // Clouds, wind, dungeon darkness, and the loss of colour at the table.
    air: vec4<f32>,
    // Centre of the hanging light, uncut felt height, linear colour and enable flag.
    pendant: vec4<f32>,
    lamplight: vec4<f32>,
    // Lit beacon, horizontal reach, deck level, current animation time.
    beacon: vec4<f32>,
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
    @location(7) grey: f32,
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
    out.grey = in.tint.a;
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
// Evaluate the wash on the plane through the brass shade. The sky, curtains
// and skyline are at different depths and slide at different rates.
fn card_room(in: Point, kind: i32, n: vec3<f32>) -> vec3<f32> {
    let eye = view.world_position;
    let at = weather.pendant.xyz;
    let delta = in.world.xyz - eye;
    let q = eye.xy - at.xy + delta.xy * ((at.z - eye.z) / delta.z);
    let below = q + vec2(0.0, 0.30);
    let r2 = dot(below, below);
    let down = max(-q.y, 0.0);
    let wash = exp(-0.021 * dot(q + vec2(0.0, 1.2), q + vec2(0.0, 1.2)));
    let bloom = exp(-0.19 * r2);
    let core = exp(-1.68 * r2);
    let rays = abs(vec3(abs(q.x)) - vec3(0.46) - down * vec3(0.16, 0.43, 0.68));
    let beam = 1.0 - smoothstep(0.0, 0.06 + 0.04 * down, min(rays.x, min(rays.y, rays.z)));
    let veil = 0.015 * beam * smoothstep(0.1, 1.0, down);
    let amber = weather.lamplight.rgb;
    let pool = amber * (wash * (0.077 + veil) + 0.19 * bloom) +
        mix(amber, vec3(1.0), 0.26) * (0.55 * core);
    if kind == 3 {
        return in.tint + pool;
    }
    let key = max(0.0, dot(n, weather.sun.xyz));
    let edge = pow(1.0 - abs(n.z), 2.0);
    let shade = 0.64 + 0.44 * key + 0.14 * n.y;
    if kind == 10 {
        return in.tint * (shade + 0.26 + 0.34 * in.glow) + pool * 0.68;
    }
    let spill = max(0.0, dot(n, normalize(at - in.world.xyz)));
    return in.tint * (shade + amber * wash * spill) + vec3(0.026 * edge)
        + pool * select(0.30, 0.89, in.world.z < at.z);
}

// The brass stitching, grain and diamond inlays are on the actual cut
// faces. They disappear with the supporting soil, including partial holes.
fn table_edge(p: vec3<f32>, tint: vec3<f32>) -> vec3<f32> {
    let depth = weather.pendant.w - p.y;
    let brass = vec3(0.9, 0.56, 0.18);
    let noise = fract(52.9829189 * fract(dot(floor(p.xy * 52.0), vec2(0.06711056, 0.00583715))));
    if depth < 0.38 {
        let seam = 1.0 - smoothstep(0.01, 0.024, abs(depth - 0.246));
        let stitch = 1.0 - smoothstep(0.14, 0.29, abs(fract(p.x * 6.4) - 0.5));
        let selvedge = 1.0 - smoothstep(0.006, 0.023, abs(depth - 0.137));
        return mix(tint * (0.64 + 0.23 * noise + selvedge), brass, 0.64 * seam * stitch);
    }
    if depth < 1.05 {
        let grain = sin(54.0 * depth + 1.2 * sin(2.0 * p.x + 3.0 * depth));
        let edge = abs(depth - 0.708);
        let trim = 1.0 - smoothstep(0.009, 0.028, abs(edge - 0.286));
        let pip = 1.0 - smoothstep(0.78, 1.08, abs(fract(p.x) - 0.5) * 11.5 + edge * 5.9);
        let wood = tint * (1.04 + 0.13 * grain + 0.24 * noise - 0.57 * smoothstep(0.27, 0.33, edge));
        return mix(wood, brass, 0.76 * pip + 0.35 * trim);
    }
    return tint * (0.91 + 0.16 * noise);
}

fn surface(in: Point) -> vec4<f32> {
    let n = normalize(in.normal);
    let p = in.world;

    let kind = i32(round(in.local.w));
    if kind == -11 {
        // Broken moonlight below the headland. The waterline is local y = 0.
        let uv = in.local.xy / 40.0;
        let drift = globals.time * 1.5;
        let ripple = sin(uv.y * 53.0 + sin(uv.x * 2.4 + drift) * 2.5 - drift)
            + sin(uv.y * 87.0 + sin(uv.x * 4.4 - drift * 0.45));
        let lane = abs(uv.x + 0.55 * ripple - 1.2 * sin(0.105 * globals.time));
        let moon = (1.0 - smoothstep(0.05, 1.3 - uv.y * 0.24, lane)) * smoothstep(0.25, 1.4, ripple);
        let edge = smoothstep(-0.09, 0.0, uv.y);
        let wash = in.tint * (0.88 + ripple * 0.08) + vec3(0.01, 0.07, 0.13);
        return vec4(wash + vec3(0.69, 0.88, 0.81) * (moon + edge * 0.33), 1.0);
    }
    if kind == 11 {
        // Keep the night palette on distant props. A little edge light
        // separates neighboring roofs without the daylight haze.
        let key = max(0.0, dot(n, weather.sun.xyz));
        let light = vec3(0.67 + 0.17 * n.y + in.glow) + 0.48 * key * weather.warm.xyz;
        return vec4(in.tint * light, 1.0);
    }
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
    if weather.lamplight.w > 0.0 && (kind == 3 || kind == 9 || kind == 10) {
        return vec4(card_room(in, kind, n), 1.0);
    }
    if kind == -9 {
        return vec4(table_edge(p.xyz, in.tint), 1.0);
    }
    if kind == -10 {
        let key = max(0.0, dot(n, weather.sun.xyz));
        return vec4(vec3(0.018, 0.011, 0.021) + in.tint * (0.18 + 0.13 * key), 1.0);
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
    if kind == -6 || kind == -8 {
        let pigment = select(weather.ground.w, 1.0 - weather.ground.w, kind == -8);
        let neutral = dot(pow(in.grey, 2.2) * light + sheen, vec3(0.2126, 0.7152, 0.0722));
        return vec4(mix(vec3(neutral), in.tint * light + sheen, pigment), 1.0);
    }
    if kind == 1 || kind == 2 {
        return vec4(geology(p.xyz,in.tint,kind) * (0.65*light+0.25),1.0);
    }
    if kind == -7 {
        // Ink on the edge of a card. The mesh follows the collision grid
        // so an excavated gap also cuts the gold and indigo borders.
        let q = abs(fract(p.xy * vec2(1.43, 2.84)) - vec2(0.5));
        let border = max(q.x, q.y);
        let seam = smoothstep(0.423, 0.476, border);
        let dye = mix(vec3(0.055, 0.113, 0.229), vec3(0.57, 0.094, 0.119),
            step(0.5, fract(floor(p.x * 1.43) * 0.5 + floor(p.y * 2.84) * 0.5)));
        let diamond = 1.0 - smoothstep(0.13, 0.19, q.x + q.y * 0.55);
        let paper = mix(in.tint, dye, max(diamond, seam));
        return vec4(paper * (light * 0.56 + 0.41), 1.0);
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

@fragment
fn fragment(in: Point) -> @location(0) vec4<f32> {
    let base = surface(in);
    let kind = i32(round(in.local.w));
    // Signals, the last red nose and glints in the dark keep their colour.
    if kind == -5 {
        return base;
    }
    var colour = base.rgb;
    if weather.beacon.y > 0.0 {
        let p = in.world.xyz;
        let height = p.y - 0.176327 * p.z - weather.beacon.z;
        let d = abs(p.x - weather.beacon.x) - weather.beacon.y;
        // Both edges are vertical. Height above a crater is irrelevant.
        let beam = 1.0 - smoothstep(-0.055, 0.055, d);
        // Distant sails catch a diffuse reflection, never a hard line.
        let glow = 1.0 - smoothstep(0.0, weather.beacon.y + 0.75, length(vec2(
            p.x - weather.beacon.x, height - 1.2)));
        let fade = smoothstep(1.0, 2.0, -p.z);
        let wash = 1.0 - smoothstep(1.8, 6.0, abs(height));
        let mist = 0.08 + 0.04 * sin(height * 4.0 + 0.7 * weather.beacon.w + sin(1.8 * p.x));
        let behind = p.z < -1.01;
        let haze = vec3(0.21,0.43,0.64) * mist;
        let dim = select(colour * vec3(0.74, 0.82, 0.92), colour * 0.48 + haze, behind);
        let lit = colour * vec3(1.1,1.01,0.92) + vec3(0.12,0.062,0.006) * wash;
        let span = mix(beam * wash, 0.88 * glow, fade);
        colour = mix(dim, lit, span);
    }
    if weather.air.z > 0.0 || weather.air.w > 0.0 {
        // Project the vault onto the same plane as the moving lamps.
        let p = in.world.xy - vec2(0.0, in.world.z * 0.176327);
        let uv = (p - weather.map.xy) * weather.map.zw;
        let mask = textureSampleLevel(map, map_sampler, vec2(0.5 + clamp(uv.x, 0.01, 0.99) * 0.5, uv.y), 0.0).g;
        if weather.air.z > 0.0 {
            let falloff = clamp(1.0 - max(0.0, -in.world.z - 6.0) * 0.014, 0.18, 1.0);
            let dark = weather.air.z * (1.0 - mask * falloff);
            var ink = vec3(0.002, 0.003, 0.011) + min(colour, vec3(1.0)) * vec3(0.036, 0.054, 0.119);
            // Pick out the stone and its front lip without extending sight.
            if kind == 1 || kind == 2 {
                ink += vec3(0.007, 0.011, 0.022) + min(colour, vec3(0.55)) * vec3(0.022, 0.045, 0.079);
            } else if kind == 0 && in.world.z > 0.72 && in.world.z <= 1.001 {
                let lip = smoothstep(0.72, 0.96, in.world.z) * max(0.0, in.normal.y);
                ink += vec3(0.083, 0.122, 0.183) * lip;
            }
            // Curved penumbra gives a soft edge even on the smallest light map.
            colour = mix(colour, ink, 1.0 - (1.0 - dark) * (1.0 - dark));
        } else {
            let grey = dot(colour, vec3(0.2126, 0.7152, 0.0722));
            let rim = 0.35 * mask * (1.0 - mask);
            colour = mix(colour, vec3(grey), weather.air.w * (1.0 - mask)) + rim;
        }
    }
    return vec4(colour, base.a);
}
