cbuffer Camera : register(b0) {
    row_major float4x4 clip;
    float4 player;
    float4 look;
};
struct Seen { float4 at : SV_Position; float3 color : COLOR; float2 world : WORLD; };
static const float2 corners[6] = { float2(0, 0), float2(1, 0), float2(1, 1), float2(0, 0), float2(1, 1), float2(0, 1) };
float high(float2 at) { return 1200 + 150 * sin(at.x / 1500) * cos(at.y / 1300); }
Seen ground(uint id : SV_VertexID) {
    uint cell = id / 6;
    float2 at = (float2(cell % 96, cell / 96) - 48 + corners[id % 6]) * 250 + floor(player.xy / 250) * 250;
    Seen seen;
    seen.world = at;
    seen.at = mul(float4(at, high(at), 1), clip);
    seen.color = 0;
    return seen;
}
float4 ground_color(Seen seen) : SV_Target {
    float2 tile = floor(seen.world / 500);
    return frac((tile.x + tile.y) / 2) > 0.25 ? float4(0.24, 0.34, 0.2, 1) : float4(0.3, 0.42, 0.25, 1);
}
/// A plate that faces the camera, its foot on the place.
Seen plate(float3 foot, float2 size, float2 corner, float3 color) {
    float3 at = foot + float3(look.xy * (corner.x - 0.5) * size.x, corner.y * size.y);
    Seen seen;
    seen.world = 0;
    seen.at = mul(float4(at, 1), clip);
    seen.color = color;
    return seen;
}
Seen post(uint id : SV_VertexID, uint n : SV_InstanceID) {
    float2 at = float2(50000, 30000) + (float2(n / 21, n % 21) - 10) * 1500;
    return plate(float3(at, high(at)), float2(16, 120), corners[id], float3(1, 0.85, 0.1));
}
Seen walker(uint id : SV_VertexID) { return plate(player.xyz, float2(50, 180), corners[id], float3(0.8, 0.15, 0.1)); }
float4 plain(Seen seen) : SV_Target { return float4(seen.color, 1); }
