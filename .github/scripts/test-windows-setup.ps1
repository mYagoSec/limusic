[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$SetupPath
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Assert-True {
    param([bool]$Condition, [string]$Message)
    if (-not $Condition) { throw $Message }
}

function Assert-PathExists {
    param([string]$Path, [string]$Label)
    if (-not (Test-Path -LiteralPath $Path)) { throw "$Label is missing: $Path" }
}

function Assert-PathMissing {
    param([string]$Path, [string]$Label)
    if (Test-Path -LiteralPath $Path) { throw "$Label unexpectedly exists: $Path" }
}

function Test-RegistryKey {
    param([string]$SubKey)
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($SubKey)
    if ($null -eq $key) { return $false }
    try { return $true } finally { $key.Dispose() }
}

function Get-RegistryValue {
    param([string]$SubKey, [string]$Name)
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($SubKey)
    if ($null -eq $key) { return $null }
    try { return $key.GetValue($Name, $null) } finally { $key.Dispose() }
}

function Set-RegistryValue {
    param([string]$SubKey, [string]$Name, [string]$Value)
    $key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($SubKey)
    if ($null -eq $key) { throw "Could not create HKCU\$SubKey" }
    try {
        $key.SetValue($Name, $Value, [Microsoft.Win32.RegistryValueKind]::String)
    } finally {
        $key.Dispose()
    }
}

function Assert-RegistryValue {
    param([string]$SubKey, [string]$Name, [string]$Expected, [string]$Label)
    $actual = Get-RegistryValue -SubKey $SubKey -Name $Name
    if ($null -eq $actual -or [string]$actual -cne $Expected) {
        throw "$Label changed or is missing. Expected '$Expected', got '$actual'."
    }
}

function Assert-RegistryKeyMissing {
    param([string]$SubKey, [string]$Label)
    if (Test-RegistryKey -SubKey $SubKey) { throw "$Label was not removed: HKCU\$SubKey" }
}

$setup = (Resolve-Path -LiteralPath $SetupPath).Path
$localAppData = $env:LOCALAPPDATA
$appData = $env:APPDATA
$startMenu = Join-Path $appData 'Microsoft\Windows\Start Menu\Programs'

$installDir = Join-Path $localAppData 'Programs\Limusic mYagoSec'
$upstreamInstall = Join-Path $localAppData 'Programs\Limusic Native'
$upstreamProfile = Join-Path $appData 'com.limusic.desktop'
$forkProfile = Join-Path $appData 'com.myagosec.limusic'
$forkShortcut = Join-Path $startMenu 'Limusic (mYagoSec).lnk'
$upstreamShortcut = Join-Path $startMenu 'Limusic.lnk'

$runKey = 'Software\Microsoft\Windows\CurrentVersion\Run'
$upstreamProtocol = 'Software\Classes\limusic'
$forkProtocol = 'Software\Classes\limusic-myagosec'
$upstreamUninstallNative = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\LimusicNative'
$upstreamUninstallClassic = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\limusic'
$forkUninstall = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\LimusicMyagoSec'
$forkAppId = 'Software\Classes\AppUserModelId\com.myagosec.limusic'

# Never overwrite an existing profile, installation, shortcut or registry entry on the runner.
foreach ($path in @($installDir, $upstreamInstall, $upstreamProfile, $forkProfile, $forkShortcut, $upstreamShortcut)) {
    Assert-PathMissing -Path $path -Label 'Pre-existing canary path'
}
foreach ($keyPath in @($upstreamProtocol, $forkProtocol, $upstreamUninstallNative, $upstreamUninstallClassic, $forkUninstall, $forkAppId)) {
    Assert-True (-not (Test-RegistryKey -SubKey $keyPath)) "Pre-existing canary registry key: HKCU\$keyPath"
}
foreach ($valueName in @('limusic', 'limusic-myagosec')) {
    Assert-True ($null -eq (Get-RegistryValue -SubKey $runKey -Name $valueName)) "Pre-existing Run value: $valueName"
}

New-Item -ItemType Directory -Force -Path $startMenu | Out-Null
New-Item -ItemType Directory -Force -Path $upstreamInstall | Out-Null
Set-Content -LiteralPath (Join-Path $upstreamInstall 'upstream-canary.txt') -Value 'keep upstream installation'
New-Item -ItemType Directory -Force -Path $upstreamProfile | Out-Null
Set-Content -LiteralPath (Join-Path $upstreamProfile 'upstream-canary.txt') -Value 'keep upstream profile'
Set-Content -LiteralPath $upstreamShortcut -Value 'upstream Start Menu canary'

Set-RegistryValue -SubKey $upstreamProtocol -Name '' -Value 'URL:Upstream Limusic canary'
Set-RegistryValue -SubKey $upstreamProtocol -Name 'URL Protocol' -Value ''
Set-RegistryValue -SubKey "$upstreamProtocol\shell\open\command" -Name '' -Value '"C:\Upstream\Limusic\limusic.exe" "%1"'
Set-RegistryValue -SubKey $upstreamUninstallNative -Name 'DisplayName' -Value 'Upstream Limusic Native canary'
Set-RegistryValue -SubKey $upstreamUninstallClassic -Name 'DisplayName' -Value 'Upstream Limusic classic canary'
$upstreamRunCommand = '"C:\Upstream\Limusic\limusic.exe" --autostart'
Set-RegistryValue -SubKey $runKey -Name 'limusic' -Value $upstreamRunCommand

Write-Host 'Installing the fork Setup silently...'
$installProcess = Start-Process -FilePath $setup -ArgumentList '/S' -Wait -PassThru
Assert-True ($installProcess.ExitCode -eq 0) "Setup failed with exit code $($installProcess.ExitCode)"

Assert-PathExists -Path $installDir -Label 'Fork install directory'
$nativeExe = Join-Path $installDir 'limusic-native.exe'
foreach ($file in @(
    'limusic-native.exe', 'limusic-login.exe', 'limusic-loop-test.exe', 'Test-LoopPlayer.ps1', 'libmpv-2.dll',
    'vcruntime140.dll', 'vcruntime140_1.dll', 'msvcp140.dll',
    'msvcp140_1.dll', 'uninstall.exe'
)) {
    Assert-PathExists -Path (Join-Path $installDir $file) -Label "Installed file $file"
}

$loopTestScript = Join-Path $installDir 'Test-LoopPlayer.ps1'
$tokens = $null
$parseErrors = $null
[void][System.Management.Automation.Language.Parser]::ParseFile($loopTestScript, [ref]$tokens, [ref]$parseErrors)
Assert-True ($parseErrors.Count -eq 0) ("Test-LoopPlayer.ps1 has PowerShell parse errors: " + (($parseErrors | ForEach-Object { $_.Message }) -join '; '))

Assert-PathExists -Path $forkShortcut -Label 'Fork Start Menu shortcut'
Assert-RegistryValue -SubKey $forkUninstall -Name 'DisplayName' -Expected 'Limusic (mYagoSec)' -Label 'Fork uninstall registration'
Assert-RegistryValue -SubKey $forkUninstall -Name 'InstallLocation' -Expected $installDir -Label 'Fork install location'
$expectedProtocolCommand = '"' + $nativeExe + '" "%1"'
Assert-RegistryValue -SubKey "$forkProtocol\shell\open\command" -Name '' -Expected $expectedProtocolCommand -Label 'Fork URI handler'

Write-Host 'Checking that the packaged executable can load its Windows runtime dependencies...'
$selfCheck = (& $nativeExe --self-check 2>&1 | Out-String)
$selfCheckExit = $LASTEXITCODE
Assert-True ($selfCheckExit -eq 0) "limusic-native --self-check failed with exit code $selfCheckExit"
Assert-True ($selfCheck -match 'limusic-native') "Unexpected self-check output: $selfCheck"

$loopTestExe = Join-Path $installDir 'limusic-loop-test.exe'
$loopHelp = (& $loopTestExe --help 2>&1 | Out-String)
$loopHelpExit = $LASTEXITCODE
Assert-True ($loopHelpExit -eq 0) "limusic-loop-test --help failed with exit code $loopHelpExit"
Assert-True ($loopHelp -match '--renderer') "LoopPlayer diagnostic help is missing renderer options: $loopHelp"

# Create user data and simulate the app's own startup/notification registrations before uninstall.
New-Item -ItemType Directory -Force -Path $forkProfile | Out-Null
$forkProfileMarker = Join-Path $forkProfile 'preserve-on-uninstall.txt'
Set-Content -LiteralPath $forkProfileMarker -Value 'user data must survive uninstall'
$forkRunCommand = '"' + $nativeExe + '" --autostart'
Set-RegistryValue -SubKey $runKey -Name 'limusic-myagosec' -Value $forkRunCommand
Set-RegistryValue -SubKey $forkAppId -Name 'DisplayName' -Value 'Limusic (mYagoSec)'

# Installing the fork must not redirect, replace or delete any upstream canary.
Assert-PathExists -Path (Join-Path $upstreamInstall 'upstream-canary.txt') -Label 'Upstream installation canary after install'
Assert-PathExists -Path (Join-Path $upstreamProfile 'upstream-canary.txt') -Label 'Upstream profile canary after install'
Assert-PathExists -Path $upstreamShortcut -Label 'Upstream Start Menu canary after install'
Assert-RegistryValue -SubKey $upstreamProtocol -Name '' -Expected 'URL:Upstream Limusic canary' -Label 'Upstream URI handler after install'
Assert-RegistryValue -SubKey "$upstreamProtocol\shell\open\command" -Name '' -Expected '"C:\Upstream\Limusic\limusic.exe" "%1"' -Label 'Upstream URI command after install'
Assert-RegistryValue -SubKey $upstreamUninstallNative -Name 'DisplayName' -Expected 'Upstream Limusic Native canary' -Label 'Upstream uninstall entry after install'
Assert-RegistryValue -SubKey $upstreamUninstallClassic -Name 'DisplayName' -Expected 'Upstream Limusic classic canary' -Label 'Upstream classic uninstall entry after install'
Assert-RegistryValue -SubKey $runKey -Name 'limusic' -Expected $upstreamRunCommand -Label 'Upstream autostart after install'

Write-Host 'Uninstalling the fork silently...'
$uninstaller = Join-Path $installDir 'uninstall.exe'
$uninstallProcess = Start-Process -FilePath $uninstaller -ArgumentList '/S' -Wait -PassThru
Assert-True ($uninstallProcess.ExitCode -eq 0) "Uninstaller failed with exit code $($uninstallProcess.ExitCode)"

Assert-PathMissing -Path $installDir -Label 'Fork install directory after uninstall'
Assert-PathMissing -Path $forkShortcut -Label 'Fork Start Menu shortcut after uninstall'
Assert-RegistryKeyMissing -SubKey $forkProtocol -Label 'Fork URI registration'
Assert-RegistryKeyMissing -SubKey $forkUninstall -Label 'Fork uninstall registration'
Assert-RegistryKeyMissing -SubKey $forkAppId -Label 'Fork notification AppUserModelID'
Assert-True ($null -eq (Get-RegistryValue -SubKey $runKey -Name 'limusic-myagosec')) 'Fork autostart entry was not removed'
Assert-PathExists -Path $forkProfileMarker -Label 'Fork user data (must survive uninstall)'

# Uninstalling the fork must leave the upstream installation, profile, shortcuts and OS registrations untouched.
Assert-PathExists -Path (Join-Path $upstreamInstall 'upstream-canary.txt') -Label 'Upstream installation after uninstall'
Assert-PathExists -Path (Join-Path $upstreamProfile 'upstream-canary.txt') -Label 'Upstream profile after uninstall'
Assert-PathExists -Path $upstreamShortcut -Label 'Upstream Start Menu shortcut after uninstall'
Assert-RegistryValue -SubKey $upstreamProtocol -Name '' -Expected 'URL:Upstream Limusic canary' -Label 'Upstream URI handler after uninstall'
Assert-RegistryValue -SubKey "$upstreamProtocol\shell\open\command" -Name '' -Expected '"C:\Upstream\Limusic\limusic.exe" "%1"' -Label 'Upstream URI command after uninstall'
Assert-RegistryValue -SubKey $upstreamUninstallNative -Name 'DisplayName' -Expected 'Upstream Limusic Native canary' -Label 'Upstream uninstall entry after uninstall'
Assert-RegistryValue -SubKey $upstreamUninstallClassic -Name 'DisplayName' -Expected 'Upstream Limusic classic canary' -Label 'Upstream classic uninstall entry after uninstall'
Assert-RegistryValue -SubKey $runKey -Name 'limusic' -Expected $upstreamRunCommand -Label 'Upstream autostart after uninstall'

Write-Host 'PASS: Windows Setup installs and self-checks; uninstall removes only fork registrations and preserves upstream canaries and user data.'
