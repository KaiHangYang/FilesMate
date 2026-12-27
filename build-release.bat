@echo off
setlocal EnableDelayedExpansion

cd /d "%~dp0"

rem --- 1. Locate Windows 10/11 SDK root (defaulting to registry, then D:\ / C:\) ---
set "KITS_ROOT="
for /f "tokens=2,*" %%A in ('reg query "HKLM\SOFTWARE\Microsoft\Windows Kits\Installed Roots" /v KitsRoot10 2^>nul ^| findstr /i "KitsRoot10"') do (
    set "KITS_ROOT=%%B"
)
if not defined KITS_ROOT (
    for /f "tokens=2,*" %%A in ('reg query "HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows Kits\Installed Roots" /v KitsRoot10 2^>nul ^| findstr /i "KitsRoot10"') do (
        set "KITS_ROOT=%%B"
    )
)
if not defined KITS_ROOT (
    if exist "D:\Windows Kits\10\bin\" (
        set "KITS_ROOT=D:\Windows Kits\10\"
    ) else if exist "C:\Program Files (x86)\Windows Kits\10\bin\" (
        set "KITS_ROOT=C:\Program Files (x86)\Windows Kits\10\"
    )
)

if not defined KITS_ROOT (
    echo [ERROR] Could not locate Windows 10/11 SDK ^(KitsRoot10^).
    exit /b 1
)

rem --- 2. Find newest SDK bin\10.x\x64 directory containing fxc.exe and rc.exe ---
set "SDK_BIN="
for /f "delims=" %%D in ('dir /b /ad /o-n "%KITS_ROOT%bin\10.*" 2^>nul') do (
    if not defined SDK_BIN (
        if exist "%KITS_ROOT%bin\%%D\x64\fxc.exe" (
            if exist "%KITS_ROOT%bin\%%D\x64\rc.exe" (
                set "SDK_BIN=%KITS_ROOT%bin\%%D\x64"
            )
        )
    )
)

if not defined SDK_BIN (
    echo [ERROR] Could not find fxc.exe and rc.exe under "%KITS_ROOT%bin\10.*\x64".
    exit /b 1
)

set "GPUI_FXC_PATH=%SDK_BIN%\fxc.exe"
set "PATH=%SDK_BIN%;%PATH%"
echo [INFO] Using Windows SDK bin: %SDK_BIN%
echo [INFO] GPUI_FXC_PATH: %GPUI_FXC_PATH%

rem --- 3. Load MSVC environment if not already in Developer Shell ---
where cl.exe >nul 2>&1
if errorlevel 1 (
    set "VCVARS=D:\Programs\VisualStudio\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"
    if exist "!VCVARS!" (
        echo [INFO] Loading MSVC environment from !VCVARS!
        call "!VCVARS!" >nul
        rem Re-ensure SDK_BIN stays first in PATH
        set "PATH=%SDK_BIN%;!PATH!"
        set "GPUI_FXC_PATH=%SDK_BIN%\fxc.exe"
    )
)

rem --- 4. Build the desktop app and all local helpers by default ---
set "CARGO_ARGS=--locked --release -p filesmate-rust --bin filesmate-rust --features native-search-default,experimental-compact-hot-display,c-folder-cover-v4"
if not "%~1"=="" set "CARGO_ARGS=--locked --release %*"
echo [INFO] Running: cargo build %CARGO_ARGS%
cargo build %CARGO_ARGS%
if errorlevel 1 (
    echo [ERROR] Build failed.
    exit /b 1
)

echo.
if "%~1"=="" (
    cargo build --locked --release -p fm-platform-windows --bin fm-shell-menu-host --bin filesmate-ntfs-service -p fm-preview --bin filesmate-preview-worker -p fm-index --bin filesmate-index-worker -p fm-office-preview --bin filesmate-office-preview
    if errorlevel 1 exit /b 1
)
echo [OK] Build succeeded.
if exist "target\release\filesmate-rust.exe" (
    echo [OK] Output: %~dp0target\release\filesmate-rust.exe
)
exit /b 0
