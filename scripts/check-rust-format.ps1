# Cargo fmt puts every package target into one Windows command line. Keep the same
# target/edition coverage while invoking check-only rustfmt in bounded, parallel chunks.
[CmdletBinding()]
param([Parameter(Mandatory)][string] $Package)
$ErrorActionPreference = 'Stop'
$workspaceRoot = Join-Path (Split-Path -Parent $PSScriptRoot) 'tricerules'
Push-Location $workspaceRoot
try {
    $cargo = Get-Command cargo -CommandType Application -ErrorAction Stop | Select-Object -First 1
    $formatter = Get-Command rustfmt -CommandType Application -ErrorAction Stop | Select-Object -First 1
    # Successful native stderr is diagnostic output, not a PowerShell exception.
    $ErrorActionPreference = 'Continue'
    $metadataText = & $cargo.Source metadata --format-version 1 --no-deps
    $metadataCode = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    if ($metadataCode -ne 0) { exit $metadataCode }
    $metadata = ($metadataText -join "`n") | ConvertFrom-Json
    $selected = @($metadata.packages | Where-Object { $_.name -eq $Package })
    if ($selected.Count -ne 1) { throw "Expected exactly one Cargo package: $Package" }
    $targets = @($selected[0].targets | Sort-Object src_path, edition -Unique)
    if (-not $targets.Count) { throw "No Rust formatting targets for $Package" }
    foreach ($target in $targets) {
        if ($target.edition -notin @('2015', '2018', '2021', '2024') -or
            -not $target.src_path -or -not (Test-Path -LiteralPath $target.src_path -PathType Leaf)) {
            throw "Invalid Rust formatting target for $Package"
        }
    }
    # Checks are independent and single-threaded, so spread the targets over the available CPUs.
    $workers = [Environment]::ProcessorCount
    if ($env:CARGO_BUILD_JOBS -match '^[1-9]\d*$') { $workers = [Math]::Min($workers, [int] $env:CARGO_BUILD_JOBS) }
    $perChunk = [Math]::Ceiling($targets.Count / $workers)
    $chunks = [Collections.Generic.Queue[string]]::new()
    foreach ($group in @($targets | Group-Object edition)) {
        $paths = @($group.Group.src_path)
        $index = 0
        while ($index -lt $paths.Count) {
            $chunk = "--check --edition $($group.Name)"
            $count = 0
            while ($index -lt $paths.Count -and $count -lt $perChunk) {
                # Paths cannot contain double quotes on Windows. Include quoting and spaces.
                $quoted = ' "' + $paths[$index] + '"'
                if ($chunk.Length + $quoted.Length -gt 6000) {
                    if ($count -eq 0) { throw 'Rust formatting target exceeds argument budget.' }
                    break
                }
                $chunk += $quoted
                $count++
                $index++
            }
            $chunks.Enqueue($chunk)
        }
    }
    $logs = Join-Path ([IO.Path]::GetTempPath()) ('rust-format-' + [guid]::NewGuid())
    New-Item -ItemType Directory -Path $logs | Out-Null
    $failure = 0
    try {
        $running = [Collections.Generic.List[object]]::new()
        $started = 0
        while ($running.Count -or ($chunks.Count -and -not $failure)) {
            while ($chunks.Count -and $running.Count -lt $workers -and -not $failure) {
                $started++
                $log = Join-Path $logs $started
                $process = Start-Process -FilePath $formatter.Source -ArgumentList $chunks.Dequeue() -NoNewWindow -PassThru `
                    -RedirectStandardOutput "$log.out" -RedirectStandardError "$log.err"
                # Windows PowerShell reports the exit code only while the handle is held.
                $null = $process.Handle
                $running.Add([pscustomobject]@{ Process = $process; Log = $log })
            }
            $done = $running[0]
            $done.Process.WaitForExit()
            $running.RemoveAt(0)
            Get-Content -LiteralPath "$($done.Log).out", "$($done.Log).err"
            if ($done.Process.ExitCode -ne 0 -and -not $failure) { $failure = $done.Process.ExitCode }
        }
    }
    finally { Remove-Item -LiteralPath $logs -Recurse -Force }
    if ($failure) { exit $failure }
    Write-Output "Checked $($targets.Count) Cargo formatting targets for $Package."
    exit 0
}
catch {
    Write-Error $_ -ErrorAction Continue
    exit 1
}
finally { Pop-Location }
