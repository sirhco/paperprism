$ErrorActionPreference = 'Stop'
$toolsDir   = "$(Split-Path -Parent $MyInvocation.MyCommand.Definition)"
$packageVersion = '0.1.0'
$url64       = "https://github.com/chrisolson/paperprism/releases/download/v${packageVersion}/paperprism-x86_64-pc-windows-msvc.zip"
$checksum64  = 'REPLACE_WITH_X86_64_WINDOWS_SHA'

$packageArgs = @{
    packageName    = 'paperprism'
    unzipLocation  = $toolsDir
    url64bit       = $url64
    checksum64     = $checksum64
    checksumType64 = 'sha256'
}

Install-ChocolateyZipPackage @packageArgs

# The zip extracts to a per-arch subdirectory (e.g. paperprism-x86_64-pc-windows-msvc/).
# Shim each .exe so Chocolatey adds it to PATH.
$extractDir = Join-Path $toolsDir 'paperprism-x86_64-pc-windows-msvc'
foreach ($exe in @('paperprism.exe', 'paperprism-mcp.exe', 'paperprism-studio.exe')) {
    $path = Join-Path $extractDir $exe
    if (Test-Path $path) {
        Install-BinFile -Name ([System.IO.Path]::GetFileNameWithoutExtension($exe)) -Path $path
    } else {
        Write-Warning "expected $path missing"
    }
}
