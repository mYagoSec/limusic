[CmdletBinding()]
param(
    [ValidateRange(15, 3600)]
    [int]$SecondsPerMode = 60,

    [string]$VideoPath
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Write-ReportLine {
    param([string]$Text)
    Add-Content -LiteralPath $script:ReportPath -Value $Text -Encoding UTF8
}

$scriptDirectory = Split-Path -Parent $PSCommandPath
$diagnostic = Join-Path $scriptDirectory 'limusic-loop-test.exe'
if (-not (Test-Path -LiteralPath $diagnostic -PathType Leaf)) {
    throw "The LoopPlayer diagnostic executable is missing: $diagnostic"
}

if ([string]::IsNullOrWhiteSpace($VideoPath)) {
    $picker = $null
    try {
        Add-Type -AssemblyName System.Windows.Forms
        $picker = New-Object System.Windows.Forms.OpenFileDialog
        $picker.Title = 'Choose a local video for the Limusic LoopPlayer test'
        $picker.Filter = 'Video files (*.mp4;*.mkv;*.mov;*.webm)|*.mp4;*.mkv;*.mov;*.webm|All files (*.*)|*.*'
        $picker.Multiselect = $false
        if ($picker.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK) {
            Write-Host 'Test cancelled. No files were changed.'
            exit 0
        }
        $VideoPath = $picker.FileName
    } catch {
        Write-Warning "The video picker could not open. Paste the full path to a local video file."
        $VideoPath = (Read-Host 'Video file path').Trim('"')
    } finally {
        if ($null -ne $picker) { $picker.Dispose() }
    }
}

if (-not (Test-Path -LiteralPath $VideoPath -PathType Leaf)) {
    throw "Video file not found: $VideoPath"
}
$VideoPath = (Resolve-Path -LiteralPath $VideoPath).Path

$desktop = [Environment]::GetFolderPath('DesktopDirectory')
if ([string]::IsNullOrWhiteSpace($desktop) -or -not (Test-Path -LiteralPath $desktop)) {
    $desktop = $env:TEMP
}
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$script:ReportPath = Join-Path $desktop "Limusic-LoopPlayer-$stamp.txt"

$gpuNames = @()
try {
    $gpuNames = @(Get-CimInstance -ClassName Win32_VideoController -ErrorAction Stop |
        ForEach-Object { "$($_.Name) (driver $($_.DriverVersion))" })
} catch {
    $gpuNames = @('Could not read the graphics adapter name from WMI.')
}

@(
    'Limusic LoopPlayer hardware diagnostic'
    "Started: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
    "Computer: $env:COMPUTERNAME"
    "Windows: $([Environment]::OSVersion.VersionString)"
    "Video: $VideoPath"
    "Video size: $((Get-Item -LiteralPath $VideoPath).Length) bytes"
    "Seconds per mode: $SecondsPerMode"
    "Graphics: $($gpuNames -join '; ')"
    ''
    'Measurements are from the isolated LoopPlayer process: delivered FPS, largest frame gap, CPU and working set.'
    'This diagnostic renders off-screen; it does not open a video window or change the music player.'
    ''
) | Set-Content -LiteralPath $script:ReportPath -Encoding UTF8

$tests = @(
    [pscustomobject]@{ Label = 'OpenGL + hardware auto-safe'; Renderer = 'gl'; Hwdec = 'auto-safe' }
    [pscustomobject]@{ Label = 'OpenGL + software decoding'; Renderer = 'gl'; Hwdec = 'off' }
    [pscustomobject]@{ Label = 'Software renderer + auto-safe'; Renderer = 'software'; Hwdec = 'auto-safe' }
    [pscustomobject]@{ Label = 'Software renderer + software'; Renderer = 'software'; Hwdec = 'off' }
)

$results = [System.Collections.Generic.List[object]]::new()
$totalTests = $tests.Count
$completedSeconds = 0.0
$estimatedTotal = $totalTests * ($SecondsPerMode + 12)
$overall = [System.Diagnostics.Stopwatch]::StartNew()

Write-Host ''
Write-Host 'Limusic LoopPlayer test'
Write-Host "Video: $VideoPath"
Write-Host "Each mode: $SecondsPerMode seconds; four combinations will run."
Write-Host 'The video is rendered off-screen. No Limusic settings, library or music files are changed.'
Write-Host "Report: $script:ReportPath"
Write-Host ''
Write-Host 'For GPU memory/utilization, open Task Manager > Performance > GPU while the tests run.'
Write-Host 'You may leave Limusic playing music to observe total system smoothness; this is a separate diagnostic process.'
Write-Host ''

foreach ($index in 0..($tests.Count - 1)) {
    $test = $tests[$index]
    $testNumber = $index + 1
    Write-Host "[$testNumber/$totalTests] $($test.Label)"

    $quotedPath = '"' + $VideoPath.Replace('"', '\"') + '"'
    $arguments = "$quotedPath $SecondsPerMode --renderer $($test.Renderer) --hwdec $($test.Hwdec)"

    $startInfo = New-Object System.Diagnostics.ProcessStartInfo
    $startInfo.FileName = $diagnostic
    $startInfo.Arguments = $arguments
    $startInfo.WorkingDirectory = $scriptDirectory
    $startInfo.UseShellExecute = $false
    $startInfo.CreateNoWindow = $true
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true

    $process = New-Object System.Diagnostics.Process
    $process.StartInfo = $startInfo
    $modeTimer = [System.Diagnostics.Stopwatch]::StartNew()
    $exitCode = -1
    $failure = $null

    try {
        if (-not $process.Start()) {
            throw 'Windows did not start the LoopPlayer diagnostic.'
        }

        $stdoutTask = $process.StandardOutput.ReadLineAsync()
        $stderrTask = $process.StandardError.ReadLineAsync()
        $stdoutDone = $false
        $stderrDone = $false

        while (-not ($process.HasExited -and $stdoutDone -and $stderrDone)) {
            if (-not $stdoutDone -and $stdoutTask.IsCompleted) {
                $line = $stdoutTask.GetAwaiter().GetResult()
                if ($null -eq $line) {
                    $stdoutDone = $true
                } else {
                    Write-ReportLine "[$($test.Label)] $line"
                    Write-Host "  $line"
                    $stdoutTask = $process.StandardOutput.ReadLineAsync()
                }
            }

            if (-not $stderrDone -and $stderrTask.IsCompleted) {
                $line = $stderrTask.GetAwaiter().GetResult()
                if ($null -eq $line) {
                    $stderrDone = $true
                } else {
                    Write-ReportLine "[$($test.Label)] ERROR: $line"
                    Write-Host "  ERROR: $line" -ForegroundColor Yellow
                    $stderrTask = $process.StandardError.ReadLineAsync()
                }
            }

            $modeElapsed = [Math]::Min($modeTimer.Elapsed.TotalSeconds, [double]$SecondsPerMode)
            $totalDone = $completedSeconds + $modeElapsed
            $percent = [Math]::Min(99, ($totalDone / $estimatedTotal) * 100)
            $remaining = [Math]::Max(0, $estimatedTotal - $totalDone)
            $eta = [TimeSpan]::FromSeconds($remaining)
            Write-Progress -Activity 'Limusic LoopPlayer hardware test' -Status "Mode $testNumber/$totalTests - $($test.Label) - ETA $($eta.ToString('hh\:mm\:ss'))" -PercentComplete $percent

            Start-Sleep -Milliseconds 100
        }

        $process.WaitForExit()
        $exitCode = $process.ExitCode
    } catch {
        $failure = $_.Exception.Message
        Write-ReportLine "[$($test.Label)] LAUNCH FAILURE: $failure"
        Write-Host "  Failed to start: $failure" -ForegroundColor Red
    } finally {
        if ($null -ne $process) {
            $process.Dispose()
        }
        $modeTimer.Stop()
    }

    $completedSeconds += $SecondsPerMode
    $status = if ($exitCode -eq 0 -and $null -eq $failure) { 'PASS' } else { 'FAIL' }
    $results.Add([pscustomobject]@{
        Mode = $test.Label
        Result = $status
        ExitCode = $exitCode
        ElapsedSeconds = [Math]::Round($modeTimer.Elapsed.TotalSeconds, 1)
        Error = $failure
    })
    Write-ReportLine "[$($test.Label)] RESULT: $status (exit $exitCode)"
    if ($status -eq 'PASS') {
        Write-Host "  Result: $status" -ForegroundColor Green
    } else {
        Write-Host "  Result: $status" -ForegroundColor Red
    }
    Write-Progress -Activity 'Limusic LoopPlayer hardware test' -Status "Completed $testNumber/$totalTests" -PercentComplete ([Math]::Min(100, ($completedSeconds / $estimatedTotal) * 100))
}

Write-Progress -Activity 'Limusic LoopPlayer hardware test' -Completed
$overall.Stop()

$summary = @(
    ''
    'RESULTS'
    ($results | Format-Table -AutoSize | Out-String).TrimEnd()
    "Total elapsed: $([Math]::Round($overall.Elapsed.TotalMinutes, 2)) minutes"
    "Report: $script:ReportPath"
)
$summary | ForEach-Object { Write-Host $_ }
$summary | Add-Content -LiteralPath $script:ReportPath -Encoding UTF8

try { [System.Media.SystemSounds]::Asterisk.Play() } catch {}
try {
    $shell = New-Object -ComObject Wscript.Shell
    [void]$shell.Popup("LoopPlayer tests finished. Report saved to: $script:ReportPath", 8, 'Limusic diagnostic', 64)
} catch {}

if (@($results | Where-Object { $_.Result -ne 'PASS' }).Count -gt 0) {
    Write-Host 'At least one rendering/decoding combination failed. Send the report file for analysis.' -ForegroundColor Red
    exit 1
}

Write-Host 'All four LoopPlayer combinations completed successfully. Send the report file for analysis.' -ForegroundColor Green
exit 0
