import lib.material;
import lib.environment;
import lib.model;
import lib.light;

ParameterBlock<Environment> env;
ParameterBlock<Model> model;
ParameterBlock<Material> material;

struct VertexInput {
    float3 position;
    float3 color;
    float2 texture_uv;
    float3 normal;
}

struct VertexOutput {
    float4 position: SV_Position;
    float3 color;
    float2 texture_uv;

    float3 world_position;
    float3 world_normal;
}

struct FragmentOutput {
    float4 color: SV_Target;
}

[shader("vertex")]
VertexOutput vs_main(VertexInput vertex) {
    VertexOutput output;

    let world_position = model.to_world_position(vertex.position);
    let world_normal = model.to_world_normal(vertex.normal);

    output.position = env.camera.world_to_clip(world_position);
    output.color = vertex.color;
    output.texture_uv = vertex.texture_uv;

    output.world_position = world_position;
    output.world_normal = world_normal;

    return output;
}

[shader("fragment")]
FragmentOutput fs_main(VertexOutput fragment) {
    FragmentOutput output;

    let surface_color = material.sample_base_color(fragment.texture_uv) * float4(fragment.color, 1.0);
    let surface_normal = normalize(fragment.world_normal);
    let view_direction = env.camera.view_direction_to(fragment.world_position);

    let sun_lit = shade_blinn_phong(env.sun, surface_color.rgb, surface_normal, view_direction);
    output.color = float4(sun_lit, surface_color.a);

    return output;
}

