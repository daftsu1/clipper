# Arma el zip del release de Clipper y su archivo .sha256.
# Lo usa el workflow de GitHub Actions (.github/workflows/release.yml); tambien sirve en local.
#
#   pwsh scripts/empaquetar.ps1 -Version 0.1.2 -Exe <clipper.exe> -FfmpegDir <carpeta de la compilacion de Gyan> -Out dist
#
# -FfmpegDir es la carpeta extraida de ffmpeg-<ver>-full_build.zip (contiene bin\ffmpeg.exe, LICENSE y README.txt).
param(
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [string] $Exe,
    [Parameter(Mandatory)] [string] $FfmpegDir,
    [string] $Out = 'dist'
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$name = "Clipper-$Version-win64"
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$stage = Join-Path $Out $name
Remove-Item $stage, "$stage.zip", "$stage.zip.sha256" -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force "$stage\bin", "$stage\ffmpeg-licencia" | Out-Null

Copy-Item $Exe "$stage\clipper.exe"
Copy-Item "$FfmpegDir\bin\ffmpeg.exe" "$stage\bin\ffmpeg.exe"
Copy-Item "$repo\README.md" "$stage\LEEME.md"
Copy-Item "$repo\docs\LEEME.txt" "$stage\LEEME.txt"
Copy-Item "$repo\LICENSE" "$stage\LICENSE"
Copy-Item "$repo\THIRD_PARTY_NOTICES.md" "$stage\THIRD_PARTY_NOTICES.md"
Copy-Item "$FfmpegDir\LICENSE" "$stage\ffmpeg-licencia\LICENSE-GPLv3.txt"
Copy-Item "$FfmpegDir\README.txt" "$stage\ffmpeg-licencia\README-ffmpeg-gyan.txt"

$ffver = (Split-Path $FfmpegDir -Leaf) -replace '^ffmpeg-', ''
$m = Select-String -Path "$FfmpegDir\README.txt" -Pattern 'Source Code:\s*(\S+)' | Select-Object -First 1
$src = if ($m) { $m.Matches[0].Groups[1].Value } else { 'https://github.com/FFmpeg/FFmpeg (ver README-ffmpeg-gyan.txt)' }
$fuente = "Codigo fuente de esta compilacion de FFmpeg: $src`r`n" +
          "Compilacion: https://www.gyan.dev/ffmpeg/builds/ (version $ffver)`r`n" +
          "Licencia: GNU GPL v3 (ver LICENSE-GPLv3.txt). Clipper ejecuta ffmpeg como programa independiente.`r`n"
[IO.File]::WriteAllText("$stage\ffmpeg-licencia\CODIGO-FUENTE.txt", $fuente, (New-Object Text.UTF8Encoding($false)))

Push-Location $Out
try { & "$env:SystemRoot\System32\tar.exe" -a -cf "$name.zip" $name; if ($LASTEXITCODE) { throw "tar fallo ($LASTEXITCODE)" } }
finally { Pop-Location }

$zip = "$stage.zip"
$h = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
[IO.File]::WriteAllText("$zip.sha256", "$h  $name.zip`r`n", (New-Object Text.UTF8Encoding($false)))
Remove-Item $stage -Recurse -Force
"zip: $zip ({0:N1} MB)" -f ((Get-Item $zip).Length / 1MB)
"sha256: $h"
