// hlslc <in.hlsl> <entry> <profile> <out.cso> [Od]: a shader for a cross build, which has no fxc; Od: as its debug build.
// Links d3dcompiler. With Microsoft's own d3dcompiler_47.dll beside it and WINEDLLOVERRIDES=d3dcompiler_47=n it is fxc's code.
#include <windows.h>
#include <d3dcompiler.h>
#include <stdio.h>
int wmain(int argc, wchar_t **argv) {
    char entry[128], profile[32];
    if (argc < 5) return 2;
    wcstombs(entry, argv[2], sizeof entry);
    wcstombs(profile, argv[3], sizeof profile);
    ID3DBlob *code = NULL, *errors = NULL;
    HRESULT hr = D3DCompileFromFile(argv[1], NULL, D3D_COMPILE_STANDARD_FILE_INCLUDE, entry, profile, argc > 5 ? D3DCOMPILE_SKIP_OPTIMIZATION | D3DCOMPILE_DEBUG : D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &code, &errors);
    if (errors) printf("%s", (char *)errors->lpVtbl->GetBufferPointer(errors));
    if (FAILED(hr)) { printf("failed: %08lx\n", hr); return 1; }
    FILE *f = _wfopen(argv[4], L"wb");
    fwrite(code->lpVtbl->GetBufferPointer(code), 1, code->lpVtbl->GetBufferSize(code), f);
    fclose(f);
    printf("%s %zu bytes\n", entry, code->lpVtbl->GetBufferSize(code));
    return 0;
}
