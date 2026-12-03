# 选一个 m3e Canvas 项目 JSON 文件，把它压成分享链接并复制到剪贴板。
#
#   powershell -ExecutionPolicy Bypass -File tools/import-json.ps1
#   powershell -ExecutionPolicy Bypass -File tools/import-json.ps1 samples/pantry.m3e.json
#
# FigCraft 的插件没有文件系统权限，开不了「打开文件」对话框；这个脚本补上这一步：
# 选文件 → 读 JSON → 压成 #docz= 链接 → 复制到剪贴板。然后回到 FigCraft，
# 在「导入分享链接…」或「打开导入面板…」的输入框里 Ctrl+V、点导入。
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [string]$Path = "",
    [string]$Base = "https://lnkiai.github.io/m3e-canvas/"
)

$ErrorActionPreference = "Stop"

function Compress-Link([string]$Json, [string]$BaseUrl) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Json)
    $memory = New-Object IO.MemoryStream
    $deflate = New-Object IO.Compression.DeflateStream(
        $memory, [IO.Compression.CompressionMode]::Compress, $true)
    $deflate.Write($bytes, 0, $bytes.Length)
    $deflate.Close()
    $b64 = [Convert]::ToBase64String($memory.ToArray()).Replace('+', '-').Replace('/', '_').TrimEnd('=')
    return "$BaseUrl#docz=$b64"
}

if (-not $Path) {
    Add-Type -AssemblyName System.Windows.Forms | Out-Null
    $dialog = New-Object System.Windows.Forms.OpenFileDialog
    $dialog.Title = "选择 m3e Canvas 项目 JSON"
    $dialog.Filter = "m3e Canvas 项目 (*.json)|*.json|所有文件 (*.*)|*.*"
    $dialog.CheckFileExists = $true
    $dialog.Multiselect = $false
    if ($dialog.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK) {
        Write-Host "没有选文件，什么也没做。" -ForegroundColor DarkGray
        exit 0
    }
    $Path = $dialog.FileName
}

$full = (Resolve-Path -LiteralPath $Path).Path
$json = [IO.File]::ReadAllText($full, [Text.Encoding]::UTF8)
if (-not $json.TrimStart().StartsWith('{')) {
    throw "这个文件不像 m3e Canvas 的项目 JSON（它不以 { 开头）：$full"
}

$link = Compress-Link $json $Base
Set-Clipboard -Value $link
$bytes = [Text.Encoding]::UTF8.GetByteCount($json)
Write-Host ("已选文件：{0}" -f $full)
Write-Host ("JSON {0:N0} 字节，链接 {1:N0} 个字符" -f $bytes, $link.Length)
if ($link.Length -gt 10000) {
    Write-Warning ("链接超过 10,000 字符，FigCraft 的插件文本框放不下。" +
        "这个项目多半带了大图：把图片换成 http(s) 链接，或拆成几屏再试。")
} else {
    Write-Host ("链接已复制到剪贴板：在 FigCraft 里「导入分享链接…」或「打开导入面板…」，" +
        "Ctrl+V，再点导入。") -ForegroundColor Green
}
Write-Output $link
