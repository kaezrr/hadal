module light;

public struct Light {
    float4 color; // rgb = color, a = intensity
    float4 world_position;
    float4 world_direction; // direction the light travels

    public float3 radiance() {
        return color.rgb * color.a;
    }

    public float3 direction_to_source() {
        return normalize(-world_direction.xyz);
    }
}

static const float AMBIENT_STRENGTH = 0.05;
static const float SPECULAR_STRENGTH = 0.5;
static const float SHININESS = 16;

public float3 shade_blinn_phong(Light light, float3 surface_color, float3 surface_normal, float3 view_dir) {
    let radiance = light.radiance();
    let light_dir = light.direction_to_source();
    let halfway_vec = normalize(light_dir + view_dir);

    let n_dot_l = dot(surface_normal, light_dir);

    let ambient = AMBIENT_STRENGTH * radiance * surface_color;
    let diffuse = max(n_dot_l, 0.0) * radiance * surface_color;
    let specular = step(0.0, n_dot_l) * pow(max(dot(surface_normal, halfway_vec), 0.0), SHININESS) * radiance * SPECULAR_STRENGTH;

    return ambient + diffuse + specular;
}
