module material;

struct MaterialProperties {
    float4 base_color_factor;
    float3 emissive_factor;
    float normal_scalar;
    float metallic_factor;
    float roughness_factor;
    float occlusion_strength;
}

public struct Material {
    MaterialProperties properties;

    Texture2D base_color_texture;
    SamplerState base_color_sampler;

    Texture2D normal_texture;
    SamplerState normal_sampler;

    Texture2D emissive_texture;
    SamplerState emissive_sampler;

    Texture2D metallic_roughness_texture;
    SamplerState metallic_roughness_sampler;

    Texture2D occlusion_texture;
    SamplerState occlusion_sampler;

    public float4 sample_base_color(float2 uv) {
        let raw = base_color_texture.Sample(base_color_sampler, uv);
        return saturate(properties.base_color_factor * raw);
    }

    public float3 sample_normal(float2 uv) {
        let raw = normal_texture.Sample(normal_sampler, uv);
        let m = 2.0 * raw.xyz - 1.0;
        return normalize(float3(properties.normal_scalar * m.xy, m.z)); 
    }

    public float3 sample_emissive(float2 uv) {
        let raw = emissive_texture.Sample(emissive_sampler, uv);
        return max(properties.emissive_factor * raw.rgb, 0.0);
    }

    // Blue channel = metallic, Green channel = roughness
    public MetallicRoughness sample_metallic_roughness(float2 uv) {
        let raw = metallic_roughness_texture.Sample(metallic_roughness_sampler, uv);
        return {
            saturate(properties.metallic_factor * raw.b),
            max(saturate(properties.roughness_factor * raw.g), 0.04)
        };
    }

    public float sample_occlusion(float2 uv) {
        let raw = occlusion_texture.Sample(occlusion_sampler, uv);
        return saturate(lerp(1.0, raw.r, properties.occlusion_strength));
    }
}

public struct MetallicRoughness {
    public float metallic;
    public float roughness;
}
