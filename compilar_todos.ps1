# ==============================================================================
# Script de Ejecución Rápida: Compilar TPs y TFG — SIA (UNCo CURZAS)
# ==============================================================================

param(
    [switch]$Pdf,
    [switch]$Word,
    [switch]$Watch,
    [switch]$All,
    [switch]$Typst,
    [switch]$Sia,
    [switch]$Audit,
    [switch]$Serve
)

$siaExe = Join-Path $PSScriptRoot "tools\sia\bin\sia.exe"

if ($Audit -or $Serve -or $Sia) {
    if (-not (Test-Path $siaExe)) {
        $env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "sia-target"
        cargo build --release --manifest-path (Join-Path $PSScriptRoot "tools\sia\Cargo.toml") --offline
        if ($LASTEXITCODE -eq 0) {
            New-Item -ItemType Directory -Force -Path (Split-Path $siaExe) | Out-Null
            Copy-Item "$env:CARGO_TARGET_DIR\release\sia.exe", "$env:CARGO_TARGET_DIR\release\sia-filter.exe" (Split-Path $siaExe) -Force
        }
    }

    if ($Audit) { & $siaExe audit; exit $LASTEXITCODE }
    if ($Serve) { & $siaExe serve; exit $LASTEXITCODE }

    $siaArgs = @()
    if ($Watch) { $siaArgs += "watch" } else { $siaArgs += "build" }
    if ($Pdf -or $Typst) { $siaArgs += "--pdf" }
    if ($Word) { $siaArgs += "--word" }
    & $siaExe @siaArgs
    exit $LASTEXITCODE
}

$cmdArgs = @()
if ($Watch) { $cmdArgs += "--watch" }
if ($Pdf -or $Typst) { $cmdArgs += "--pdf" }
if ($Word) { $cmdArgs += "--word" }
if ($All) { $cmdArgs += "--all" }

python compilar_todos.py @cmdArgs
exit $LASTEXITCODE
