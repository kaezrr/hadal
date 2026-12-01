struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct Model_std140_0
{
    @align(16) transform_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
    @align(16) normal_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
};

@binding(0) @group(1) var<uniform> model_0 : Model_std140_0;
struct Camera_std140_0
{
    @align(16) world_position_0 : vec4<f32>,
    @align(16) view_projection_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
};

struct Light_std140_0
{
    @align(16) color_0 : vec4<f32>,
    @align(16) world_position_1 : vec4<f32>,
    @align(16) world_direction_0 : vec4<f32>,
};

struct Environment_std140_0
{
    @align(16) camera_0 : Camera_std140_0,
    @align(16) sun_0 : Light_std140_0,
};

@binding(0) @group(0) var<uniform> env_0 : Environment_std140_0;
struct MaterialProperties_std140_0
{
    @align(16) base_color_factor_0 : vec4<f32>,
    @align(16) normal_scalar_0 : f32,
};

struct Material_std140_0
{
    @align(16) properties_0 : MaterialProperties_std140_0,
};

@binding(0) @group(2) var<uniform> material_0 : Material_std140_0;
@binding(1) @group(2) var material_base_color_texture_0 : texture_2d<f32>;

@binding(2) @group(2) var material_base_color_sampler_0 : sampler;

@binding(3) @group(2) var material_normal_texture_0 : texture_2d<f32>;

@binding(4) @group(2) var material_normal_sampler_0 : sampler;

fn Model_to_world_position_0( this_0 : ptr<function, Model_std140_0>,  local_pos_0 : vec3<f32>) -> vec3<f32>
{
    return (((vec4<f32>(local_pos_0, 1.0f)) * (mat4x4<f32>((*this_0).transform_0.data_0[i32(0)][i32(0)], (*this_0).transform_0.data_0[i32(1)][i32(0)], (*this_0).transform_0.data_0[i32(2)][i32(0)], (*this_0).transform_0.data_0[i32(3)][i32(0)], (*this_0).transform_0.data_0[i32(0)][i32(1)], (*this_0).transform_0.data_0[i32(1)][i32(1)], (*this_0).transform_0.data_0[i32(2)][i32(1)], (*this_0).transform_0.data_0[i32(3)][i32(1)], (*this_0).transform_0.data_0[i32(0)][i32(2)], (*this_0).transform_0.data_0[i32(1)][i32(2)], (*this_0).transform_0.data_0[i32(2)][i32(2)], (*this_0).transform_0.data_0[i32(3)][i32(2)], (*this_0).transform_0.data_0[i32(0)][i32(3)], (*this_0).transform_0.data_0[i32(1)][i32(3)], (*this_0).transform_0.data_0[i32(2)][i32(3)], (*this_0).transform_0.data_0[i32(3)][i32(3)])))).xyz;
}

fn Model_to_world_normal_0( this_1 : ptr<function, Model_std140_0>,  local_normal_0 : vec3<f32>) -> vec3<f32>
{
    var _S1 : mat4x4<f32> = mat4x4<f32>((*this_1).normal_0.data_0[i32(0)][i32(0)], (*this_1).normal_0.data_0[i32(1)][i32(0)], (*this_1).normal_0.data_0[i32(2)][i32(0)], (*this_1).normal_0.data_0[i32(3)][i32(0)], (*this_1).normal_0.data_0[i32(0)][i32(1)], (*this_1).normal_0.data_0[i32(1)][i32(1)], (*this_1).normal_0.data_0[i32(2)][i32(1)], (*this_1).normal_0.data_0[i32(3)][i32(1)], (*this_1).normal_0.data_0[i32(0)][i32(2)], (*this_1).normal_0.data_0[i32(1)][i32(2)], (*this_1).normal_0.data_0[i32(2)][i32(2)], (*this_1).normal_0.data_0[i32(3)][i32(2)], (*this_1).normal_0.data_0[i32(0)][i32(3)], (*this_1).normal_0.data_0[i32(1)][i32(3)], (*this_1).normal_0.data_0[i32(2)][i32(3)], (*this_1).normal_0.data_0[i32(3)][i32(3)]);
    return normalize((((local_normal_0) * (mat3x3<f32>(_S1[i32(0)].xyz, _S1[i32(1)].xyz, _S1[i32(2)].xyz)))));
}

fn Camera_world_to_clip_0( this_2 : ptr<function, Camera_std140_0>,  world_pos_0 : vec3<f32>) -> vec4<f32>
{
    return (((vec4<f32>(world_pos_0, 1.0f)) * (mat4x4<f32>((*this_2).view_projection_0.data_0[i32(0)][i32(0)], (*this_2).view_projection_0.data_0[i32(1)][i32(0)], (*this_2).view_projection_0.data_0[i32(2)][i32(0)], (*this_2).view_projection_0.data_0[i32(3)][i32(0)], (*this_2).view_projection_0.data_0[i32(0)][i32(1)], (*this_2).view_projection_0.data_0[i32(1)][i32(1)], (*this_2).view_projection_0.data_0[i32(2)][i32(1)], (*this_2).view_projection_0.data_0[i32(3)][i32(1)], (*this_2).view_projection_0.data_0[i32(0)][i32(2)], (*this_2).view_projection_0.data_0[i32(1)][i32(2)], (*this_2).view_projection_0.data_0[i32(2)][i32(2)], (*this_2).view_projection_0.data_0[i32(3)][i32(2)], (*this_2).view_projection_0.data_0[i32(0)][i32(3)], (*this_2).view_projection_0.data_0[i32(1)][i32(3)], (*this_2).view_projection_0.data_0[i32(2)][i32(3)], (*this_2).view_projection_0.data_0[i32(3)][i32(3)]))));
}

struct VertexOutput_0
{
    @builtin(position) position_0 : vec4<f32>,
    @location(0) color_1 : vec4<f32>,
    @location(1) texture_uv_0 : vec2<f32>,
    @location(2) world_position_2 : vec3<f32>,
    @location(3) world_normal_0 : vec3<f32>,
};

struct vertexInput_0
{
    @location(0) position_1 : vec3<f32>,
    @location(1) color_2 : vec4<f32>,
    @location(2) texture_uv_1 : vec2<f32>,
    @location(3) normal_1 : vec3<f32>,
};

@vertex
fn vs_main( _S2 : vertexInput_0) -> VertexOutput_0
{
    var _S3 : Model_std140_0 = model_0;
    var _S4 : vec3<f32> = Model_to_world_position_0(&(_S3), _S2.position_1);
    var _S5 : vec3<f32> = Model_to_world_normal_0(&(_S3), _S2.normal_1);
    var output_0 : VertexOutput_0;
    var _S6 : Camera_std140_0 = env_0.camera_0;
    var _S7 : vec4<f32> = Camera_world_to_clip_0(&(_S6), _S4);
    output_0.position_0 = _S7;
    output_0.color_1 = _S2.color_2;
    output_0.texture_uv_0 = _S2.texture_uv_1;
    output_0.world_position_2 = _S4;
    output_0.world_normal_0 = _S5;
    return output_0;
}

fn Material_sample_base_color_0( this_3 : ptr<function, Material_std140_0>,  this_base_color_texture_0 : texture_2d<f32>,  this_base_color_sampler_0 : sampler,  this_normal_texture_0 : texture_2d<f32>,  this_normal_sampler_0 : sampler,  uv_0 : vec2<f32>) -> vec4<f32>
{
    return (*this_3).properties_0.base_color_factor_0 * (textureSample((this_base_color_texture_0), (this_base_color_sampler_0), (uv_0)));
}

fn Camera_view_direction_to_0( this_4 : ptr<function, Camera_std140_0>,  world_pos_1 : vec3<f32>) -> vec3<f32>
{
    return normalize((*this_4).world_position_0.xyz - world_pos_1);
}

fn Light_radiance_0( this_5 : ptr<function, Light_std140_0>) -> vec3<f32>
{
    return (*this_5).color_0.xyz * vec3<f32>((*this_5).color_0.w);
}

fn Light_direction_to_source_0( this_6 : ptr<function, Light_std140_0>) -> vec3<f32>
{
    return normalize((vec3<f32>(0) - (*this_6).world_direction_0.xyz));
}

fn shade_blinn_phong_0( light_0 : ptr<function, Light_std140_0>,  surface_color_0 : vec3<f32>,  surface_normal_0 : vec3<f32>,  view_dir_0 : vec3<f32>) -> vec3<f32>
{
    var _S8 : vec3<f32> = Light_radiance_0(&((*light_0)));
    var _S9 : vec3<f32> = Light_direction_to_source_0(&((*light_0)));
    var _S10 : f32 = dot(surface_normal_0, _S9);
    return vec3<f32>(0.05000000074505806f) * _S8 * surface_color_0 + vec3<f32>(max(_S10, 0.0f)) * _S8 * surface_color_0 + vec3<f32>((step(0.0f, _S10) * pow(max(dot(surface_normal_0, normalize(_S9 + view_dir_0)), 0.0f), 16.0f))) * _S8 * vec3<f32>(0.5f);
}

struct FragmentOutput_0
{
    @location(0) color_3 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) color_4 : vec4<f32>,
    @location(1) texture_uv_2 : vec2<f32>,
    @location(2) world_position_3 : vec3<f32>,
    @location(3) world_normal_1 : vec3<f32>,
};

@fragment
fn fs_main( _S11 : pixelInput_0, @builtin(position) position_2 : vec4<f32>) -> FragmentOutput_0
{
    var _S12 : Material_std140_0 = material_0;
    var _S13 : vec4<f32> = Material_sample_base_color_0(&(_S12), material_base_color_texture_0, material_base_color_sampler_0, material_normal_texture_0, material_normal_sampler_0, _S11.texture_uv_2);
    var _S14 : vec4<f32> = _S13 * _S11.color_4;
    var _S15 : vec3<f32> = normalize(_S11.world_normal_1);
    var _S16 : Camera_std140_0 = env_0.camera_0;
    var _S17 : vec3<f32> = Camera_view_direction_to_0(&(_S16), _S11.world_position_3);
    var _S18 : Light_std140_0 = env_0.sun_0;
    var _S19 : vec3<f32> = shade_blinn_phong_0(&(_S18), _S14.xyz, _S15, _S17);
    var output_1 : FragmentOutput_0;
    output_1.color_3 = vec4<f32>(_S19, _S14.w);
    return output_1;
}

