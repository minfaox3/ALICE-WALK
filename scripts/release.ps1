#Requires -Version 5.1
# Build the Windows x64 release locally. Nothing is committed or uploaded.
[CmdletBinding()]
param([string] $OutputDirectory)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$triple = 'x86_64-pc-windows-msvc'
$previousFlags = $env:CARGO_ENCODED_RUSTFLAGS
if ($OutputDirectory) {
    $OutputDirectory = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
}

Push-Location -LiteralPath $root
try {
    $json = cargo metadata --locked --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata failed.' }
    $metadata = $json | ConvertFrom-Json
    $package = $metadata.packages | Where-Object { $_.name -eq 'alice-walk' }
    $version = $package.version
    if ($package.license -ne 'MIT') { throw 'Review the project license before packaging.' }

    # Use static CRT linkage, a reproducible PE timestamp and neutral source paths.
    # These flags are scoped to this script and the Windows target.
    $homeDir = [Environment]::GetFolderPath('UserProfile')
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $homeDir '.cargo' }
    $flags = @(
        '-Ctarget-feature=+crt-static'
        '-Clink-arg=/Brepro'
        "--remap-path-prefix=$homeDir=user"
        "--remap-path-prefix=$cargoHome=cargo"
        "--remap-path-prefix=$root=."
        "--remap-path-prefix=$($metadata.target_directory)=target"
    )
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
    cargo build --release --locked --no-default-features --target $triple
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed.' }

    $build = Join-Path $metadata.target_directory "$triple\release\alice-walk.exe"
    $info = (Get-Item -LiteralPath $build).VersionInfo
    if ($info.ProductVersion -ne $version -or $info.FileVersion -ne $version) {
        throw 'The version in app.rc must match Cargo.toml.'
    }
    if (-not $OutputDirectory) { $OutputDirectory = Join-Path $root "dist\v$version" }
    [void][IO.Directory]::CreateDirectory($OutputDirectory)
    $exe = Join-Path $OutputDirectory 'ALICE-Walk.exe'
    $zip = Join-Path $OutputDirectory "ALICE-Walk-v$version-windows-x64.zip"
    $manifest = Join-Path $OutputDirectory 'SHA256SUMS.txt'
    $files = [ordered]@{
        'ALICE-Walk.exe' = $build
        'LICENSE' = (Join-Path $root 'LICENSE')
        'THIRD-PARTY.txt' = (Join-Path $root 'THIRD-PARTY.txt')
        'README.md' = (Join-Path $root 'README.md')
        'docs/alice-walk.gif' = (Join-Path $root 'docs\alice-walk.gif')
    }

    # An explicit list excludes preferences, debug files and the live-test build.
    # SOURCE_DATE_EPOCH optionally pins the ZIP timestamps across build dates.
    $stamp = [DateTimeOffset]::new([DateTime]::UtcNow.Date)
    if ($env:SOURCE_DATE_EPOCH) {
        $stamp = [DateTimeOffset]::FromUnixTimeSeconds([long]$env:SOURCE_DATE_EPOCH)
        if ($stamp.Year -lt 1980) { $stamp = [DateTimeOffset]::FromUnixTimeSeconds(315532800) }
    }
    Add-Type -AssemblyName System.IO.Compression
    $buffer = [IO.MemoryStream]::new()
    try {
        $archive = [IO.Compression.ZipArchive]::new($buffer, [IO.Compression.ZipArchiveMode]::Create, $true)
        try {
            foreach ($item in $files.GetEnumerator()) {
                $entry = $archive.CreateEntry($item.Key, [IO.Compression.CompressionLevel]::Optimal)
                $entry.LastWriteTime = $stamp
                $stream = $entry.Open()
                try {
                    $bytes = [IO.File]::ReadAllBytes($item.Value)
                    $stream.Write($bytes, 0, $bytes.Length)
                } finally { $stream.Dispose() }
            }
        } finally { $archive.Dispose() }
        [IO.File]::Copy($build, $exe, $true)
        [IO.File]::WriteAllBytes($zip, $buffer.ToArray())
    } finally { $buffer.Dispose() }

    $lines = foreach ($path in @($exe, $zip)) {
        $digest = (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash.ToLowerInvariant()
        '{0}  {1}' -f $digest, [IO.Path]::GetFileName($path)
    }
    $lf = [string][char]10
    [IO.File]::WriteAllText($manifest, ($lines -join $lf) + $lf, [Text.Encoding]::ASCII)
    Write-Output "Release files in $OutputDirectory"
    Write-Output $lines
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $previousFlags
    Pop-Location
}
