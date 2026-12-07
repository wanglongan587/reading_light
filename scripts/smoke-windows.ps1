param(
    [string]$Executable = 'target/debug/glow-reading.exe',
    [string]$DataDirectory = 'target/smoke-check',
    [string]$ArtifactsDirectory = '',
    [switch]$NoBuild
)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location $projectRoot
try {
    $hasCustomExe = $PSBoundParameters.ContainsKey('Executable')
    if (-not $NoBuild -and -not $hasCustomExe) {
        & cargo build -p glow-reading --features smoke-test --locked
        if ($LASTEXITCODE -ne 0) {
            throw "Cargo build failed with exit code $LASTEXITCODE"
        }
    }
    $exe = (Resolve-Path -LiteralPath $Executable).Path
    $targetRoot = [IO.Path]::GetFullPath((Join-Path $projectRoot 'target')).TrimEnd('\', '/')
    $targetSubdirPrefix = $targetRoot + [IO.Path]::DirectorySeparatorChar
    $resolveInsideTarget = {
        param([string]$RawPath, [string]$Label)
        if ([string]::IsNullOrWhiteSpace($RawPath)) {
            throw "$Label must stay inside a subdirectory of target/"
        }
        $candidate = if ([IO.Path]::IsPathRooted($RawPath)) { $RawPath } else { Join-Path $projectRoot $RawPath }
        $resolved = [IO.Path]::GetFullPath($candidate).TrimEnd('\', '/')
        if (-not $resolved.StartsWith($targetSubdirPrefix, [StringComparison]::OrdinalIgnoreCase)) {
            throw "$Label must stay inside a subdirectory of target/"
        }
        return $resolved
    }
    $data = & $resolveInsideTarget $DataDirectory 'Smoke data'
    $artifacts = if ([string]::IsNullOrWhiteSpace($ArtifactsDirectory)) {
        Join-Path $data 'artifacts'
    } else {
        & $resolveInsideTarget $ArtifactsDirectory 'Smoke artifacts'
    }
    New-Item -ItemType Directory -Force -Path $data | Out-Null
    New-Item -ItemType Directory -Force -Path $artifacts | Out-Null
    Get-ChildItem -LiteralPath $artifacts -Force -ErrorAction SilentlyContinue | Where-Object {
        $_.Name -in @('stdout.log', 'stderr.log', 'last-crash.log') -or $_.Extension -in @('.png', '.txt')
    } | Remove-Item -Force -ErrorAction SilentlyContinue
    $staleCrashLog = Join-Path $data 'last-crash.log'
    if (Test-Path -LiteralPath $staleCrashLog) {
        Remove-Item -LiteralPath $staleCrashLog -Force -ErrorAction SilentlyContinue
    }
    $oldData = $env:GLOW_DATA_DIR
    $oldArtifacts = $env:GLOW_SMOKE_ARTIFACTS_DIR
    $env:GLOW_DATA_DIR = $data
    $env:GLOW_SMOKE_ARTIFACTS_DIR = $artifacts
    try {
        $stdout = Join-Path $artifacts 'stdout.log'
        $stderr = Join-Path $artifacts 'stderr.log'
        # WebView2 needs a presented native window to exercise animation frames.
        # Start-Process also waits reliably for a Windows GUI-subsystem binary.
        $process = Start-Process -FilePath $exe -ArgumentList '--smoke-test' -PassThru -RedirectStandardOutput $stdout -RedirectStandardError $stderr
        $null = $process.Handle
        if (-not $process.WaitForExit(90000)) {
            Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
            throw "Native smoke test timed out (artifacts: $artifacts)"
        }
        $process.Refresh()
        $exitCode = $process.ExitCode
        $output = if (Test-Path -LiteralPath $stdout) { Get-Content -LiteralPath $stdout -Raw } else { '' }
        if ($null -eq $output) { $output = '' }
        $errors = if (Test-Path -LiteralPath $stderr) { Get-Content -LiteralPath $stderr -Raw } else { '' }
        if ($null -eq $errors) { $errors = '' }
        $crashContent = ''
        $crashPath = Join-Path $data 'last-crash.log'
        if (Test-Path -LiteralPath $crashPath) {
            $crashContent = Get-Content -LiteralPath $crashPath -Raw
            if ($null -eq $crashContent) { $crashContent = '' }
        }
        if ($null -eq $exitCode -or $exitCode -ne 0 -or $output -notmatch 'GLOW_SMOKE_OK' -or $errors -match 'GLOW_SMOKE_FAILED|panicked|Duplicate a11y node id|RefCell already borrowed' -or $crashContent -match 'panicked|Duplicate a11y node id|RefCell already borrowed') {
            $exitLabel = if ($null -eq $exitCode) { 'unknown' } else { "$exitCode" }
            throw "Native smoke failed (exit $exitLabel, artifacts: $artifacts): $output $errors $crashContent"
        }
        Write-Output $output
    } finally {
        $crashLog = Join-Path $data 'last-crash.log'
        if (Test-Path -LiteralPath $crashLog) {
            Copy-Item -LiteralPath $crashLog -Destination (Join-Path $artifacts 'last-crash.log') -Force
        }
        $env:GLOW_DATA_DIR = $oldData
        $env:GLOW_SMOKE_ARTIFACTS_DIR = $oldArtifacts
    }
} finally {
    Pop-Location
}
