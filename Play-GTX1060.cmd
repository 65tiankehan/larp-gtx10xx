@echo off
rem ============================================================================
rem  Play-GTX1060.cmd  ?  our validated set (2026-12-13)
rem  baseline: cgz12345/larp-nomesh-patch + patch 1 (soft_rt) + docs (docs/fork.md)
rem ============================================================================
setlocal
set "ROOT=%~dp0"
set "ROOT=%ROOT:~0,-1%"
set "GAME=%~1"
if not defined GAME (
    echo usage: Play-GTX1060.cmd ^<path-to-title-exe^>
    exit /b 1
)

set "LARP_RESOLUTION=1280x720"
set "LARP_PIPELINE_THREADS=3"
set "LARP_PACK_COPIES=1"
set "LARP_ALIAS_SHARE=1"
set "LARP_MESH_EMU_GUARD_POS=1"

rem --- brightness: the console's rays run (patch 1), so keep a diffuse stand-in ---
rem     ambient.rs: "flickers and goes black indoors" while the walked structures
rem     are partly wrong; LARP_AMBIENT_RT keeps the stand-in on with rays too.
set "LARP_AMBIENT_RT=0.7,1.5"
set "LARP_AMBIENT=1"
set "LARP_PROBE_NEUTRAL=0.5"

rem --- loading: build the ambient passes on a side thread, skip three slow pipelines
set "LARP_AMBIENT_ASIDE=1"
set "LARP_SKIP_PIPELINES=f22a76fcb967ee59,b58eb3ca6ee46427,f607780aa8e502d0"

rem --- upscaler (FSR 3.1.6 ships with the package, not with this tree) ---
if exist "%ROOT%\..\mesh2\bin\fsr\amd_fidelityfx_loader_dx12.dll" (
  set "LARP_FSR_PATH=%ROOT%\..\mesh2\bin\fsr"
  set "LARP_UPSCALER=fsr"
  set "LARP_UPSCALER_SCALE=0.67"
  set "LARP_SHARPENING=0.55"
)

echo.
echo   larp dev runtime  -  1280x720  -  guard on  -  ambient stand-in 0.7..1.5
echo   card 4600 / stream 2800   (do not raise stream: it asserts above ~3000)
echo.
"%ROOT%\target\release\larp.exe" run "%GAME%" --console series-s --execute --card-budget 4600 --stream-budget 2800
endlocal
