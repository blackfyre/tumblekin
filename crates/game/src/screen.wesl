// Turns the picture of palette numbers into colours, and enlarges it by a whole number.
//
// Both textures are read without a sampler, so no pixel is ever mixed with its neighbour.

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> zoom: vec4<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var numbers: texture_2d<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var colours: texture_2d<f32>;

@fragment
fn fragment(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel = vec2<u32>(at.xy) / zoom.x;
    let number = textureLoad(numbers, pixel, 0).r;
    return vec4<f32>(textureLoad(colours, vec2<u32>(number, 0u), 0).rgb, 1.0);
}
