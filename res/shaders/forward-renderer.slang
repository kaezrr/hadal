import lib.material;
import lib.environment;
import lib.model;
import lib.light;

ParameterBlock<Environment> env;
ParameterBlock<Model> model;
ParameterBlock<Material> material;

struct VertexInput {
    float3 position;
    float4 color;
    float2 texture_uv;
    float3 normal;
    float4 tangent;
}

struct VertexOutput {
    float4 position: SV_Position;
    float4 color;
    float2 texture_uv;

    float3 world_position;
    float3 world_normal;
    float3 world_tangent;
    nointerpolation float bitangent_w;

    float3x3 build_tbn_matrix() {
        let normal = normalize(world_normal);
        let tangent = normalize(world_tangent - dot(world_tangent, normal) * normal);
        let bitangent = cross(normal, tangent) * bitangent_w;

        return float3x3(tangent, bitangent, normal);
    }
}

[shader("vertex")]
VertexOutput vs_main(VertexInput vertex) {
    VertexOutput output;

    let world_position = model.to_world_position(vertex.position);
    let world_normal = model.to_world_normal(vertex.normal);
    let world_tangent = model.to_world_tangent(vertex.tangent.xyz);

    output.position = env.camera.world_to_clip(world_position);
    output.color = vertex.color;
    output.texture_uv = vertex.texture_uv;

    output.world_position = world_position;
    output.world_normal = world_normal;
    output.world_tangent = world_tangent;
    output.bitangent_w = vertex.tangent.w;

    return output;
}

[shader("fragment")]
float4 fs_main(VertexOutput fragment): SV_Target {
    let tbn_matrix = fragment.build_tbn_matrix();
    let normal_sample = material.sample_normal(fragment.texture_uv);

    let normal_dir = normalize(mul(normal_sample, tbn_matrix));
    let view_dir = env.camera.view_direction_to(fragment.world_position);

    let surface_color = material.sample_base_color(fragment.texture_uv) * fragment.color;
    let sun_lit = shade_blinn_phong(env.sun, surface_color.rgb, normal_dir, view_dir);

    return float4(sun_lit, surface_color.a);
}
