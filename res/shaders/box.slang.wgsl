struct _MatrixStorage_float4x4_ColMajorstd140_0
{
    @align(16) data_0 : array<vec4<f32>, i32(4)>,
};

struct ModelData_std140_0
{
    @align(16) transform_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
};

@binding(0) @group(1) var<uniform> model_0 : ModelData_std140_0;
struct CameraData_std140_0
{
    @align(16) world_position_0 : vec4<f32>,
    @align(16) view_projection_0 : _MatrixStorage_float4x4_ColMajorstd140_0,
};

@binding(0) @group(0) var<uniform> camera_0 : CameraData_std140_0;
struct LightData_std140_0
{
    @align(16) color_0 : vec4<f32>,
    @align(16) world_position_1 : vec4<f32>,
    @align(16) world_direction_0 : vec4<f32>,
};

@binding(1) @group(0) var<uniform> sun_0 : LightData_std140_0;
struct MaterialPropertiesData_std140_0
{
    @align(16) base_color_factor_0 : vec4<f32>,
};

@binding(0) @group(2) var<uniform> material_properties_0 : MaterialPropertiesData_std140_0;
@binding(1) @group(2) var material_texture_0 : texture_2d<f32>;

@binding(2) @group(2) var material_sampler_0 : sampler;

struct VertexOutput_0
{
    @builtin(position) position_0 : vec4<f32>,
    @location(0) color_1 : vec3<f32>,
    @location(1) texture_uv_0 : vec2<f32>,
    @location(2) world_position_2 : vec3<f32>,
    @location(3) world_normal_0 : vec3<f32>,
};

struct vertexInput_0
{
    @location(0) position_1 : vec3<f32>,
    @location(1) color_2 : vec3<f32>,
    @location(2) texture_uv_1 : vec2<f32>,
    @location(3) normal_0 : vec3<f32>,
};

@vertex
fn vs_main( _S1 : vertexInput_0) -> VertexOutput_0
{
    var world_position_3 : vec4<f32> = (((vec4<f32>(_S1.position_1, 1.0f)) * (mat4x4<f32>(model_0.transform_0.data_0[i32(0)][i32(0)], model_0.transform_0.data_0[i32(1)][i32(0)], model_0.transform_0.data_0[i32(2)][i32(0)], model_0.transform_0.data_0[i32(3)][i32(0)], model_0.transform_0.data_0[i32(0)][i32(1)], model_0.transform_0.data_0[i32(1)][i32(1)], model_0.transform_0.data_0[i32(2)][i32(1)], model_0.transform_0.data_0[i32(3)][i32(1)], model_0.transform_0.data_0[i32(0)][i32(2)], model_0.transform_0.data_0[i32(1)][i32(2)], model_0.transform_0.data_0[i32(2)][i32(2)], model_0.transform_0.data_0[i32(3)][i32(2)], model_0.transform_0.data_0[i32(0)][i32(3)], model_0.transform_0.data_0[i32(1)][i32(3)], model_0.transform_0.data_0[i32(2)][i32(3)], model_0.transform_0.data_0[i32(3)][i32(3)]))));
    var _S2 : mat4x4<f32> = mat4x4<f32>(model_0.transform_0.data_0[i32(0)][i32(0)], model_0.transform_0.data_0[i32(1)][i32(0)], model_0.transform_0.data_0[i32(2)][i32(0)], model_0.transform_0.data_0[i32(3)][i32(0)], model_0.transform_0.data_0[i32(0)][i32(1)], model_0.transform_0.data_0[i32(1)][i32(1)], model_0.transform_0.data_0[i32(2)][i32(1)], model_0.transform_0.data_0[i32(3)][i32(1)], model_0.transform_0.data_0[i32(0)][i32(2)], model_0.transform_0.data_0[i32(1)][i32(2)], model_0.transform_0.data_0[i32(2)][i32(2)], model_0.transform_0.data_0[i32(3)][i32(2)], model_0.transform_0.data_0[i32(0)][i32(3)], model_0.transform_0.data_0[i32(1)][i32(3)], model_0.transform_0.data_0[i32(2)][i32(3)], model_0.transform_0.data_0[i32(3)][i32(3)]);
    var world_normal_1 : vec3<f32> = (((_S1.normal_0) * (mat3x3<f32>(_S2[i32(0)].xyz, _S2[i32(1)].xyz, _S2[i32(2)].xyz))));
    var vout_0 : VertexOutput_0;
    vout_0.position_0 = (((world_position_3) * (mat4x4<f32>(camera_0.view_projection_0.data_0[i32(0)][i32(0)], camera_0.view_projection_0.data_0[i32(1)][i32(0)], camera_0.view_projection_0.data_0[i32(2)][i32(0)], camera_0.view_projection_0.data_0[i32(3)][i32(0)], camera_0.view_projection_0.data_0[i32(0)][i32(1)], camera_0.view_projection_0.data_0[i32(1)][i32(1)], camera_0.view_projection_0.data_0[i32(2)][i32(1)], camera_0.view_projection_0.data_0[i32(3)][i32(1)], camera_0.view_projection_0.data_0[i32(0)][i32(2)], camera_0.view_projection_0.data_0[i32(1)][i32(2)], camera_0.view_projection_0.data_0[i32(2)][i32(2)], camera_0.view_projection_0.data_0[i32(3)][i32(2)], camera_0.view_projection_0.data_0[i32(0)][i32(3)], camera_0.view_projection_0.data_0[i32(1)][i32(3)], camera_0.view_projection_0.data_0[i32(2)][i32(3)], camera_0.view_projection_0.data_0[i32(3)][i32(3)]))));
    vout_0.color_1 = _S1.color_2;
    vout_0.texture_uv_0 = _S1.texture_uv_1;
    vout_0.world_position_2 = world_position_3.xyz;
    vout_0.world_normal_0 = world_normal_1;
    return vout_0;
}

struct FragmentOutput_0
{
    @location(0) color_3 : vec4<f32>,
};

struct pixelInput_0
{
    @location(0) color_4 : vec3<f32>,
    @location(1) texture_uv_2 : vec2<f32>,
    @location(2) world_position_4 : vec3<f32>,
    @location(3) world_normal_2 : vec3<f32>,
};

@fragment
fn fs_main( _S3 : pixelInput_0, @builtin(position) position_2 : vec4<f32>) -> FragmentOutput_0
{
    var sun_color_0 : vec3<f32> = sun_0.color_0.xyz * vec3<f32>(sun_0.color_0.w);
    var surface_color_0 : vec4<f32> = material_properties_0.base_color_factor_0 * (textureSample((material_texture_0), (material_sampler_0), (_S3.texture_uv_2))) * vec4<f32>(_S3.color_4, 1.0f);
    var surface_normal_0 : vec3<f32> = normalize(_S3.world_normal_2);
    var light_direction_0 : vec3<f32> = (vec3<f32>(0) - sun_0.world_direction_0.xyz);
    var n_dot_l_0 : f32 = dot(surface_normal_0, light_direction_0);
    var _S4 : vec3<f32> = surface_color_0.xyz;
    var fout_0 : FragmentOutput_0;
    fout_0.color_3 = vec4<f32>(vec3<f32>(0.05000000074505806f) * sun_color_0 * _S4 + vec3<f32>(max(n_dot_l_0, 0.0f)) * sun_color_0 * _S4 + vec3<f32>((step(0.0f, n_dot_l_0) * pow(max(dot(surface_normal_0, normalize(light_direction_0 + normalize(camera_0.world_position_0.xyz - _S3.world_position_4))), 0.0f), 16.0f))) * sun_color_0 * vec3<f32>(0.5f), surface_color_0.w);
    return fout_0;
}

