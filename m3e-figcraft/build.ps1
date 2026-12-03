# Builds the plugin and lays the importable folder out in `dist/`.
#
#   powershell -ExecutionPolicy Bypass -File build.ps1
#   powershell -ExecutionPolicy Bypass -File build.ps1 -Test
#
# FigCraft reads `dist/figcraft-plugin.json` and the module beside it:
# Plugins ▸ Development ▸ Import plugin from manifest… ▸ m3e-figcraft/dist/figcraft-plugin.json
[CmdletBinding()]
param(
    [string]$Toolchain = "",
    [switch]$Test
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
if (-not (Test-Path $cargo)) { $cargo = "cargo" }

# A host build of serde's derive needs a linker. On Windows without Visual Studio's C++ tools the
# GNU host toolchain is the one that works, so it is preferred when it is installed.
if (-not $Toolchain) {
    $toolchains = (& rustup toolchain list) 2>$null
    if ($toolchains -match "stable-x86_64-pc-windows-gnu") {
        $Toolchain = "+stable-x86_64-pc-windows-gnu"
    } elseif ($toolchains -match "stable-x86_64-pc-windows-msvc") {
        $Toolchain = "+stable-x86_64-pc-windows-msvc"
    } else {
        $Toolchain = "+stable"
    }
}

# Cargo writes its progress to stderr, which PowerShell turns into error records; run it with the
# preference relaxed and check the exit code instead.
function Invoke-Cargo {
    param([string[]]$CargoArgs)
    $previous = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        & $cargo @CargoArgs 2>&1 | ForEach-Object { Write-Host $_ }
        return $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previous
    }
}

Push-Location $root
try {
    if ($Test) {
        $code = Invoke-Cargo @($Toolchain, "test", "--release", "--target", "x86_64-pc-windows-gnu")
        if ($code -ne 0) { throw "the tests failed (exit $code)" }
    }
    $code = Invoke-Cargo @($Toolchain, "build", "--release")
    if ($code -ne 0) { throw "the build failed (exit $code)" }

    $wasm = Join-Path $root "target\wasm32-unknown-unknown\release\m3e_figcraft.wasm"
    if (-not (Test-Path $wasm)) { throw "the module wasn't written: $wasm" }

    $dist = Join-Path $root "dist"
    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    Copy-Item $wasm (Join-Path $dist "m3e_figcraft.wasm") -Force
    Copy-Item (Join-Path $root "figcraft-plugin.json") $dist -Force
    $size = (Get-Item (Join-Path $dist "m3e_figcraft.wasm")).Length
    Write-Host ("built dist/ ({0:N0} bytes of WebAssembly)" -f $size)
} finally {
    Pop-Location
}
