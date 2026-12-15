# Verify the packaged GUI executable can load its dependencies and reach main. Capture the
# version through a pipe because a Windows GUI application has no console of its own.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][string]$Version
)

$ErrorActionPreference = 'Stop'
$start = [System.Diagnostics.ProcessStartInfo]::new()
$start.FileName = (Get-Item -LiteralPath $Exe).FullName
$start.WorkingDirectory = Split-Path -Parent $start.FileName
$start.UseShellExecute = $false
$start.ArgumentList.Add('--version')
$start.RedirectStandardOutput = $true
$start.RedirectStandardError = $true

$process = [System.Diagnostics.Process]::Start($start)
try {
    $stdout = $process.StandardOutput.ReadToEndAsync()
    $stderr = $process.StandardError.ReadToEndAsync()
    if (-not $process.WaitForExit(30000)) {
        $process.Kill($true)
        throw "$Exe --version timed out after 30 seconds"
    }
    if ($process.ExitCode -ne 0) {
        throw ('{0} --version exited with 0x{1:X8}. {2}' -f $Exe, $process.ExitCode, $stderr.Result.Trim())
    }
    $actual = $stdout.Result.Trim()
    if ($actual -cne "AlbumCraft $Version") {
        throw "$Exe --version returned '$actual', expected 'AlbumCraft $Version'"
    }
    Write-Output "ok $Exe --version returned $actual"
} finally {
    $process.Dispose()
}
