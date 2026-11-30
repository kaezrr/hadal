[shader("vertex")]
VertexOutput vs_main(VertexInput vin) {
    VertexOutput vout;

    var position = float4(vin.position, 1.0);

    float4 world_position = mul(model.transform, position);
    float3 world_normal = mul(float3x3(model.transform), vin.normal);

    vout.position = mul(camera.view_projection, world_position);
    vout.color = vin.color;
    vout.texture_uv = vin.texture_uv;

    vout.world_position = world_position.xyz;
    vout.world_normal = world_normal;

    return vout;
}

[shader("fragment")]
FragmentOutput fs_main(VertexOutput vout) {
    FragmentOutput fout;

    float3 camera_world_pos = camera.world_position.xyz;
    float3 sun_color = sun.color.xyz * sun.color.w;

    float4 base_texture_color = material_properties.base_color_factor * material_texture.Sample(material_sampler, vout.texture_uv);
    float4 surface_color = base_texture_color * float4(vout.color, 1.0);

    float3 surface_normal = normalize(vout.world_normal);
    float3 view_direction = normalize(camera_world_pos - vout.world_position);
    float3 light_direction = -sun.world_direction.xyz;
    float3 halfway_vector = normalize(light_direction + view_direction);

    var n_dot_l = dot(surface_normal, light_direction);

    float3 ambient = 0.05 * sun_color * surface_color.rgb;
    float3 diffuse = max(n_dot_l, 0.0) * sun_color * surface_color.rgb;
    float3 specular = step(0.0, n_dot_l) * pow(max(dot(surface_normal, halfway_vector), 0.0), 16) * sun_color * 0.5;


    fout.color = float4(ambient + diffuse + specular, surface_color.a);

    return fout;
}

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

struct CameraData {
    float4 world_position;
    column_major float4x4 view_projection;
}

struct ModelData {
    column_major float4x4 transform;
}

struct LightData {
    float4 color;
    float4 world_position;
    float4 world_direction;
}

struct MaterialPropertiesData {
    float4 base_color_factor;
}

[vk::binding(0, 0)]
ConstantBuffer<CameraData> camera;

[vk::binding(1, 0)]
ConstantBuffer<LightData> sun;

[vk::binding(0, 1)]
ConstantBuffer<ModelData> model;

[vk::binding(0, 2)]
ConstantBuffer<MaterialPropertiesData> material_properties;

[vk::binding(1, 2)]
Texture2D<float4> material_texture;

[vk::binding(2, 2)]
SamplerState material_sampler;

