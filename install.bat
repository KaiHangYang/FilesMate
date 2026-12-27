@echo off
setlocal DisableDelayedExpansion
set "FM_INSTALL=D:\Programs\FileMates"
set "FM_SCRIPT=%~f0"
set "FM_SOURCE=%~dp0target\release"
powershell.exe -NoProfile -NonInteractive -Command "$body = ([IO.File]::ReadAllText($env:FM_SCRIPT) -split '(?m)^# POWERSHELL BELOW', 2)[1]; & ([scriptblock]::Create($body))"
exit /b %errorlevel%

# POWERSHELL BELOW
$ErrorActionPreference = 'Stop'
$dir = $env:FM_INSTALL
$names = @(
    'filesmate-rust.exe'
    'filesmate-index-worker.exe'
    'filesmate-ntfs-service.exe'
    'filesmate-office-preview.exe'
    'filesmate-preview-worker.exe'
    'fm-shell-menu-host.exe'
)
$stage = Join-Path $dir ([IO.Path]::GetRandomFileName())
$backup = Join-Path $dir ('backups\' + (Get-Date -Format yyyyMMdd-HHmmss-fff))
$restart = $false
$changed = @()
try {
    [void][IO.Directory]::CreateDirectory($stage)
    foreach ($name in $names) {
        $source = Join-Path $env:FM_SOURCE $name
        if (![IO.File]::Exists($source) -or ([IO.FileInfo]$source).Length -eq 0) {
            throw "Missing or empty $name. Run build-release.bat first."
        }
        [IO.File]::Copy($source, (Join-Path $stage $name))
    }

    # Back up the complete previous set before stopping any processes.
    foreach ($name in $names) {
        $target = Join-Path $dir $name
        if ([IO.File]::Exists($target)) {
            [void][IO.Directory]::CreateDirectory($backup)
            [IO.File]::Copy($target, (Join-Path $backup $name))
        }
    }
    if ([IO.Directory]::Exists($backup)) { Write-Host "[OK] Backup: $backup" }

    foreach ($name in $names) {
        $target = Join-Path $dir $name
        $running = Get-Process -Name ([IO.Path]::GetFileNameWithoutExtension($name)) -ErrorAction SilentlyContinue
        foreach ($app in $running) {
            if ($app.Path -ne $target -or $app.HasExited) { continue }
            Write-Host "Closing $target (PID $($app.Id))"
            if ($app.CloseMainWindow()) { [void]$app.WaitForExit(5000) }
            if (!$app.HasExited) {
                $app.Kill()
                if (!$app.WaitForExit(5000)) { throw "$name did not exit." }
            }
            if ($name -eq $names[0]) { $restart = $true }
        }
    }

    foreach ($name in $names) {
        $target = Join-Path $dir $name
        $new = Join-Path $stage $name
        if ([IO.File]::Exists($target)) {
            [IO.File]::Replace($new, $target, (Join-Path $stage "old-$name"))
        } else {
            [IO.File]::Move($new, $target)
        }
        $changed += $name
        Write-Host "[OK] Installed: $target"
    }
} catch {
    [Console]::Error.WriteLine("[ERROR] $_")
    foreach ($name in $changed) {
        $old = Join-Path $backup $name
        $target = Join-Path $dir $name
        try {
            if ([IO.File]::Exists($old)) { [IO.File]::Copy($old, $target, $true) }
            else { [IO.File]::Delete($target) }
        } catch {
            $restart = $false
            [Console]::Error.WriteLine("Rollback failed for $name. Check $backup. $_")
        }
    }
    exit 1
} finally {
    Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue
    if ($restart) { Start-Process -FilePath (Join-Path $dir $names[0]) -WorkingDirectory $dir }
}
