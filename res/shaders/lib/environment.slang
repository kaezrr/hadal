module environment;
import light;

public struct Camera {
    float4 world_position;
    column_major float4x4 view_projection;

    public float4 world_to_clip(float3 world_pos) {
        return mul(view_projection, float4(world_pos, 1.0));
    }

    public float3 view_direction_to(float3 world_pos) {
        return normalize(world_position.xyz - world_pos);
    }
}

public struct Environment {
    public Camera camera;
    public Light sun;
}
