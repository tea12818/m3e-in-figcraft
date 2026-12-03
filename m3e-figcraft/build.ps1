# 构建插件，并把可以导入的文件夹放进 `dist/`。
#
#   powershell -ExecutionPolicy Bypass -File build.ps1
#   powershell -ExecutionPolicy Bypass -File build.ps1 -Test
#
# FigCraft 加载的是 WebAssembly 模块，所以必须装 wasm32-unknown-unknown 这个 Rust 目标：
# 脚本缺了就自动装，然后构建模块，把清单和模块一起拷进 `dist/`。
# 要导入的是 *dist/figcraft-plugin.json*：仓库根目录那份清单旁边没有模块，
# FigCraft 会报「没有 WebAssembly 模块」：
#
#   FigCraft ▸ Plugins ▸ Development ▸ Import plugin from manifest… ▸ dist/figcraft-plugin.json
[CmdletBinding()]
param(
    [string]$Toolchain = "",
    [switch]$Test
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$wasmTarget = "wasm32-unknown-unknown"

# Rust 按用户安装，从没加载过配置的 shell 里跑脚本时 `~/.cargo/bin` 往往不在 PATH 上。
# 先找那里，再退回 PATH。
function Find-RustTool([string]$Name) {
    $local = Join-Path $env:USERPROFILE ".cargo\bin\$Name.exe"
    if (Test-Path $local) { return $local }
    $found = Get-Command $Name -ErrorAction SilentlyContinue
    if ($found) { return $found.Source }
    return $null
}

$cargo = Find-RustTool "cargo"
$rustup = Find-RustTool "rustup"
if (-not $cargo) {
    throw "找不到 cargo：请先装 Rust（https://rustup.rs），再跑这个脚本"
}

# 能链接测试的宿主工具链。没有 Visual Studio 的 C++ 工具时，GNU 宿主工具链是能用的那个，
# 所以装了它就优先用。
if (-not $Toolchain) {
    $installed = @()
    if ($rustup) {
        $installed = @(& $rustup toolchain list 2>$null | ForEach-Object { ($_ -split '\s+')[0] })
    }
    if ($installed -contains "stable-x86_64-pc-windows-gnu") {
        $Toolchain = "+stable-x86_64-pc-windows-gnu"
    } elseif ($installed -contains "stable-x86_64-pc-windows-msvc") {
        $Toolchain = "+stable-x86_64-pc-windows-msvc"
    } else {
        $Toolchain = "+stable"
    }
}
$toolchainName = $Toolchain.TrimStart('+')

# cargo 把进度写到 stderr，PowerShell 会把它当成错误记录；这里放宽 preference，只看退出码。
function Invoke-Cargo {
    param([string[]]$CargoArgs)
    $previous = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        & $cargo $CargoArgs 2>&1 | ForEach-Object { Write-Host $_ }
        return $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previous
    }
}

# 没有 wasm32 标准库时，构建会以「can't find crate for 'std'」失败，`dist/` 也就没有模块，
# FigCraft 会把它当成「没有 wasm 的插件」。所以先补上；已经装了的话 `rustup target add`
# 什么也不做。
function Add-WasmTarget {
    if (-not $rustup) {
        Write-Warning "找不到 rustup，没法检查 $wasmTarget；请手动执行：rustup target add $wasmTarget"
        return
    }
    $previous = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        & $rustup target add $wasmTarget --toolchain $toolchainName 2>&1 | ForEach-Object { Write-Host $_ }
        if ($LASTEXITCODE -ne 0) {
            Write-Warning "$wasmTarget 没装上，rustup 也加不上（离线？）；没有它构建会失败"
        }
    } finally {
        $ErrorActionPreference = $previous
    }
}

Push-Location $root
try {
    Add-WasmTarget

    if ($Test) {
        # 单元测试在宿主上跑：`.cargo/config.toml` 的默认目标是 wasm。
        $hostTarget = ""
        if ($toolchainName -match "windows-gnu") { $hostTarget = "x86_64-pc-windows-gnu" }
        elseif ($toolchainName -match "windows-msvc") { $hostTarget = "x86_64-pc-windows-msvc" }
        $testArgs = @($Toolchain, "test", "--release")
        if ($hostTarget) { $testArgs += @("--target", $hostTarget) }
        $code = Invoke-Cargo $testArgs
        if ($code -ne 0) { throw "单元测试失败（退出码 $code）" }
    }

    $code = Invoke-Cargo @($Toolchain, "build", "--release", "--target", $wasmTarget)
    if ($code -ne 0) {
        throw "构建失败（退出码 $code）：需要先装 $wasmTarget（rustup target add $wasmTarget）"
    }

    $wasm = Join-Path $root "target\$wasmTarget\release\m3e_figcraft.wasm"
    if (-not (Test-Path $wasm)) { throw "没有生成模块：$wasm" }

    $dist = Join-Path $root "dist"
    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    Copy-Item $wasm (Join-Path $dist "m3e_figcraft.wasm") -Force
    Copy-Item (Join-Path $root "figcraft-plugin.json") $dist -Force

    # 清单里的 `main` 是相对清单解析的：两个文件必须都在 `dist/` 里，否则 FigCraft
    # 导入的是一个没有 wasm 可跑的插件。
    $manifest = Get-Content (Join-Path $dist "figcraft-plugin.json") -Raw -Encoding UTF8 | ConvertFrom-Json
    $module = Join-Path $dist $manifest.main
    if (-not (Test-Path $module)) {
        throw "清单里写的是 '$($manifest.main)'，但 dist/ 里没有这个文件"
    }
    $size = (Get-Item $module).Length
    if ($size -le 0) { throw "dist/ 里的模块是空的" }
    Write-Host ("已生成 dist/（{0:N0} 字节 WebAssembly）" -f $size)
    Write-Host ""
    Write-Host "在 FigCraft 里导入："
    Write-Host "  Plugins ▸ Development ▸ Import plugin from manifest…"
    Write-Host ("  {0}" -f (Join-Path $dist "figcraft-plugin.json"))
} finally {
    Pop-Location
}
