module model;

public struct Model {
    column_major float4x4 transform;
    column_major float4x4 normal;

    public float3 to_world_position(float3 local_pos) {
        return mul(transform, float4(local_pos, 1.0)).xyz;
    }

    public float3 to_world_normal(float3 local_normal) {
        return normalize(mul(float3x3(normal), local_normal));
    }

    public float3 to_world_tangent(float3 local_tangent) {
        return normalize(mul(float3x3(transform), local_tangent));
    } 
}
