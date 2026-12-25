$ErrorActionPreference = 'Stop'
$env:DOTNET_CLI_HOME = Join-Path $PSScriptRoot '.tools/cli'
$env:DOTNET_CLI_TELEMETRY_OPTOUT = '1'
$sdk = Join-Path $PSScriptRoot '.tools/dotnet/dotnet.exe'
if (-not (Test-Path -LiteralPath $sdk)) { $sdk = 'dotnet' }
& $sdk build (Join-Path $PSScriptRoot 'src/DeskControl.Desktop/DeskControl.Desktop.csproj') -c Release -o (Join-Path $PSScriptRoot 'artifacts/deck-preview')
if ($LASTEXITCODE -ne 0) { throw 'Build failed' }



