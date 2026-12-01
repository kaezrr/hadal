module material;

struct MaterialProperties {
    float4 base_color_factor;
    float normal_scalar;
}

public struct Material {
    MaterialProperties properties;

    Texture2D base_color_texture;
    SamplerState base_color_sampler;

    Texture2D normal_texture;
    SamplerState normal_sampler;

    public float4 sample_base_color(float2 uv) {
        return properties.base_color_factor * base_color_texture.Sample(base_color_sampler, uv);
    }

    public float3 sample_normal(float2 uv) {
        let raw_m = normal_texture.Sample(normal_sampler, uv);
        let m = 2.0 * raw_m.xyz - 1.0;
        return normalize(float3(properties.normal_scalar * m.xy, m.z)); 
    }
}
