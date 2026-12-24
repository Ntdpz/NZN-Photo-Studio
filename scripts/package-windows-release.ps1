# Package an already-built Windows x64 NSIS installer and Portable ZIP.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$package = Get-Content -Raw (Join-Path $root 'package.json') | ConvertFrom-Json
$version = $package.version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Expected a stable release version.' }
$tauri = Get-Content -Raw (Join-Path $root 'src-tauri/tauri.conf.json') | ConvertFrom-Json
# PowerShell 5.1 cannot deserialize npm's empty-string root package key.
$npmLock = Get-Content -Raw (Join-Path $root 'package-lock.json')
$cargo = Get-Content -Raw (Join-Path $root 'src-tauri/Cargo.toml')
$cargoLock = Get-Content -Raw (Join-Path $root 'src-tauri/Cargo.lock')
$packageEntry = 'name = "nzn-photo-studio"\r?\nversion = "' + [regex]::Escape($version) + '"'
$npmEntry = '"name": "nzn-photo-studio",\s+"version": "' + [regex]::Escape($version) + '"'
if ($tauri.version -ne $version -or
    [regex]::Matches($npmLock, $npmEntry).Count -ne 2 -or
    $cargo -notmatch $packageEntry -or $cargoLock -notmatch $packageEntry) {
    throw 'Release versions differ across manifests and lock files.'
}

$build = Join-Path $root 'src-tauri/target/x86_64-pc-windows-msvc/release'
$exe = Get-Item -LiteralPath (Join-Path $build 'nzn-photo-studio.exe')
$setup = Get-Item -LiteralPath (Join-Path $build "bundle/nsis/NZN-Frame_${version}_x64-setup.exe")
if ($exe.VersionInfo.ProductVersion -ne $version -or $setup.VersionInfo.ProductVersion -ne $version) {
    throw 'Build the matching EXE and NSIS installer before packaging.'
}

$dist = Join-Path $root ".test-output/releases/v$version"
if (Test-Path -LiteralPath $dist) { throw "Release output already exists at $dist. Archive it before repackaging." }
$portable = Join-Path $dist 'portable'
$licenses = Join-Path $portable 'licenses'
New-Item -ItemType Directory -Path $licenses | Out-Null
Copy-Item -LiteralPath $exe.FullName -Destination (Join-Path $portable 'NZN Photo Studio.exe')
Copy-Item -LiteralPath (Join-Path $root 'LICENSE') -Destination $portable
Copy-Item -LiteralPath (Join-Path $root 'src-tauri/assets/OFL-Sans.txt'), (Join-Path $root 'src-tauri/assets/OFL-Serif.txt') -Destination $licenses
Copy-Item -LiteralPath (Join-Path $root 'src-tauri/assets/brands/SOURCES.md') -Destination (Join-Path $licenses 'Camera-logos.md')
$prefix = "NZN-Photo-Studio-v$version-windows-x64"
$installerPath = Join-Path $dist "$prefix-setup.exe"
$zipPath = Join-Path $dist "$prefix-portable.zip"
Copy-Item -LiteralPath $setup.FullName -Destination $installerPath
Compress-Archive -Path (Join-Path $portable '*') -DestinationPath $zipPath

$verification = Join-Path $dist 'verification'
Expand-Archive -LiteralPath $zipPath -DestinationPath $verification
$sourceHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $exe.FullName).Hash
$zipHash = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $verification 'NZN Photo Studio.exe')).Hash
if ($sourceHash -ne $zipHash) { throw 'The EXE in the Portable ZIP differs from the built EXE.' }

Get-FileHash -Algorithm SHA256 -LiteralPath $installerPath, $zipPath |
    ForEach-Object { "{0}  {1}" -f $_.Hash.ToLowerInvariant(), (Split-Path -Leaf $_.Path) } |
    Set-Content -Encoding ascii (Join-Path $dist 'SHA256SUMS.txt')
Write-Output $dist
