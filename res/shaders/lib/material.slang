module material;

public struct Material {
    float4 base_color_factor;
    Texture2D base_color_texture;
    SamplerState sampler;

    public float4 sample_base_color(float2 uv) {
        return base_color_factor * base_color_texture.Sample(sampler, uv);
    }
}
