// morphcmp <vs.cso> <a_ps.cso> <b_ps.cso> <frames.bin> <under.bgra> <over.bgra> <width> <height> [<shot frame> <out.bgra>]
// KEPT="x y width height": b reads two textures as large as the frame's reach and this box, which morphs too, together.
// Draws each frame with both pixel shaders on Wine's Direct3D 11 and compares the pictures, then times both.
#define COBJMACROS
#include <windows.h>
#include <d3d11.h>
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
static ID3D11Device *dev; static ID3D11DeviceContext *ctx;
static void *load(const char *path, size_t *size) {
    FILE *f = fopen(path, "rb"); if (!f) { printf("no %s\n", path); exit(2); }
    fseek(f, 0, SEEK_END); *size = ftell(f); rewind(f);
    void *data = malloc(*size); fread(data, 1, *size, f); fclose(f); return data;
}
#define OK(call) do { HRESULT hr_ = (call); if (FAILED(hr_)) { printf("%s: %08lx\n", #call, hr_); exit(3); } } while (0)
static ID3D11Buffer *constants(UINT size) {
    D3D11_BUFFER_DESC d = { size, D3D11_USAGE_DEFAULT, D3D11_BIND_CONSTANT_BUFFER, 0, 0, 0 };
    ID3D11Buffer *b; OK(ID3D11Device_CreateBuffer(dev, &d, NULL, &b)); return b;
}
int main(int argc, char **argv) {
    UINT w = atoi(argv[7]), h = atoi(argv[8]); size_t n, frames_size;
    D3D_FEATURE_LEVEL level;
    OK(D3D11CreateDevice(NULL, D3D_DRIVER_TYPE_HARDWARE, NULL, 0, NULL, 0, D3D11_SDK_VERSION, &dev, &level, &ctx));
    ID3D11VertexShader *vs; ID3D11PixelShader *ps[2];
    void *code = load(argv[1], &n); OK(ID3D11Device_CreateVertexShader(dev, code, n, NULL, &vs));
    for (int i = 0; i < 2; i++) { code = load(argv[2 + i], &n); OK(ID3D11Device_CreatePixelShader(dev, code, n, NULL, &ps[i])); }
    float (*frames)[32] = load(argv[4], &frames_size); int count = frames_size / 128;
    D3D11_TEXTURE2D_DESC td = { w, h, 1, 1, DXGI_FORMAT_B8G8R8A8_UNORM, { 1, 0 }, D3D11_USAGE_DEFAULT, D3D11_BIND_SHADER_RESOURCE, 0, 0 };
    ID3D11ShaderResourceView *views[2], *lesser[2] = { NULL, NULL }; ID3D11Texture2D *whole[2], *kept[2] = { NULL, NULL }; UINT kw = 0, kh = 0;
    float o[4] = { 0 }; int keep = getenv("KEPT") != NULL && sscanf(getenv("KEPT"), "%f %f %f %f", o, o + 1, o + 2, o + 3) == 4;
    for (int i = 0; i < 2; i++) {
        void *pixels = load(argv[5 + i], &n); if (n != (size_t)w * h * 4) { printf("size of %s\n", argv[5 + i]); return 2; }
        D3D11_SUBRESOURCE_DATA data = { pixels, w * 4, 0 }; ID3D11Texture2D *t;
        OK(ID3D11Device_CreateTexture2D(dev, &td, &data, &t));
        OK(ID3D11Device_CreateShaderResourceView(dev, (ID3D11Resource *)t, NULL, &views[i])); whole[i] = t;
    }
    ID3D11Texture2D *target, *read; ID3D11RenderTargetView *rtv;
    td.BindFlags = D3D11_BIND_RENDER_TARGET; OK(ID3D11Device_CreateTexture2D(dev, &td, NULL, &target));
    OK(ID3D11Device_CreateRenderTargetView(dev, (ID3D11Resource *)target, NULL, &rtv));
    td.BindFlags = 0; td.Usage = D3D11_USAGE_STAGING; td.CPUAccessFlags = D3D11_CPU_ACCESS_READ; OK(ID3D11Device_CreateTexture2D(dev, &td, NULL, &read));
    D3D11_SAMPLER_DESC sd = { D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_TEXTURE_ADDRESS_WRAP, D3D11_TEXTURE_ADDRESS_WRAP, D3D11_TEXTURE_ADDRESS_WRAP, 0, 1, D3D11_COMPARISON_ALWAYS, { 0 }, 0, D3D11_FLOAT32_MAX };
    ID3D11SamplerState *sampler; OK(ID3D11Device_CreateSamplerState(dev, &sd, &sampler));
    D3D11_RASTERIZER_DESC rd = { D3D11_FILL_SOLID, D3D11_CULL_NONE }; ID3D11RasterizerState *rs; OK(ID3D11Device_CreateRasterizerState(dev, &rd, &rs));
    ID3D11Buffer *global = constants(48), *params = constants(144);
    float g[12] = { 0, 0, 0, 0, w, h, 1, 1, 0, 0, 0, 0 }; ID3D11DeviceContext_UpdateSubresource(ctx, (ID3D11Resource *)global, 0, NULL, g, 0, 0);
    D3D11_VIEWPORT vp = { 0, 0, w, h, 0, 1 };
    ID3D11DeviceContext_RSSetViewports(ctx, 1, &vp); ID3D11DeviceContext_RSSetState(ctx, rs);
    ID3D11DeviceContext_OMSetRenderTargets(ctx, 1, &rtv, NULL);
    ID3D11DeviceContext_IASetPrimitiveTopology(ctx, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
    ID3D11DeviceContext_VSSetShader(ctx, vs, NULL, 0);
    ID3D11DeviceContext_VSSetConstantBuffers(ctx, 0, 1, &global); ID3D11DeviceContext_PSSetConstantBuffers(ctx, 0, 1, &global);
    ID3D11DeviceContext_VSSetConstantBuffers(ctx, 2, 1, &params); ID3D11DeviceContext_PSSetConstantBuffers(ctx, 2, 1, &params);
    ID3D11DeviceContext_PSSetShaderResources(ctx, 6, 2, views); ID3D11DeviceContext_PSSetSamplers(ctx, 0, 1, &sampler);
    unsigned char *out[2] = { malloc(w * h * 4), malloc(w * h * 4) };
    LARGE_INTEGER hz, a, b; QueryPerformanceFrequency(&hz);
    double ms[2] = { 0, 0 }; int worst = 0; long long off = 0, by_one = 0, pixels = 0;
    float clear[4] = { 0, 0, 0, 0 };
    for (int f = -1; f < count; f++) {
        float p[36] = { 0 }; memcpy(p, frames[f < 0 ? 0 : f], 128);
        if (keep) {
            float x = o[2] > 0 ? min(p[0], o[0]) : p[0], y = o[2] > 0 ? min(p[1], o[1]) : p[1];
            float r = o[2] > 0 ? max(p[0] + p[2], o[0] + o[2]) : p[0] + p[2], u = o[2] > 0 ? max(p[1] + p[3], o[1] + o[3]) : p[1] + p[3];
            UINT nw = min((UINT)ceil((r - x) / 256) * 256, w), nh = min((UINT)ceil((u - y) / 256) * 256, h);
            nw = max(nw, kw); nh = max(nh, kh);
            if (nw != kw || nh != kh) {
                kw = nw; kh = nh; D3D11_TEXTURE2D_DESC kd = td; kd.Width = kw; kd.Height = kh; kd.BindFlags = D3D11_BIND_SHADER_RESOURCE; kd.Usage = D3D11_USAGE_DEFAULT; kd.CPUAccessFlags = 0;
                printf("frame %d: two of %ux%u for %gx%g\n", f, kw, kh, p[2], p[3]);
                for (int i = 0; i < 2; i++) { OK(ID3D11Device_CreateTexture2D(dev, &kd, NULL, &kept[i])); OK(ID3D11Device_CreateShaderResourceView(dev, (ID3D11Resource *)kept[i], NULL, &lesser[i])); }
            }
            D3D11_BOX box = { p[0], p[1], 0, p[0] + p[2], p[1] + p[3], 1 };
            for (int i = 0; i < 2; i++) ID3D11DeviceContext_CopySubresourceRegion(ctx, (ID3D11Resource *)kept[i], 0, p[0] - x, p[1] - y, 0, (ID3D11Resource *)whole[i], 0, &box);
            p[32] = x; p[33] = y; p[34] = kw; p[35] = kh;
        }
        ID3D11DeviceContext_UpdateSubresource(ctx, (ID3D11Resource *)params, 0, NULL, p, 0, 0);
        for (int i = 0; i < 2; i++) {
            ID3D11DeviceContext_ClearRenderTargetView(ctx, rtv, clear);
            ID3D11DeviceContext_PSSetShader(ctx, ps[i], NULL, 0);
            ID3D11DeviceContext_PSSetShaderResources(ctx, 6, 2, keep && i ? lesser : views);
            D3D11_MAPPED_SUBRESOURCE m;
            ID3D11DeviceContext_CopyResource(ctx, (ID3D11Resource *)read, (ID3D11Resource *)target);
            OK(ID3D11DeviceContext_Map(ctx, (ID3D11Resource *)read, 0, D3D11_MAP_READ, 0, &m)); ID3D11DeviceContext_Unmap(ctx, (ID3D11Resource *)read, 0);
            QueryPerformanceCounter(&a);
            ID3D11DeviceContext_Draw(ctx, 4, 0);
            ID3D11DeviceContext_CopyResource(ctx, (ID3D11Resource *)read, (ID3D11Resource *)target);
            OK(ID3D11DeviceContext_Map(ctx, (ID3D11Resource *)read, 0, D3D11_MAP_READ, 0, &m));
            QueryPerformanceCounter(&b);
            // The first frame compiles.
            if (f >= 0) ms[i] += (b.QuadPart - a.QuadPart) * 1e3 / hz.QuadPart;
            for (UINT y = 0; y < h; y++) memcpy(out[i] + y * w * 4, (char *)m.pData + y * m.RowPitch, w * 4);
            ID3D11DeviceContext_Unmap(ctx, (ID3D11Resource *)read, 0);
        }
        if (f < 0) continue;
        int most = 0; long long some = 0;
        for (UINT i = 0; i < w * h; i++) {
            int here = 0;
            for (int c = 0; c < 4; c++) { int d = abs(out[0][i * 4 + c] - out[1][i * 4 + c]); if (d > here) here = d; }
            if (here) some++; if (here == 1) by_one++; if (here > most) most = here;
        }
        off += some; pixels += (long long)(frames[f][2] * frames[f][3]); if (most > worst) worst = most;
        if (most > 1) printf("frame %d: %lld pixels differ, by up to %d\n", f, some, most);
        if (argc > 10 && f == atoi(argv[9])) { FILE *o = fopen(argv[10], "wb"); fwrite(out[0], 1, w * h * 4, o); fwrite(out[1], 1, w * h * 4, o); fclose(o); }
    }
    printf("%d frames, %.1f Mpx: %lld pixels differ (%lld by one step of 255), by %d at most; a %.2f ms and b %.2f ms a frame\n", count, pixels / 1e6, off, by_one, worst, ms[0] / count, ms[1] / count);
    return 0;
}
