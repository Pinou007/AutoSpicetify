@echo off
setlocal enabledelayedexpansion
echo ============================================================================
echo   AutoSpicetify Build ^& Release Pipeline (Windows x64)
echo ============================================================================

cd /d "%~dp0"

where cargo >nul 2>nul
if errorlevel 1 (
    echo [ERROR] Rust cargo not found in PATH.
    exit /b 1
)

where python >nul 2>nul
if errorlevel 1 (
    echo [ERROR] Python not found in PATH.
    exit /b 1
)

echo [1/6] Generating high-DPI brand icons...
python ".extra\generate_icons.py"
if errorlevel 1 exit /b 1

echo [2/6] Running 36-language i18n completeness audit...
python ".extra\test_i18n.py"
if errorlevel 1 exit /b 1

echo [3/6] Running Rust workspace unit tests ^& check...
cargo test --manifest-path ".source\Cargo.toml" -p autospicetify-core -p spicetify-launcher -p autospicetify-app
if errorlevel 1 exit /b 1
cargo check --manifest-path ".source\Cargo.toml" --workspace
if errorlevel 1 exit /b 1

echo [4/6] Building Spicetify.exe, AutoSpicetify.exe, AutoSpicetify-Uninstaller.exe...
cargo build --manifest-path ".source\Cargo.toml" --release -p spicetify-launcher -p autospicetify-app -p autospicetify-uninstaller
if errorlevel 1 exit /b 1

echo [5/6] Packaging compressed payload.zip for self-contained installer...
if not exist ".source\dist" mkdir ".source\dist"
if not exist "release" mkdir "release"
python -c "import zipfile, pathlib; r=pathlib.Path('.source/target/release'); z=zipfile.ZipFile('.source/dist/payload.zip','w',zipfile.ZIP_DEFLATED,compresslevel=9); [z.write(r/f, f) for f in ['Spicetify.exe','AutoSpicetify.exe','AutoSpicetify-Uninstaller.exe']]; z.close()"
if errorlevel 1 exit /b 1

echo [6/6] Compiling self-contained AutoSpicetify-Installer.exe...
cargo build --manifest-path ".source\Cargo.toml" --release -p autospicetify-installer --features embed-payload
if errorlevel 1 exit /b 1

copy /y ".source\target\release\AutoSpicetify-Installer.exe" "release\AutoSpicetify-Installer.exe" >nul
python -c "import zipfile, hashlib, pathlib; rel=pathlib.Path('release'); bin_dir=pathlib.Path('.source/target/release'); ico_dir=pathlib.Path('.source/assets/icons'); z=zipfile.ZipFile(rel/'AutoSpicetify-Portable-win64.zip','w',zipfile.ZIP_DEFLATED,compresslevel=9); [z.write(bin_dir/f, f) for f in ['Spicetify.exe','AutoSpicetify.exe','AutoSpicetify-Uninstaller.exe']]; [z.write(ico_dir/f, f) for f in ['spicetify.ico','autospicetify.ico']]; z.close(); lines=[f'{hashlib.sha256((rel/f).read_bytes()).hexdigest()}  {f}' for f in ['AutoSpicetify-Installer.exe','AutoSpicetify-Portable-win64.zip']]; (rel/'SHA256SUMS.txt').write_text('\n'.join(lines)+'\n', encoding='utf-8'); print('\n'.join(lines))"
if errorlevel 1 exit /b 1

echo.
echo [SUCCESS] Build complete! Artifacts ready in .\release\
dir /b release
exit /b 0
