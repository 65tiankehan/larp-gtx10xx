@echo off
setlocal
rem ============================================================================
rem  Play-GTX1060.cmd - validated launch preset for GTX 1060 6 GB (1280x720)
rem  Usage:  Play-GTX1060.cmd "<path-to-your-title.exe>"
rem  First build:  cargo build --release -p larp
rem  Optional FSR: put the FidelityFX loader folder in .\fsr\ (contains
rem                amd_fidelityfx_loader_dx12.dll) or set LARP_FSR_PATH to it.
rem  Tested results, caveats and details: docs/fork.md
rem ============================================================================
set "ROOT=%~dp0"
set "ROOT=%ROOT:~0,-1%"
set "GAME=%~1"
if not defined GAME (
    echo usage: Play-GTX1060.cmd ^<path-to-title-exe^>
    exit /b 1
)
if not exist "%ROOT%\target\release\larp.exe" (
    echo target\release\larp.exe not found - run: cargo build --release -p larp
    exit /b 1
)
if not exist "%GAME%" (
    echo title not found: %GAME%
    exit /b 1
)

rem --- validated on a 6 GB GTX 1060 laptop: 720p, Series S budgets ---
set "LARP_RESOLUTION=1280x720"
set "LARP_PIPELINE_THREADS=3"
set "LARP_PACK_COPIES=1"
set "LARP_ALIAS_SHARE=1"
set "LARP_MESH_EMU_GUARD_POS=1"

rem --- brightness: the console rays run (patch 1), keep a diffuse stand-in ---
rem     ambient.rs: "flickers and goes black indoors" while the walked structures
rem     are partly wrong; LARP_AMBIENT_RT keeps the stand-in on with rays too.
set "LARP_AMBIENT_RT=0.7,1.5"
set "LARP_AMBIENT=1"
set "LARP_PROBE_NEUTRAL=0.5"

rem --- loading: build the ambient passes on a side thread, skip three slow pipelines ---
set "LARP_AMBIENT_ASIDE=1"
set "LARP_SKIP_PIPELINES=f22a76fcb967ee59,b58eb3ca6ee46427,f607780aa8e502d0"

rem --- upscaler: FSR 3.1.6 is not bundled with this source tree ---
if not defined LARP_FSR_PATH (
    if exist "%ROOT%\fsr\amd_fidelityfx_loader_dx12.dll" (
        set "LARP_FSR_PATH=%ROOT%\fsr"
    )
)
if defined LARP_FSR_PATH (
    if not defined LARP_UPSCALER set "LARP_UPSCALER=fsr"
    if not defined LARP_UPSCALER_SCALE set "LARP_UPSCALER_SCALE=0.67"
    if not defined LARP_SHARPENING set "LARP_SHARPENING=0.55"
)

echo.
echo   larp-gtx10xx  -  1280x720  -  guard on  -  ambient stand-in 0.7..1.5
echo   card 4600 / stream 2800  -  do not raise stream above about 3000
if defined LARP_FSR_PATH echo   FSR path: %LARP_FSR_PATH%
echo.
"%ROOT%\target\release\larp.exe" run "%GAME%" --console series-s --execute --card-budget 4600 --stream-budget 2800
endlocal