$ErrorActionPreference = 'Stop'

function Assert-True {
    param(
        [Parameter(Mandatory)]
        [bool] $Condition,

        [Parameter(Mandatory)]
        [string] $Message
    )

    if (-not $Condition) {
        throw $Message
    }
}

$repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$pruner = Join-Path $repo 'scripts\prune-evidence.ps1'
$root = Join-Path ([System.IO.Path]::GetTempPath()) ("cockatrice-prune-evidence-test-" + [guid]::NewGuid())
$build = Join-Path $root 'build'
$campaign = Join-Path $build 'campaign'
$logs = Join-Path $build 'verification-logs'
$old = [DateTime]::UtcNow.AddDays(-40)

function Set-OldTimestamp {
    param([string] $Path)
    Get-ChildItem -LiteralPath $Path -Recurse -Force -ErrorAction SilentlyContinue |
        ForEach-Object { $_.LastWriteTimeUtc = $old }
    (Get-Item -LiteralPath $Path -Force).LastWriteTimeUtc = $old
}

function New-EvidenceFile {
    param([string] $Path, [string] $Value = 'evidence')
    New-Item -ItemType Directory -Path (Split-Path -Parent $Path) -Force | Out-Null
    Set-Content -LiteralPath $Path -Value $Value
}

try {
    foreach ($directory in @($campaign, $logs)) { New-Item -ItemType Directory -Path $directory -Force | Out-Null }

    $oldReport = Join-Path $campaign 'old.report.json'
    $freshReport = Join-Path $campaign 'fresh.report.json'
    New-EvidenceFile $oldReport
    New-EvidenceFile $freshReport

    $oldLog = Join-Path $logs 'old-command.log'
    New-EvidenceFile $oldLog

    $completedRun = Join-Path $logs 'verify-completed'
    New-EvidenceFile (Join-Path $completedRun 'frames.pb')
    New-EvidenceFile (Join-Path $completedRun 'summary.json') '{"Status":"Pass","CompletedAt":"2026-01-01T00:00:00Z"}'

    $liveRun = Join-Path $logs 'verify-live'
    New-EvidenceFile (Join-Path $liveRun 'frames.pb')
    New-EvidenceFile (Join-Path $liveRun 'summary.json') '{"Status":"Running","CompletedAt":null}'

    $baselineRun = Join-Path $logs 'verify-baseline'
    New-EvidenceFile (Join-Path $baselineRun 'run.log')
    New-EvidenceFile (Join-Path $baselineRun 'routine-inputs.json') '{"Version":1}'
    New-EvidenceFile (Join-Path $baselineRun 'summary.json') '{"Status":"Pass","CompletedAt":"2026-01-01T00:00:00Z"}'

    $archive = Join-Path $logs 'verify-archived.zip'
    New-EvidenceFile $archive 'archive'

    $buildOutput = Join-Path $build 'windows-ninja-all\keep.txt'
    New-EvidenceFile $buildOutput

    # Tracked history must survive even when it is old: a git worktree's committed campaign files are
    # repository content, not disposable evidence. The pruner resolves its repository from its own
    # script location, so run a copy inside a scratch repo to exercise that path.
    $trackedRoot = Join-Path $root 'tracked-repo'
    $trackedScripts = Join-Path $trackedRoot 'scripts'
    New-Item -ItemType Directory -Path $trackedScripts -Force | Out-Null
    Copy-Item -LiteralPath $pruner -Destination (Join-Path $trackedScripts 'prune-evidence.ps1') -Force
    $trackedPruner = Join-Path $trackedScripts 'prune-evidence.ps1'
    $trackedBuild = Join-Path $trackedRoot 'build'
    $trackedCampaign = Join-Path $trackedBuild 'campaign'
    $trackedHistory = Join-Path $trackedCampaign 'queue-old\cards.tsv'
    New-EvidenceFile $trackedHistory
    & git -C $trackedRoot init --quiet 2>$null | Out-Null
    & git -C $trackedRoot add -- 'build/campaign/queue-old/cards.tsv' 2>$null | Out-Null
    Set-OldTimestamp (Join-Path $trackedCampaign 'queue-old')

    Get-ChildItem -LiteralPath $logs -Directory -Force | ForEach-Object { Set-OldTimestamp $_.FullName }
    Set-OldTimestamp $oldReport
    Set-OldTimestamp $oldLog
    Set-OldTimestamp $archive
    Set-OldTimestamp $buildOutput

    & $pruner -Days 14 -BuildRoot $build -Quiet
    Assert-True ($LASTEXITCODE -eq 0) 'Dry run failed.'
    Assert-True (Test-Path -LiteralPath $oldReport) 'Dry run deleted a campaign report.'
    Assert-True (Test-Path -LiteralPath (Join-Path $completedRun 'frames.pb')) 'Dry run deleted capture frames.'

    & $pruner -Days 14 -BuildRoot $build -Apply -Quiet
    Assert-True ($LASTEXITCODE -eq 0) 'Prune run failed.'

    Assert-True (-not (Test-Path -LiteralPath $oldReport)) 'Expired campaign report was not removed.'
    Assert-True (Test-Path -LiteralPath $freshReport) 'Fresh campaign report was removed.'
    Assert-True (-not (Test-Path -LiteralPath $oldLog)) 'Expired verification log was not removed.'
    Assert-True (-not (Test-Path -LiteralPath (Join-Path $completedRun 'frames.pb'))) 'Expired capture frames were not removed.'
    Assert-True (Test-Path -LiteralPath (Join-Path $completedRun 'summary.json')) 'Completed verification summary was removed.'
    Assert-True (Test-Path -LiteralPath (Join-Path $liveRun 'frames.pb')) 'An incomplete verification run was pruned.'
    Assert-True (Test-Path -LiteralPath (Join-Path $liveRun 'summary.json')) 'An incomplete verification summary was pruned.'
    Assert-True (Test-Path -LiteralPath (Join-Path $baselineRun 'run.log')) 'A run holding routine inputs was pruned.'
    Assert-True (Test-Path -LiteralPath (Join-Path $baselineRun 'routine-inputs.json')) 'Protected routine inputs were removed.'
    Assert-True (Test-Path -LiteralPath $archive) 'An archived evidence bundle was pruned.'
    Assert-True (Test-Path -LiteralPath $buildOutput) 'A build directory outside the evidence roots was touched.'

    & $trackedPruner -Days 14 -BuildRoot $trackedBuild -Apply -Quiet
    Assert-True ($LASTEXITCODE -eq 0) 'Tracked-history prune run failed.'
    Assert-True (Test-Path -LiteralPath $trackedHistory) 'Tracked campaign history was pruned by age.'

    $disabled = Join-Path $campaign 'disabled.report.json'
    New-EvidenceFile $disabled
    Set-OldTimestamp $disabled
    & $pruner -Days 0 -BuildRoot $build -Apply -Quiet
    Assert-True ($LASTEXITCODE -eq 0) 'Disabled retention failed.'
    Assert-True (Test-Path -LiteralPath $disabled) 'Disabled retention removed an item.'

    # Delivery records are force-added under the ignored build directory. However old they are,
    # retention must leave tracked files in place and prune only their untracked neighbours.
    $checkout = Join-Path $root 'checkout'
    $trackedBuild = Join-Path $checkout 'build'
    $trackedCampaign = Join-Path $trackedBuild 'campaign'
    New-Item -ItemType Directory -Path $trackedCampaign -Force | Out-Null
    & git -C $checkout init --quiet
    Assert-True ($LASTEXITCODE -eq 0) 'git init failed.'
    Set-Content -LiteralPath (Join-Path $checkout '.gitignore') -Value 'build*'

    $trackedReport = Join-Path $trackedCampaign 'final-report.md'
    $trackedQueue = Join-Path $trackedCampaign 'queue-v50'
    $trackedQueueFile = Join-Path $trackedQueue 'queue.tsv'
    $untrackedQueueFile = Join-Path $trackedQueue 'scratch.log'
    $trackedOnlyDir = Join-Path $trackedCampaign 'families'
    $trackedOnlyFile = Join-Path $trackedOnlyDir 'family.tsv'
    $untrackedDir = Join-Path $trackedCampaign 'queue-scratch'
    $untrackedDirFile = Join-Path $untrackedDir 'run.log'
    foreach ($path in @($trackedReport, $trackedQueueFile, $untrackedQueueFile, $trackedOnlyFile, $untrackedDirFile)) {
        New-EvidenceFile $path
    }
    & git -C $checkout add -f -- build/campaign/final-report.md build/campaign/queue-v50/queue.tsv build/campaign/families/family.tsv
    Assert-True ($LASTEXITCODE -eq 0) 'git add failed.'
    Get-ChildItem -LiteralPath $trackedCampaign -Force | ForEach-Object { Set-OldTimestamp $_.FullName }

    $dryRun = (& $pruner -Days 14 -BuildRoot $trackedBuild) -join "`n"
    Assert-True ($LASTEXITCODE -eq 0) 'Tracked dry run failed.'
    Assert-True ($dryRun -match 'SKIP tracked evidence: campaign[\\/]final-report\.md') 'A tracked file was not reported as kept.'
    Assert-True ($dryRun -match 'SKIP tracked evidence: campaign[\\/]families') 'A directory of tracked files was not reported as kept.'
    Assert-True ($dryRun -match 'WOULD PRUNE campaign[\\/]queue-v50') 'Untracked files beside tracked ones were not offered for pruning.'

    & $pruner -Days 14 -BuildRoot $trackedBuild -Apply -Quiet
    Assert-True ($LASTEXITCODE -eq 0) 'Tracked prune run failed.'
    Assert-True (Test-Path -LiteralPath $trackedReport) 'A tracked campaign report was removed.'
    Assert-True (Test-Path -LiteralPath $trackedQueueFile) 'A tracked file inside an expired directory was removed.'
    Assert-True (Test-Path -LiteralPath $trackedOnlyFile) 'A directory of tracked files was removed.'
    Assert-True (-not (Test-Path -LiteralPath $untrackedQueueFile)) 'An untracked file beside tracked evidence was not removed.'
    Assert-True (-not (Test-Path -LiteralPath $untrackedDir)) 'An expired untracked directory was not removed.'
    $status = (& git -C $checkout diff --name-status -- build) -join "`n"
    Assert-True (-not $status) "Pruning changed tracked files: $status"

    Write-Output 'PASS evidence retention'
}
finally {
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
}
