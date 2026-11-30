struct Camera {
    float4 world_position;
    column_major float4x4 view_projection;
}

struct Light {
    float4 color;
    float4 world_position;
    float4 world_direction;
}

struct Environment {
    Camera camera;
    Light sun;
}

struct Model {
    column_major float4x4 transform;
}

struct Material {
    float4 base_color_factor;
    Texture2D base_color_texture;
    SamplerState sampler;

    float4 sample_base_color(float2 uv) {
        return base_color_factor * base_color_texture.Sample(sampler, uv);
    }
}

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
VertexOutput vs_main(VertexInput in) {
    VertexOutput res;

    var position = float4(in.position, 1.0);

    float4 world_position = mul(model.transform, position);
    float3 world_normal = mul(float3x3(model.transform), in.normal);

    res.position = mul(env.camera.view_projection, world_position);
    res.color = in.color;
    res.texture_uv = in.texture_uv;

    res.world_position = world_position.xyz;
    res.world_normal = world_normal;

    return res;
}

[shader("fragment")]
FragmentOutput fs_main(VertexOutput in) {
    FragmentOutput res;

    float3 camera_world_pos = env.camera.world_position.xyz;
    float3 sun_color = env.sun.color.xyz * env.sun.color.w;

    float4 base_texture_color = material.sample_base_color(in.texture_uv);
    float4 surface_color = base_texture_color * float4(in.color, 1.0);

    float3 surface_normal = normalize(in.world_normal);
    float3 view_direction = normalize(camera_world_pos - in.world_position);
    float3 light_direction = normalize(-env.sun.world_direction.xyz);
    float3 halfway_vector = normalize(light_direction + view_direction);

    var n_dot_l = dot(surface_normal, light_direction);

    float3 ambient = 0.05 * sun_color * surface_color.rgb;
    float3 diffuse = max(n_dot_l, 0.0) * sun_color * surface_color.rgb;
    float3 specular = step(0.0, n_dot_l) * pow(max(dot(surface_normal, halfway_vector), 0.0), 16) * sun_color * 0.5;


    res.color = float4(ambient + diffuse + specular, surface_color.a);

    return res;
}

