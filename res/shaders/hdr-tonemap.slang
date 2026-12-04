struct HdrTonemap {
    float exposure;
    Texture2D hdr_texture;
    SamplerState sampler;

    float3 sample_hdr(float2 uv) {
        return exposure * hdr_texture.Sample(sampler, uv).rgb;
    }
}

ParameterBlock<HdrTonemap> hdr_map;

struct VertexOutput {
    float4 position: SV_Position;
    float2 screen_uv;
}

[shader("vertex")]
VertexOutput vs_main(uint id: SV_VertexID) {
    VertexOutput output;

    let a = 2.0 * float(id & 1); // 0, 2, 0
    let b = float(id & 2);       // 0, 0, 2

    // (-1, -1), (3, -1), (-1, 3)
    output.position = float4(2.0 * a - 1.0, 2.0 * b - 1.0, 0.0, 1.0);
    // (0, 1) (2, 1) (0, -1)
    output.screen_uv = float2(a, 1.0 - b);

    return output;
}

// Implements Khronos PBR Neutral tonemapping technique.
// Specification at https://github.com/KhronosGroup/ToneMapping/blob/main/PBR_Neutral/README.md
static const float F_90 = 0.04;
static const float K_S = 0.8 - F_90;
static const float K_D = 0.15;

[shader("fragment")]
float4 fs_main(VertexOutput input): SV_Target {
    let c_in = max(hdr_map.sample_hdr(input.screen_uv), 0.0); // Clamp to non negative values only
    let f = fresnel(min(c_in.r, min(c_in.g, c_in.b)));
    let p = max(c_in.r - f, max(c_in.g - f, c_in.b - f));
    let p_n = 1.0 - (((1.0 - K_S) * (1.0 - K_S)) / (p + 1.0 - 2 * K_S));
    let g = 1.0 / (K_D * (p - p_n) + 1.0);
    var c_out: float3;

    if (p <= K_S) {
         c_out = c_in - f;
    } else {
        c_out = (c_in - f) * (p_n / p) * g + float3(p_n) * (1.0 - g);
    }

    return float4(c_out, 1.0);
}

float fresnel(float x) {
    return (x > 2.0 * F_90) ? F_90 : x - ((x * x) / (4.0 * F_90));
}

