$ErrorActionPreference = 'Stop'
$exePath = Join-Path $PSScriptRoot 'MacroMasterHUD.exe'
if (Test-Path -LiteralPath $exePath -PathType Leaf) {
    Start-Process -FilePath $exePath -Verb RunAs -Wait
    return
}
$scriptPath = Join-Path $PSScriptRoot 'MacroMasterHUD.ps1'
if (-not (Test-Path -LiteralPath $scriptPath -PathType Leaf)) {
    throw "Macro Master HUD executable or script was not found beside the administrator launcher."
}
$argumentList = '-NoProfile -STA -ExecutionPolicy Bypass -File "{0}"' -f $scriptPath
Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList $argumentList -Wait