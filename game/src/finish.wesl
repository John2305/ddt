// Last touch on the picture: a soft shoulder for bright things, a slightly
// darker rim, and the fade between screens.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Finish {
    // How dark the picture is, how gray, how strong the rim is, white flash.
    look: vec4<f32>,
}
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var picture_sampler: sampler;
@group(0) @binding(2) var<uniform> finish: Finish;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var c = textureSample(picture, picture_sampler, in.uv).rgb;
    c += vec3(1.0, 0.94, 0.8) * finish.look.w;
    let over = max(c - 0.75, vec3(0.0));
    c = select(c, 0.75 + 0.35 * (1.0 - exp(-over / 0.35)), c > vec3(0.75));
    let gray = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = mix(c, vec3(gray) * vec3(0.92, 1.0, 0.96), finish.look.y);
    let q = in.uv * 2.0 - 1.0;
    let rim = dot(q * q, vec2(0.55, 0.45));
    c *= 1.0 - finish.look.z * rim * rim;
    c *= 1.0 - finish.look.x;
    // A trace of noise keeps dark slopes from showing steps.
    let noise = fract(52.9829189 * fract(dot(in.position.xy, vec2(0.06711056, 0.00583715)))) - 0.5;
    c = pow(max(pow(max(c, vec3(0.0)), vec3(1.0 / 2.2)) + noise / 255.0, vec3(0.0)), vec3(2.2));
    // The alpha matters only for pictures with an empty ground.
    return vec4(c, textureSample(picture, picture_sampler, in.uv).a);
}
