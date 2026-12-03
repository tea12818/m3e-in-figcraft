# 把一份 m3e Canvas 项目文件转成分享链接，方便试用插件。
#
#   powershell -ExecutionPolicy Bypass -File tools/make-link.ps1 samples/pantry.m3e.json
#
# 画布把设计放在 URL 片段里：`#docz=` 后面是文档 JSON，先 deflate（`deflate-raw`）、
# 再做无填充 base64url —— 和它 Share ▸ Copy link 做的是同一件事。
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true, Position = 0)]
    [string]$Path,
    [string]$Base = "https://lnkiai.github.io/m3e-canvas/"
)

$ErrorActionPreference = "Stop"
$json = [IO.File]::ReadAllText((Resolve-Path $Path), [Text.Encoding]::UTF8)
$bytes = [Text.Encoding]::UTF8.GetBytes($json)
$memory = New-Object IO.MemoryStream
$deflate = New-Object IO.Compression.DeflateStream($memory, [IO.Compression.CompressionMode]::Compress, $true)
$deflate.Write($bytes, 0, $bytes.Length)
$deflate.Close()
$b64 = [Convert]::ToBase64String($memory.ToArray()).Replace('+', '-').Replace('/', '_').TrimEnd('=')
$link = "$Base#docz=$b64"
Write-Output $link
Write-Host ("JSON {0:N0} 字节，链接 {1:N0} 个字符" -f $bytes.Length, $link.Length) -ForegroundColor DarkGray
