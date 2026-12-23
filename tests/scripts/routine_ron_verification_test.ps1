param([string] $PowerShell = (Get-Process -Id $PID).Path)
. (Join-Path $PSScriptRoot 'workflow_test_helpers.ps1')
$implementation = Join-Path $sourceRepo 'scripts/routine-ron-checks.ps1'
Assert-Workflow (Test-Path -LiteralPath $implementation -PathType Leaf) 'Missing routine RON eligibility and test selection implementation.'
. $implementation

function Assert-Rejected {
    param([scriptblock] $Action, [string] $Message)
    $rejected = $false
    try { $null = & $Action } catch { $rejected = $true }
    Assert-Workflow $rejected $Message
}

$fixture = New-WorkflowFixture
try {
    # Inventory the fixture as Git would. The independent real-gate run checks the
    # native Git integration; this keeps the fixture usable under .git write restrictions.
    $fakeGitlinkId = 'a' * 40
    $fakeGitlinkDirty = $false
    function git {
        if ($args -contains '--stage') {
            $global:LASTEXITCODE = 0
            "160000 $fakeGitlinkId 0`tvendor/test`0"
            return
        }
        if ($args -contains 'status') {
            $global:LASTEXITCODE = 0
            if ($fakeGitlinkDirty) { ' M vendor/test' }
            return
        }
        $names = @(Get-ChildItem -LiteralPath $fixture -File -Recurse -Force | ForEach-Object {
            $_.FullName.Substring($fixture.Length + 1).Replace('\', '/')
        } | Where-Object { $_ -notmatch '(^|/)build/' -and $_ -notmatch '(^|/)ignored[^/]*\.(ron|rs)$' })
        $names += 'vendor/test'
        $global:LASTEXITCODE = 0
        [string]::Join("`0", $names) + "`0"
    }
    $data = Join-Path $fixture 'tricerules/tricerules-cards/data'
    $scenarios = Join-Path $fixture 'tricerules/tricerules-core/tests/scenario'
    $cardsTests = Join-Path $fixture 'tricerules/tricerules-cards/tests'
    foreach ($dir in @($data, $scenarios, $cardsTests)) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
    [IO.File]::WriteAllText((Join-Path $fixture '.gitignore'), "build/`ntricerules/target/`nignored*.ron`n")
    [IO.File]::WriteAllText((Join-Path $data 'other.ron'), 'old card')
    [IO.File]::WriteAllText((Join-Path $scenarios 'example.rs'), 'old tests')
    [IO.File]::WriteAllText((Join-Path $cardsTests 'example.rs'), 'old card tests')
    [IO.File]::WriteAllText((Join-Path $fixture 'tricerules/tricerules-core/tests/scenario.rs'), '#[path = "scenario/example.rs"] mod example;')
    [IO.File]::WriteAllText((Join-Path $fixture 'tricerules/tricerules-core/tests/scenario_2.rs'),
        '#[path = "scenario/other.rs"] mod other; #[path = "scenario/longer.rs"] mod longer;')
    $engineDir = Join-Path $fixture 'tricerules/tricerules-core/src'
    New-Item -ItemType Directory -Force -Path $engineDir | Out-Null
    [IO.File]::WriteAllText((Join-Path $engineDir 'engine.rs'), 'verified engine')
    [IO.File]::WriteAllText((Join-Path $engineDir 'ignored_compiled.rs'), 'verified ignored source')
    $baseline = Get-VerificationInputSnapshot -Repository $fixture

    $card = Join-Path $data 'example.ron'
    $cardText = '(id: "example", name: "Example")'
    [IO.File]::WriteAllText($card, $cardText)
    [IO.File]::WriteAllText((Join-Path $scenarios 'example.rs'), 'old tests plus an assertion on "example"')
    [IO.File]::WriteAllText((Join-Path $cardsTests 'example.rs'), 'old card tests plus assertion')
    $current = Get-VerificationInputSnapshot -Repository $fixture
    $plan = Get-RoutineRonPlan -Repository $fixture -Baseline $baseline -Current $current
    Assert-Workflow (@($plan.Cards).Count -eq 1 -and $plan.Cards[0] -eq 'example') 'The changed card was not selected.'
    # The card package runs in full, so only scenario modules are selected here.
    Assert-Workflow (@($plan.Tests).Count -eq 1 -and $plan.Tests[0].Package -eq 'tricerules-core' -and
        $plan.Tests[0].Target -eq 'scenario' -and $plan.Tests[0].Name -eq 'example::') 'The scenario module that names the card was not selected.'

    # An unchanged module that names the card runs too; one that only names a longer ID does not.
    [IO.File]::WriteAllText((Join-Path $scenarios 'example.rs'), 'old tests')
    $other = Join-Path $scenarios 'other.rs'
    $longer = Join-Path $scenarios 'longer.rs'
    [IO.File]::WriteAllText($other, 'fn t() { play("example") }')
    [IO.File]::WriteAllText($longer, 'fn t() { play("example_two") }')
    $extended = Get-VerificationInputSnapshot -Repository $fixture
    $plan = Get-RoutineRonPlan -Repository $fixture -Baseline ([pscustomobject]@{ Version = $extended.Version; ContextSha256 = $extended.ContextSha256
        Files = @($extended.Files | Where-Object { $_.Path -notmatch 'data/example\.ron$' }) }) -Current $extended
    Assert-Workflow (@($plan.Tests).Count -eq 1 -and $plan.Tests[0].Target -eq 'scenario_2' -and
        $plan.Tests[0].Name -eq 'other::') 'An unchanged module that names the card was not selected exactly.'
    Remove-Item -LiteralPath $other
    Remove-Item -LiteralPath $longer
    [IO.File]::WriteAllText((Join-Path $scenarios 'example.rs'), 'old tests plus an assertion on "example"')

    foreach ($path in @('tricerules/tricerules-core/src/new.rs', 'tricerules/tricerules-cards/data/tokens/token.ron',
            'tricerules/tricerules-core/tests/scenario/helpers.rs', 'tricerules/tricerules-core/tests/scenario.rs',
            'tricerules/tricerules-core/tests/scenario_2.rs')) {
        $absolute = Join-Path $fixture $path
        $parent = Split-Path -Parent $absolute
        if (-not (Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }
        $original = if (Test-Path -LiteralPath $absolute) { [IO.File]::ReadAllText($absolute) } else { $null }
        [IO.File]::WriteAllText($absolute, 'out-of-scope change')
        $candidate = Get-VerificationInputSnapshot -Repository $fixture
        Assert-Rejected { Get-RoutineRonPlan -Repository $fixture -Baseline $baseline -Current $candidate } "Accepted out-of-scope change: $path"
        if ($null -eq $original) { Remove-Item -LiteralPath $absolute } else { [IO.File]::WriteAllText($absolute, $original) }
    }
    # build.rs includes ignored RON files too: they cannot disappear from the comparison.
    $ignored = Join-Path $data 'ignored_hidden.ron'
    [IO.File]::WriteAllText($ignored, 'ignored but compiled')
    $candidate = Get-VerificationInputSnapshot -Repository $fixture
    $failure = $null
    try { $null = Get-RoutineRonPlan -Repository $fixture -Baseline $baseline -Current $candidate } catch { $failure = $_.ToString() }
    Assert-Workflow ($failure -match 'Ignored input change') 'Accepted ignored embedded RON.'
    Remove-Item -LiteralPath $ignored

    # The Git inventory is identical across this simulated committed edit; comparing
    # snapshots must still notice that the verified engine bytes changed.
    [IO.File]::WriteAllText((Join-Path $engineDir 'engine.rs'), 'changed and committed engine')
    $candidate = Get-VerificationInputSnapshot -Repository $fixture
    Assert-Rejected { Get-RoutineRonPlan -Repository $fixture -Baseline $baseline -Current $candidate } 'Accepted an engine change already present in the Git inventory.'
    [IO.File]::WriteAllText((Join-Path $engineDir 'engine.rs'), 'verified engine')
    [IO.File]::WriteAllText((Join-Path $engineDir 'ignored_compiled.rs'), 'changed ignored source')
    $candidate = Get-VerificationInputSnapshot -Repository $fixture
    Assert-Rejected { Get-RoutineRonPlan -Repository $fixture -Baseline $baseline -Current $candidate } 'Accepted an ignored compiled source change.'
    [IO.File]::WriteAllText((Join-Path $engineDir 'ignored_compiled.rs'), 'verified ignored source')
    $fakeGitlinkId = 'b' * 40
    $candidate = Get-VerificationInputSnapshot -Repository $fixture
    Assert-Rejected { Get-RoutineRonPlan -Repository $fixture -Baseline $baseline -Current $candidate } 'Accepted a changed committed Git submodule.'
    $fakeGitlinkId = 'a' * 40
    $fakeGitlinkDirty = $true
    Assert-Rejected { Get-VerificationInputSnapshot -Repository $fixture } 'Accepted a dirty Git submodule.'
    $fakeGitlinkDirty = $false

    $oldCard = Join-Path $data 'other.ron'
    Remove-Item -LiteralPath $oldCard
    $candidate = Get-VerificationInputSnapshot -Repository $fixture
    Assert-Rejected { Get-RoutineRonPlan -Repository $fixture -Baseline $baseline -Current $candidate } 'Accepted a deleted card definition.'
    [IO.File]::WriteAllText($oldCard, 'old card')

    [IO.File]::WriteAllText($card, '(id: "example", name: "Example", spell_effect: [CreateTokens(token: "shared")])')
    $candidate = Get-VerificationInputSnapshot -Repository $fixture
    Assert-Rejected { Get-RoutineRonPlan -Repository $fixture -Baseline $baseline -Current $candidate } 'Accepted a card with shared-token dependencies.'
    [IO.File]::WriteAllText($card, $cardText)
    [IO.File]::WriteAllText((Join-Path $scenarios 'example.rs'), 'old tests plus an unrelated assertion')
    $candidate = Get-VerificationInputSnapshot -Repository $fixture
    Assert-Rejected { Get-RoutineRonPlan -Repository $fixture -Baseline $baseline -Current $candidate } 'Accepted a card that no scenario names.'
    $rows = Join-Path $fixture 'tricerules/tricerules-core/tests/card_rows'
    New-Item -ItemType Directory -Force -Path $rows | Out-Null
    [IO.File]::WriteAllText((Join-Path $rows 'new.ron'), '[(name: "draws", setup: [Hand(card: "example")])]')
    $candidate = Get-VerificationInputSnapshot -Repository $fixture
    $plan = Get-RoutineRonPlan -Repository $fixture -Baseline $baseline -Current $candidate
    Assert-Workflow (@($plan.Tests | Where-Object { $_.Target -eq 'card_rows' -and $_.Name -eq 'card_rows' }).Count -eq 1) 'A new card row that names the card was not selected.'
    [IO.File]::WriteAllText((Join-Path $scenarios 'new_module.rs'), 'new test module for "example"')
    $candidate = Get-VerificationInputSnapshot -Repository $fixture
    Assert-Rejected { Get-RoutineRonPlan -Repository $fixture -Baseline $baseline -Current $candidate } 'Accepted a new test module.'
}
finally { Remove-WorkflowFixture $fixture }
Write-Output 'PASS routine RON eligibility and affected-test selection'
