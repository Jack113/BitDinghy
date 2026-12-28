# Points the Scoop file (bucket\bitdinghy.json) and the winget files at a PUBLISHED release:
#
#   .\packaging\update.ps1 0.2.1
#
# It downloads the release's zip, checks it against the release's SHA256SUMS.txt (made by GitHub's
# release workflow), and writes the version, the addresses, the checksum and where the programs are
# in the zip. Running it again for the same version changes nothing.
param([Parameter(Mandatory)] [ValidatePattern('^\d+\.\d+\.\d+$')] [string] $Version)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$zip = "BitDinghy-$Version-windows-x64.zip"
$from = "https://github.com/Jack113/BitDinghy/releases/download/v$Version"
$work = Join-Path ([IO.Path]::GetTempPath()) "bitdinghy-packages-$PID"
New-Item -ItemType Directory $work | Out-Null
try {
    Invoke-WebRequest -UseBasicParsing "$from/SHA256SUMS.txt" -OutFile "$work/sums.txt"
    Invoke-WebRequest -UseBasicParsing "$from/$zip" -OutFile "$work/$zip"
    $line = Get-Content "$work/sums.txt" | Where-Object { $_ -match "^[0-9a-f]{64}\s+\*?$([regex]::Escape($zip))\s*$" }
    if (@($line).Count -ne 1) { throw "No checksum for $zip in SHA256SUMS.txt" }
    $hash = $line.Substring(0, 64)
    if ((Get-FileHash -Algorithm SHA256 "$work/$zip").Hash -ne $hash) { throw "$zip doesn't match its checksum" }

    # Up to 0.2.0 the programs were in a folder inside the zip.
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [IO.Compression.ZipFile]::OpenRead("$work/$zip")
    try { $names = $archive.Entries.FullName -replace '\\', '/' } finally { $archive.Dispose() }
    $window = @($names | Where-Object { $_ -match '(^|/)BitDinghy\.exe$' })
    if ($window.Count -ne 1) { throw "Expected one BitDinghy.exe in $zip" }
    $folder = $window[0] -replace '/?BitDinghy\.exe$', ''
} finally {
    Remove-Item -Recurse -Force $work
}

$root = Split-Path $PSScriptRoot -Parent
$utf8 = New-Object Text.UTF8Encoding $false
$scoop = Join-Path $root 'bucket/bitdinghy.json'
$old = ([IO.File]::ReadAllText($scoop) | ConvertFrom-Json).version
foreach ($file in $scoop, (Get-ChildItem "$PSScriptRoot/winget/*.yaml").FullName | ForEach-Object { $_ }) {
    $text = [IO.File]::ReadAllText($file).Replace("`r`n", "`n")
    $text = $text -replace "(?<![\d.])$([regex]::Escape($old))(?![\d.])", $Version
    if ($file -eq $scoop) {
        $text = $text -replace '"hash": "[0-9a-fA-F]{64}"', "`"hash`": `"$hash`""
        $text = $text -replace "\n    `"extract_dir`": `"[^`"]*`",", ''
        if ($folder) { $text = $text -replace "\n    `"bin`":", "`n    `"extract_dir`": `"$folder`",`n    `"bin`":" }
    } else {
        $text = $text -replace '(InstallerSha256: )\S+', "`${1}$($hash.ToUpperInvariant())"
        $text = $text -replace '(RelativeFilePath: )(?:.*\\)?(\w+\.exe)', "`${1}$(if ($folder) { "$folder\" })`$2"
    }
    [IO.File]::WriteAllText($file, $text, $utf8)
    "Wrote $file"
}
"BitDinghy $Version, SHA256 $hash"
