struct HdrTonemap_std140_0
{
    @align(16) exposure_0 : f32,
};

@binding(0) @group(0) var<uniform> hdr_map_0 : HdrTonemap_std140_0;
@binding(1) @group(0) var hdr_map_hdr_texture_0 : texture_2d<f32>;

@binding(2) @group(0) var hdr_map_sampler_0 : sampler;

struct VertexOutput_0
{
    @builtin(position) position_0 : vec4<f32>,
    @location(0) screen_uv_0 : vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) id_0 : u32) -> VertexOutput_0
{
    var _S1 : f32 = 2.0f * f32((id_0 & (u32(1))));
    var _S2 : f32 = f32((id_0 & (u32(2))));
    var output_0 : VertexOutput_0;
    output_0.position_0 = vec4<f32>(2.0f * _S1 - 1.0f, 2.0f * _S2 - 1.0f, 0.0f, 1.0f);
    output_0.screen_uv_0 = vec2<f32>(_S1, 1.0f - _S2);
    return output_0;
}

fn HdrTonemap_sample_hdr_0( this_0 : ptr<function, HdrTonemap_std140_0>,  this_hdr_texture_0 : texture_2d<f32>,  this_sampler_0 : sampler,  uv_0 : vec2<f32>) -> vec3<f32>
{
    return vec3<f32>((*this_0).exposure_0) * (textureSample((this_hdr_texture_0), (this_sampler_0), (uv_0))).xyz;
}

fn fresnel_0( x_0 : f32) -> f32
{
    var _S3 : f32;
    if((x_0 > 0.079999998211860657f))
    {
        _S3 = 0.039999999105930328f;
    }
    else
    {
        _S3 = x_0 - x_0 * x_0 / 0.15999999642372131f;
    }
    return _S3;
}

struct pixelOutput_0
{
    @location(0) output_1 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) screen_uv_1 : vec2<f32>,
};

@fragment
fn fs_main( _S4 : pixelInput_0, @builtin(position) position_1 : vec4<f32>) -> pixelOutput_0
{
    var _S5 : HdrTonemap_std140_0 = hdr_map_0;
    var _S6 : vec3<f32> = HdrTonemap_sample_hdr_0(&(_S5), hdr_map_hdr_texture_0, hdr_map_sampler_0, _S4.screen_uv_1);
    var _S7 : vec3<f32> = max(_S6, vec3<f32>(0.0f));
    var _S8 : f32 = _S7.x;
    var _S9 : f32 = _S7.y;
    var _S10 : f32 = _S7.z;
    var _S11 : f32 = fresnel_0(min(_S8, min(_S9, _S10)));
    var _S12 : f32 = max(_S8 - _S11, max(_S9 - _S11, _S10 - _S11));
    var _S13 : f32 = 1.0f - 0.057600002735853195f / (_S12 + 1.0f - 1.5199999809265137f);
    var _S14 : f32 = 1.0f / (0.15000000596046448f * (_S12 - _S13) + 1.0f);
    var c_out_0 : vec3<f32>;
    if((_S12 <= 0.75999999046325684f))
    {
        c_out_0 = _S7 - vec3<f32>(_S11);
    }
    else
    {
        c_out_0 = (_S7 - vec3<f32>(_S11)) * vec3<f32>((_S13 / _S12)) * vec3<f32>(_S14) + vec3<f32>(_S13) * vec3<f32>((1.0f - _S14));
    }
    var _S15 : pixelOutput_0 = pixelOutput_0( vec4<f32>(c_out_0, 1.0f) );
    return _S15;
}

