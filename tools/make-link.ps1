# Turns an m3e Canvas project file into a share link, for trying the plugin.
#
#   powershell -ExecutionPolicy Bypass -File tools/make-link.ps1 samples/pantry.m3e.json
#
# The canvas keeps a design in the URL fragment: `#docz=` carries the document as JSON, deflated
# (`deflate-raw`) and base64url-encoded without padding — the same thing its Share ▸ Copy link does.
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
Write-Host ("{0:N0} bytes of JSON, {1:N0} characters of link" -f $bytes.Length, $link.Length) -ForegroundColor DarkGray
