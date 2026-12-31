# Build the Burn.st-patched servoshell from the sibling fork (..\servo).
# Requires the same environment as Servo's mach build on this machine.
$ErrorActionPreference = 'Stop'
$repo = Join-Path (Split-Path $PSScriptRoot -Parent) 'servo'
if (-not (Test-Path $repo)) { throw "fork Servo introuvable : $repo" }
$env:PATH = "C:\Program Files\LLVM\bin;$env:PATH"
if (Test-Path 'C:\gst\1.0\msvc_x86_64') {
    $env:SERVO_ASCII_GSTREAMER_ROOT = 'C:\gst\1.0\msvc_x86_64'
    $env:PKG_CONFIG_PATH = 'C:\gst\1.0\msvc_x86_64\lib\pkgconfig'
}
Set-Location $repo
& cargo build -p servoshell
exit $LASTEXITCODE
