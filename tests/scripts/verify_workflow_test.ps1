param([string] $PowerShell = (Get-Process -Id $PID).Path)
. (Join-Path $PSScriptRoot 'workflow_test_helpers.ps1')
$fixture = New-WorkflowFixture
try {
    Set-Content -LiteralPath (Join-Path $fixture 'bad-environment') -Value 'invalid'
    $environmentFailure = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Both', '-CardData', '-MinimumFreeGiB', '11')
    Assert-Workflow ($environmentFailure.ExitCode -eq 21) "Environment failure code was lost: $($environmentFailure.Output)"
    Assert-Workflow ($environmentFailure.Output -match 'minimum free GiB 11') 'Explicit free-space reserve did not reach preflight.'
    Assert-Workflow (@(Read-WorkflowTrace $fixture).Count -eq 0) 'Builds ran after environment preflight failed.'
    $environmentSummary = Get-ChildItem -LiteralPath (Join-Path $fixture 'build/verification-logs') -Filter summary.json -Recurse |
        ForEach-Object { Get-Content -LiteralPath $_.FullName -Raw | ConvertFrom-Json }
    Assert-Workflow ($environmentSummary.Steps[0].Label -eq 'Verification environment' -and $environmentSummary.Steps[0].Status -eq 'Fail') 'Environment preflight was not first.'
    Assert-Workflow (@($environmentSummary.Steps | Select-Object -Skip 1 | Where-Object Status -ne 'NotRun').Count -eq 0) 'Preflight failure did not stop every later gate.'
    Remove-WorkflowFixture $fixture
    $fixture = New-WorkflowFixture
    # A card that differs from its pinned source must stop before the full Rust suite or C++ work.
    Set-Content -LiteralPath (Join-Path $fixture 'bad-identity') -Value 'invalid'
    $earlyFailure = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Both', '-CardData')
    Assert-Workflow ($earlyFailure.ExitCode -eq 14) 'Card identity failure code was lost.'
    $earlyTrace = @(Read-WorkflowTrace $fixture | Where-Object Tool -ne 'git')
    Assert-Workflow ($earlyTrace.Count -eq 1 -and $earlyTrace[0].Arguments -contains 'identity') 'Expensive gates ran before a wrong printed field was rejected.'
    $earlySummary = Get-ChildItem -LiteralPath (Join-Path $fixture 'build/verification-logs') -Filter summary.json -Recurse |
        ForEach-Object { Get-Content -LiteralPath $_.FullName -Raw | ConvertFrom-Json }
    Assert-Workflow ($earlySummary.Steps[1].Label -eq 'Git diff check' -and $earlySummary.Steps[1].Status -eq 'Pass') 'Diff check did not follow preflight.'
    Assert-Workflow ($earlySummary.Steps[2].Label -eq 'Card data' -and $earlySummary.Steps[2].Status -eq 'Fail') 'Card gate did not immediately follow preflight and the diff check.'
    foreach ($step in $earlySummary.Steps | Select-Object -Skip 3) {
        Assert-Workflow ($step.Status -eq 'NotRun') 'Failed card gate did not stop verification.'
    }
    Remove-Item -LiteralPath (Join-Path $fixture 'bad-identity')
    Remove-Item -LiteralPath (Join-Path $fixture 'trace.jsonl')
    [IO.File]::WriteAllText((Join-Path $fixture 'fingerprint'), 'drift')
    $earlyFailure = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Rust', '-CardData')
    Assert-Workflow ($earlyFailure.ExitCode -eq 9) 'Generated-data drift failure code was lost.'
    $earlyTrace = @(Read-WorkflowTrace $fixture | Where-Object Tool -ne 'git')
    Assert-Workflow ($earlyTrace.Count -eq 2 -and $earlyTrace[1].Arguments -contains 'card-author' -and $earlyTrace[1].Arguments -contains 'metadata' -and $earlyTrace[1].Arguments -contains '--check') 'Full suites ran before source metadata or fingerprint drift was rejected.'
    Remove-WorkflowFixture $fixture
    $fixture = New-WorkflowFixture
    $nested = Join-Path $fixture 'nested directory'
    $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Both', '-CardData', '-Preview') $nested
    Assert-Workflow ($result.ExitCode -eq 0) "Preview failed: $($result.Output)"
    Assert-Workflow (@(Read-WorkflowTrace $fixture).Count -eq 0) 'Preview executed a command.'
    Assert-Workflow (-not (Test-Path -LiteralPath (Join-Path $fixture 'build'))) 'Preview created build artifacts.'
    $platform = if ($workflowWindows) { 'Windows' } else { 'Linux' }
    Assert-Workflow ($result.Output -match 'Rust tests' -and $result.Output -match "$platform Ninja build" -and $result.Output -match 'Card data') 'Preview omitted gates.'
    # Cheap checks precede Clippy and the long test step; the diff check runs right after preflight.
    $previewLabels = @([regex]::Matches($result.Output, '(?m)^\[([^\]]+)\] cwd:') | ForEach-Object { $_.Groups[1].Value })
    $expectedLabels = @('Verification environment', 'Git diff check', 'Card data', 'Card data dependency boundary') +
        @('tricerules-proto', 'tricerules-core', 'tricerules-card-model', 'tricerules-cards', 'tricerules-server' | ForEach-Object { "Rust formatting ($_)" }) +
        @('Card authoring tests', 'Rust Clippy', 'Rust tests', "$platform Ninja build", 'C++ tests')
    Assert-Workflow (($previewLabels -join '|') -eq ($expectedLabels -join '|')) "Preview gate order was not fail-fast: $($previewLabels -join ', ')"
    Assert-Workflow ($result.Output -match 'Child environment: TRICERULES_CONFORMANCE_WORKERS=[^\r\n]+') 'Preview omitted the conformance worker setting.'

    $leasePath = Join-Path $fixture 'build/.verification.lock'
    $buildRoot = Split-Path -Parent $leasePath
    New-Item -ItemType Directory -Path $buildRoot | Out-Null
    $existingLease = [IO.File]::Open($leasePath, 'CreateNew', 'ReadWrite', 'None')
    try {
        $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Rust')
        Assert-Workflow ($result.ExitCode -ne 0 -and $result.Output -match 'verification lease') 'Verification entered a workspace with an exclusive lease.'
        Assert-Workflow (@(Read-WorkflowTrace $fixture).Count -eq 0) 'An exclusive lease did not stop commands.'
    }
    finally { $existingLease.Dispose() }
    $cacheBudgetFile = Join-Path $buildRoot 'rust-cache-budget-gib'
    Set-Content -LiteralPath $cacheBudgetFile -Value '25'
    $existingLease = [IO.File]::Open($leasePath, 'Open', 'Read', 'Read')
    try {
        $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Rust')
        Assert-Workflow ($result.ExitCode -ne 0 -and $result.Output -match 'verification lease') 'A configured budget did not require an exclusive lease.'
    }
    finally { $existingLease.Dispose() }

    $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Cpp', '-CardData')
    Assert-Workflow ($result.ExitCode -ne 0) 'Cpp-only card verification was accepted.'
    Assert-Workflow (@(Read-WorkflowTrace $fixture).Count -eq 0) 'Invalid options executed commands.'

    $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Both', '-CardData') $nested
    Assert-Workflow ($result.ExitCode -eq 0) "Combined verification failed: $($result.Output)"
    $preflightLogs = @(Get-ChildItem -LiteralPath (Join-Path $buildRoot 'verification-logs') -Recurse -Filter '*Verification-environment.log')
    Assert-Workflow ($preflightLogs.Count -eq 1 -and (Get-Content -LiteralPath $preflightLogs[0].FullName -Raw) -match 'fixture Rust cache budget 25') 'Checkout-local budget did not reach preflight.'
    Remove-Item -LiteralPath $cacheBudgetFile
    Assert-Workflow ($result.Output -notmatch 'fixture successful (stdout|stderr)') 'Successful command output was noisy.'
    $trace = @(Read-WorkflowTrace $fixture)
    $formatCalls = @($trace | Where-Object { $_.Tool -eq 'rustfmt' })
    Assert-Workflow ($formatCalls.Count -eq 5) 'Each Rust workspace package must receive a separate formatting command to avoid Windows command-line limits.'
    foreach ($package in @('tricerules-proto', 'tricerules-core', 'tricerules-card-model', 'tricerules-cards', 'tricerules-server')) {
        Assert-Workflow (@($formatCalls | Where-Object { ($_.Arguments -join ' ') -match $package }).Count -eq 1) "Formatting did not cover exactly one $package package."
    }
    # Card data runs three card-author/checklist cargo commands; the boundary fixture is a plain echo.
    Assert-Workflow (($trace.Tool -join ',') -eq 'git,cargo,cargo,cargo,cargo,rustfmt,cargo,rustfmt,cargo,rustfmt,cargo,rustfmt,cargo,rustfmt,cargo,cargo,cargo,build,ctest') "Wrong combined gate order: $($trace.Tool -join ',')"
    foreach ($call in $trace[4..16]) {
        Assert-Workflow ($call.Cwd -eq (Join-Path $fixture 'tricerules')) 'Rust command ran outside tricerules.'
    }
    Assert-Workflow ($trace[18].RequireE2E -eq '1') 'CTest did not require E2E prerequisites.'
    if (-not $workflowWindows) {
        Assert-Workflow ($trace[18].Qpa -eq 'offscreen') 'Linux CTest did not use offscreen Qt.'
        Assert-Workflow ($trace[18].Arguments -contains 'build/linux-ninja-all') 'Linux CTest selected the Windows build tree.'
    }
    Assert-Workflow ($trace[18].Arguments -contains '--no-tests=error') 'CTest could accept an empty suite.'
    $expectedWorkers = if ($env:TRICERULES_CONFORMANCE_WORKERS) { $env:TRICERULES_CONFORMANCE_WORKERS } else { [string][Math]::Max(1, [int][Math]::Floor([Environment]::ProcessorCount / 2)) }
    $rustTests = @($trace | Where-Object { $_.Tool -eq 'cargo' -and $_.Arguments.Count -eq 1 -and $_.Arguments[0] -eq 'test' })
    Assert-Workflow ($rustTests.Count -eq 1 -and [string]$rustTests[0].ConformanceWorkers -eq $expectedWorkers) 'Rust tests did not receive the bounded conformance worker setting.'
    $summaries = @(Get-ChildItem -LiteralPath (Join-Path $fixture 'build\verification-logs') -Filter summary.json -Recurse)
    Assert-Workflow ($summaries.Count -eq 1) 'Combined run did not save one summary.'
    $summary = Get-Content -LiteralPath $summaries[0].FullName -Raw | ConvertFrom-Json
    Assert-Workflow ($summary.ExitCode -eq 0 -and $summary.Status -eq 'Pass') 'Summary did not report success.'
    Assert-Workflow ($summary.Steps.Count -eq 14) 'Summary omitted a gate.'
    foreach ($step in $summary.Steps) {
        Assert-Workflow ($step.Status -eq 'Pass' -and $step.ExitCode -eq 0) 'Summary reported a successful gate incorrectly.'
        Assert-Workflow (Test-Path -LiteralPath $step.LogPath) 'Summary points to a missing log.'
        Assert-Workflow ($step.Executable -and $step.WorkingDirectory -and $step.Arguments.Count -gt 0) 'Summary lacks reproducible command details.'
    }

    # Fail Clippy after the diff check and formatting. Tests and later gates may not execute.
    Set-Content -LiteralPath (Join-Path $fixture 'fail-pattern') -Value 'cargo clippy' -NoNewline
    $count = $trace.Count
    $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Rust')
    Assert-Workflow ($result.ExitCode -eq 7) "Verification lost failure code: $($result.Output)"
    Assert-Workflow ($result.Output -match 'fixture complete failure log') 'Verification hid the full failure log.'
    # Diff check (1) + five package format checks, each metadata plus rustfmt (10) + failing Clippy (1).
    Assert-Workflow (@(Read-WorkflowTrace $fixture).Count -eq ($count + 12)) 'Verification continued after failure.'
    Assert-Workflow ($result.Output -match 'NOT RUN') 'Unexecuted gates were not identified.'
    $failureSummary = Get-ChildItem -LiteralPath (Join-Path $fixture 'build\verification-logs') -Filter summary.json -Recurse |
        ForEach-Object { Get-Content -LiteralPath $_.FullName -Raw | ConvertFrom-Json } |
        Where-Object { $_.ExitCode -eq 7 }
    Assert-Workflow ($failureSummary.Steps[8].Label -eq 'Rust Clippy' -and $failureSummary.Steps[8].Status -eq 'Fail' -and $failureSummary.Steps[9].Status -eq 'NotRun') 'Failure summary is misleading.'

    # Check restoration in the same PowerShell process, on success and failure.
    Set-Content -LiteralPath (Join-Path $fixture 'scripts\environment-probe.ps1') -Value @'
$env:RULED_E2E_REQUIRE = 'caller-value'
$env:QT_QPA_PLATFORM = 'caller-platform'
& (Join-Path $PSScriptRoot 'verify.ps1') -Side Cpp
$code = $LASTEXITCODE
if ($env:RULED_E2E_REQUIRE -ne 'caller-value') { throw 'E2E environment was not restored' }
if ($env:QT_QPA_PLATFORM -ne 'caller-platform') { throw 'Qt platform environment was not restored' }
exit $code
'@
    $result = Invoke-WorkflowFixture $fixture 'environment-probe.ps1'
    Assert-Workflow ($result.ExitCode -eq 0) "Cpp gate or environment restoration failed: $($result.Output)"
    Set-Content -LiteralPath (Join-Path $fixture 'fail-pattern') -Value 'ctest' -NoNewline
    $result = Invoke-WorkflowFixture $fixture 'environment-probe.ps1'
    Assert-Workflow ($result.ExitCode -eq 7) "Failed CTest environment restoration failed: $($result.Output)"

    # A package formatting failure stops the remaining packages and preserves its status.
    Set-Content -LiteralPath (Join-Path $fixture 'fail-pattern') -Value 'rustfmt.*tricerules-core' -NoNewline
    $before = @(Read-WorkflowTrace $fixture).Count
    $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Rust')
    Assert-Workflow ($result.ExitCode -eq 7 -and $result.Output -match 'fixture complete failure log') 'Package formatting failure lost its log or status.'
    $new = @(Read-WorkflowTrace $fixture | Select-Object -Skip $before)
    # Diff check, first package metadata and rustfmt, second package metadata, then the failing second rustfmt.
    Assert-Workflow ($new.Count -eq 5) 'Verification continued beyond the failing second package format check.'
    Assert-Workflow (($new[4].Arguments -join ' ') -match 'tricerules-core') 'The expected formatting package did not fail.'

    # Expired evidence is pruned before a real gate; completed summaries remain.
    Remove-Item -LiteralPath (Join-Path $fixture 'fail-pattern') -ErrorAction SilentlyContinue
    $pruneRun = Join-Path $fixture 'build/verification-logs/verify-expired'
    New-Item -ItemType Directory -Path $pruneRun -Force | Out-Null
    Set-Content -LiteralPath (Join-Path $pruneRun 'frames.pb') -Value 'frame'
    Set-Content -LiteralPath (Join-Path $pruneRun 'summary.json') -Value '{"Status":"Pass","CompletedAt":"2026-01-01T00:00:00Z"}'
    $stamp = [DateTime]::UtcNow.AddDays(-40)
    Get-ChildItem -LiteralPath $pruneRun -Recurse -Force | ForEach-Object { $_.LastWriteTimeUtc = $stamp }
    (Get-Item -LiteralPath $pruneRun -Force).LastWriteTimeUtc = $stamp
    $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Rust')
    Assert-Workflow ($result.ExitCode -eq 0) "Retention verification failed: $($result.Output)"
    Assert-Workflow (-not (Test-Path -LiteralPath (Join-Path $pruneRun 'frames.pb'))) 'Expired capture frames survived a verification run.'
    Assert-Workflow (Test-Path -LiteralPath (Join-Path $pruneRun 'summary.json')) 'Completed verification summary was removed.'

    # With no caller value, the Rust test step sees the computed worker count and the variable is removed afterward.
    Set-Content -LiteralPath (Join-Path $fixture 'scripts\environment-probe-rust.ps1') -Value @'
Remove-Item Env:TRICERULES_CONFORMANCE_WORKERS -ErrorAction SilentlyContinue
& (Join-Path $PSScriptRoot 'verify.ps1') -Side Rust
$code = $LASTEXITCODE
if ($null -ne $env:TRICERULES_CONFORMANCE_WORKERS) { throw 'Conformance worker environment was not removed' }
exit $code
'@
    $result = Invoke-WorkflowFixture $fixture 'environment-probe-rust.ps1'
    Assert-Workflow ($result.ExitCode -eq 0) "Rust gate or conformance environment restoration failed: $($result.Output)"
    $probeTests = @(Read-WorkflowTrace $fixture | Where-Object { $_.Tool -eq 'cargo' -and $_.Arguments.Count -eq 1 -and $_.Arguments[0] -eq 'test' })
    Assert-Workflow ([string]$probeTests[-1].ConformanceWorkers -eq [string][Math]::Max(1, [int][Math]::Floor([Environment]::ProcessorCount / 2))) 'Rust tests did not default the conformance worker count to half the logical CPUs.'

    # Preview derives coverage from the workspace, including newly added packages, without tools.
    $extra = Join-Path $fixture 'tricerules/extra-member'
    New-Item -ItemType Directory -Path $extra | Out-Null
    [IO.File]::WriteAllText((Join-Path $extra 'Cargo.toml'), "[package]`nname = `"extra-format-package`"`n")
    $workspaceManifest = Join-Path $fixture 'tricerules/Cargo.toml'
    $workspaceText = [IO.File]::ReadAllText($workspaceManifest)
    $workspaceText = $workspaceText.Replace('    "tricerules-server",', "    `"tricerules-server`",`n    `"extra-member`",")
    [IO.File]::WriteAllText($workspaceManifest, $workspaceText)
    $before = @(Read-WorkflowTrace $fixture).Count
    $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Rust', '-Preview')
    Assert-Workflow ($result.ExitCode -eq 0 -and $result.Output -match 'extra-format-package') 'Preview omitted the added workspace package.'
    Assert-Workflow (@(Read-WorkflowTrace $fixture).Count -eq $before) 'Package discovery executed a command during preview.'
    [IO.File]::WriteAllText($workspaceManifest, $workspaceText.Replace('    "tricerules-proto",', '    "tricerules-proto", # ] comment must not end the member list'))
    $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Rust', '-Preview')
    foreach ($package in @('tricerules-proto', 'tricerules-core', 'tricerules-card-model', 'tricerules-cards', 'tricerules-server', 'extra-format-package')) {
        Assert-Workflow ($result.ExitCode -eq 0 -and $result.Output -match $package) "A comment containing a bracket silently omitted $package from formatting."
    }
    Assert-Workflow (@(Read-WorkflowTrace $fixture).Count -eq $before) 'Comment-aware discovery executed commands in preview.'
    foreach ($invalid in @('[package]', "[package]`nname = `"tricerules-proto`"`n")) {
        [IO.File]::WriteAllText((Join-Path $extra 'Cargo.toml'), $invalid)
        $before = @(Read-WorkflowTrace $fixture).Count
        $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Rust')
        Assert-Workflow ($result.ExitCode -ne 0 -and @(Read-WorkflowTrace $fixture).Count -eq $before) 'Missing or duplicate package identity executed an incomplete formatting plan.'
    }
    [IO.File]::WriteAllText($workspaceManifest, "[workspace]`nmembers = []`n")
    $before = @(Read-WorkflowTrace $fixture).Count
    $result = Invoke-WorkflowFixture $fixture 'verify.ps1' @('-Side', 'Rust')
    Assert-Workflow ($result.ExitCode -ne 0 -and @(Read-WorkflowTrace $fixture).Count -eq $before) 'Empty workspace membership reached verification commands.'
}
finally { Remove-WorkflowFixture $fixture }
Write-Output 'PASS verification workflow regression'
