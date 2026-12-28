$env:PATH += ";$env:USERPROFILE\.cargo\bin"

$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (-not (Test-Path $vswhere)) {
    Write-Host "vswhere.exe introuvable. Installation des Build Tools..." -ForegroundColor Yellow
    winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
}

$vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $vsPath) {
    Write-Host "Le composant C++ (VCTools) manque. Ouvre Visual Studio Installer et coche 'Developpement Desktop en C++'." -ForegroundColor Red
    exit 1
}

$vcvars = Join-Path $vsPath "VC\Auxiliary\Build\vcvars64.bat"
if (-not (Test-Path $vcvars)) {
    Write-Host "vcvars64.bat introuvable dans $vsPath" -ForegroundColor Red
    exit 1
}

Write-Host "Chargement de l'environnement MSVC depuis $vcvars..." -ForegroundColor Cyan
cmd /c "`"$vcvars`" && set" | ForEach-Object {
    if ($_ -match "^([^=]+)=(.*)$") {
        [System.Environment]::SetEnvironmentVariable($matches[1], $matches[2], "Process")
    }
}

Write-Host "Lancement de cargo run..." -ForegroundColor Green
cargo run
