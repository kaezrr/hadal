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
}
