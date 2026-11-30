param(
    [string]$Version = "",
    [switch]$DownloadDeps
)

$ErrorActionPreference = "Stop"

$RootDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $RootDir

if ([string]::IsNullOrWhiteSpace($Version)) {
    $CargoToml = Get-Content (Join-Path $RootDir "Cargo.toml") -Raw
    if ($CargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        $Version = "0.1.0"
    }
}

$AppName = "Helium"
$DistDir = Join-Path $RootDir "dist"
$StageDir = Join-Path $DistDir "$AppName-windows-x64"
$ZipPath = Join-Path $DistDir "$AppName-$Version-windows-x64.zip"

Write-Host "Building $AppName $Version for Windows (x64) in release mode..."

# Strip local home/workspace paths from panic and dependency strings in the binary.
$HomePrefix = $env:USERPROFILE -replace '\\', '/'
$RootPrefix = $RootDir -replace '\\', '/'
$RemapFlags = "--remap-path-prefix=$env:USERPROFILE=/build --remap-path-prefix=$HomePrefix=/build --remap-path-prefix=$RootDir=/src --remap-path-prefix=$RootPrefix=/src"
if ($env:RUSTFLAGS) {
    $env:RUSTFLAGS = "$RemapFlags $($env:RUSTFLAGS)"
} else {
    $env:RUSTFLAGS = $RemapFlags
}

cargo build --release
if ($LASTEXITCODE -ne 0) {
    throw "cargo build --release failed with exit code $LASTEXITCODE"
}

if (Test-Path $StageDir) {
    Remove-Item -Recurse -Force $StageDir
}
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

$BuiltExe = Join-Path $RootDir "target\release\helium.exe"
if (-not (Test-Path $BuiltExe)) {
    throw "Expected release binary not found at $BuiltExe"
}
Copy-Item $BuiltExe (Join-Path $StageDir "$AppName.exe") -Force

if ($env:BUNDLE_DEPS -ne "0") {
    $Deps = @("yt-dlp.exe", "ffmpeg.exe", "ffprobe.exe")
    foreach ($Bin in $Deps) {
        $Cmd = Get-Command $Bin -ErrorAction SilentlyContinue
        if ($Cmd) {
            Write-Host "Bundling $Bin from $($Cmd.Source)"
            Copy-Item $Cmd.Source (Join-Path $StageDir $Bin) -Force
        }
    }

    if ($DownloadDeps) {
        $YtDlpTarget = Join-Path $StageDir "yt-dlp.exe"
        if (-not (Test-Path $YtDlpTarget)) {
            Write-Host "Downloading yt-dlp.exe from official release..."
            Invoke-WebRequest -Uri "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe" -OutFile $YtDlpTarget -UseBasicParsing
        }

        $FfmpegTarget = Join-Path $StageDir "ffmpeg.exe"
        $FfprobeTarget = Join-Path $StageDir "ffprobe.exe"
        if ((-not (Test-Path $FfmpegTarget)) -or (-not (Test-Path $FfprobeTarget))) {
            Write-Host "Downloading ffmpeg essentials archive..."
            $FfmpegZip = Join-Path $env:TEMP "ffmpeg-release-essentials.zip"
            $FfmpegExtract = Join-Path $env:TEMP "ffmpeg-extract"
            Invoke-WebRequest -Uri "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip" -OutFile $FfmpegZip -UseBasicParsing
            if (Test-Path $FfmpegExtract) {
                Remove-Item -Recurse -Force $FfmpegExtract
            }
            Expand-Archive -Path $FfmpegZip -DestinationPath $FfmpegExtract -Force
            $FoundFfmpeg = Get-ChildItem -Path $FfmpegExtract -Recurse -Filter "ffmpeg.exe" | Select-Object -First 1
            $FoundFfprobe = Get-ChildItem -Path $FfmpegExtract -Recurse -Filter "ffprobe.exe" | Select-Object -First 1
            if ($FoundFfmpeg) { Copy-Item $FoundFfmpeg.FullName $FfmpegTarget -Force }
            if ($FoundFfprobe) { Copy-Item $FoundFfprobe.FullName $FfprobeTarget -Force }
            Remove-Item -Recurse -Force $FfmpegExtract -ErrorAction SilentlyContinue
            Remove-Item -Force $FfmpegZip -ErrorAction SilentlyContinue
        }
    }
}

$ReadmeText = @"
Helium Downloader v$Version (Windows x64)
=========================================

1. Extract this entire folder somewhere permanent (for example C:\Users\<you>\Apps\Helium).
2. Run Helium.exe.
3. By default downloads are saved to your Downloads\Helium folder.
   If yt-dlp.exe / ffmpeg.exe are beside Helium.exe, they are used automatically;
   otherwise Helium falls back to yt-dlp / ffmpeg on PATH or winget/choco/scoop.
"@
Set-Content -Path (Join-Path $StageDir "README.txt") -Value $ReadmeText -Encoding UTF8

if (Test-Path $ZipPath) {
    Remove-Item -Force $ZipPath
}
Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -CompressionLevel Optimal

Write-Host "Created Windows package: $ZipPath"
