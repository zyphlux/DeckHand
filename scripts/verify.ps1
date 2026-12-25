$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$app = Join-Path $root 'artifacts/deck-preview/DeskControl.Desktop.exe'
$output = Join-Path $root 'artifacts'
New-Item -ItemType Directory -Force $output | Out-Null
$reportPath = Join-Path $output 'm0-diagnostics.json'
# Console invocation waits for this diagnostic-only application mode to finish.
& $app --diagnose $reportPath | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'Diagnostic process failed' }
$report = Get-Content -LiteralPath $reportPath -Raw -Encoding UTF8 | ConvertFrom-Json
if ($report.audio.Error) { throw $report.audio.Error }
if ($report.audio.Volume -lt 0 -or $report.audio.Volume -gt 1) { throw 'Invalid endpoint volume' }
foreach ($display in $report.displays) {
    if ($display.BrightnessSupported -and ($display.Current -lt $display.Minimum -or $display.Current -gt $display.Maximum)) { throw 'Invalid brightness range' }
}
if ($report.bluetoothError) { throw $report.bluetoothError }
& $app --layout-test (Join-Path $output 'layout') | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'Layout render failed' }
foreach ($size in @('360x320','480x640','960x540')) {
    if (-not (Test-Path -LiteralPath (Join-Path $output "layout/layout-$size.png"))) { throw "Missing render $size" }
}
Write-Output "Read-only verification passed: $($report.audio.Devices.Count) audio endpoints, $($report.displays.Count) displays, $($report.bluetooth.Count) Bluetooth sources. Writes/playback not tested."



