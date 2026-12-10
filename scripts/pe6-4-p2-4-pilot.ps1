throw 'R1_EXECUTION_CLOSED: R1 authorizes fixtures only. A separately approved R2 checkpoint, plan binding and activation are required.'

# Deliberately unreachable in R1. Fixtures never import or invoke this file.
# R2 must review/approve concrete source/build/run identity and evidence-root binding.
$ErrorActionPreference='Stop'
Import-Module (Join-Path $PSScriptRoot 'pe6-4-p2-4-controller.psm1') -Force -DisableNameChecking
$plan=$null
if($null -eq $plan){throw 'R2_OWNER_PLAN_UNBOUND'}
$repo=Split-Path $PSScriptRoot -Parent
$hashes=0;$hashBytes=0L;$polls=0
function Hash([string]$Path) {
    $length=(Get-Item -LiteralPath $Path).Length
    if($script:hashes+1 -gt 115 -or $script:hashBytes+$length -gt 268435456){throw 'HashBudget'}
    $script:hashes++;$script:hashBytes+=$length
    return (Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant()
}
function GitRead([string[]]$Arguments) {
    $ErrorActionPreference='Continue'
    $lines=@(& git -c ('safe.directory='+$repo.Replace('\','/')) @Arguments 2>$null)
    if($LASTEXITCODE -ne 0){throw ('GitMetadata: '+($Arguments -join ' '))}
    return $lines
}
function SourceGate {
    if((GitRead @('rev-parse','HEAD')) -ne $plan.checkpoint -or (GitRead @('branch','--show-current')) -ne 'feature/pe6-independent-verification'){throw 'SourceIdentity'}
    if(@(GitRead @('status','--porcelain','--untracked-files=all')).Count -ne 0){throw 'CleanCheckpointRequired'}
    foreach($path in $frozen.Keys){
        if(-not [Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($frozen[$path],[IO.File]::ReadAllBytes((Join-Path $repo $path)))){throw 'ProtectedSourceChanged'}
    }
}
function OutputGate {
    $bytes=(Get-ChildItem -LiteralPath $run.root -File -Recurse|Measure-Object -Property Length -Sum).Sum
    if($bytes -gt 1048576){throw 'EvidenceSizeBudget'}
}
function CaptureStreams($State) {
    foreach($prefix in @('stdout','stderr')){
        try {
            $path=$State[$prefix+'_path']
            if($null -eq $path -or -not (Test-Path -LiteralPath $path)){continue}
            $patch=@{};$patch[$prefix+'_bytes']=(Get-Item -LiteralPath $path).Length
            $patch[$prefix+'_retention']='file'
            Set-P24Observation $State $State.validation_stage $patch
            if($patch[$prefix+'_bytes'] -gt 8192){throw 'StreamSizeBudget'}
            $patch=@{};$patch[$prefix+'_text']=[IO.File]::ReadAllText($path)
            $patch[$prefix+'_retention']='file_and_memory'
            Set-P24Observation $State $State.validation_stage $patch
            $patch=@{};$patch[$prefix+'_sha256']=Hash $path
            Set-P24Observation $State $State.validation_stage $patch
        } catch {Set-P24Failure $run $State 'CaptureFailure' $_.Exception.Message}
    }
}
function ExitObservation($State,$Process,$Watch,[string]$Basis) {
    if($null -eq $Process -or $null -eq $Watch){return}
    if(-not $State.external_final){
        Set-P24Observation $State $State.validation_stage @{external_ms=$Watch.Elapsed.TotalMilliseconds;external_basis='last_observation'}
    }
    try {
        if($Process.HasExited) {
            $patch=@{exit_observed_utc=[DateTime]::UtcNow.ToString('o');exit_code=$Process.ExitCode}
            if(-not $State.external_final){$patch.external_ms=$Watch.Elapsed.TotalMilliseconds;$patch.external_final=$true;$patch.external_basis=$Basis}
            Set-P24Observation $State $State.validation_stage $patch
            try{Set-P24Observation $State $State.validation_stage @{end_utc=$Process.ExitTime.ToUniversalTime().ToString('o')}}catch{
                Set-P24Observation $State $State.validation_stage @{observation_errors=@($State.observation_errors)+@('ExitTime unavailable: '+$_.Exception.Message)}
            }
        }
    } catch {Set-P24Failure $run $State 'ExitObservationFailure' $_.Exception.Message}
}
function Gcd([long]$A,[long]$B){$A=[Math]::Abs($A);while($B -ne 0){$r=$A%$B;$A=$B;$B=$r};return $A}
$frozen=@{};$frozenBytes=0L
# All values below must be bound in the separately reviewed R2 plan, never via env.
if($plan.genuine_attempts -ne 6 -or $plan.deadline_seconds -ne 115 -or $plan.wall_seconds -ne 720 -or $plan.reservation_seconds -ne 690 -or $plan.source_files.Count -gt 48){throw 'UnapprovedEnvelope'}
if(Test-Path -LiteralPath $plan.run_root){throw 'ExistingRunIdentity'}
SourceGate
foreach($path in $plan.source_files){
    if($path -notmatch '^[A-Za-z0-9_./-]+$' -or $path.Contains('..')){throw 'SourcePath'}
    $data=[IO.File]::ReadAllBytes((Join-Path $repo $path));$frozenBytes+=$data.Length
    if($frozenBytes -gt 8388608){throw 'FrozenSourceBudget'}
    $frozen[$path]=$data
    if((Hash (Join-Path $repo $path)) -ne $plan.source_sha256[$path]){throw 'SourceManifestMismatch'}
}
if((Hash $plan.cli_exe) -ne $plan.cli_sha256 -or (Hash $plan.helper_exe) -ne $plan.helper_sha256){throw 'ExecutableIdentity'}
$null=New-Item -ItemType Directory -Path $plan.run_root
$run=New-P24Run $plan.run_id $plan.run_root
Write-P24FreshText $run.root 'attempt-set.json' ($plan|ConvertTo-Json -Depth 12 -Compress)
$clock=[Diagnostics.Stopwatch]::StartNew()
$records=New-Object 'System.Collections.Generic.List[object]'
$state=$null
foreach($case in @(Get-P24Cases)){
    $state=New-P24Attempt $run $case.id
    $p=$null;$watch=$null
    try{
        SourceGate;OutputGate
        if(720-$clock.Elapsed.TotalSeconds -lt 120){throw 'AdmissionTimeBudget'}
        if((Hash $plan.cli_exe) -ne $plan.cli_sha256 -or (Hash $plan.helper_exe) -ne $plan.helper_sha256){throw 'ExecutableIdentity'}
        Set-P24Observation $state 'admission' @{
            executable=$plan.cli_exe;source_manifest_sha256=$plan.source_manifest_sha256
            cli_sha256=$plan.cli_sha256;helper_sha256=$plan.helper_sha256
            stdout_path=(Join-Path $run.root ($case.id+'.stdout.txt'))
            stderr_path=(Join-Path $run.root ($case.id+'.stderr.txt'))
        }
        foreach($path in @($state.stdout_path,$state.stderr_path,(Join-Path $run.root ($case.id+'.helper.stdout.txt')),(Join-Path $run.root ($case.id+'.helper.stderr.txt')))){
            if(Test-Path -LiteralPath $path){throw 'ExistingAttemptEvidence'}
        }
        if(720-$clock.Elapsed.TotalSeconds -lt 120){throw 'AdmissionTimeBudget'}
        Use-P24Slot $run $state
        if(-not (Save-P24Consumption $run $state)){throw 'ConsumptionPersistenceFailure'}
        if(720-$clock.Elapsed.TotalSeconds -lt 120){throw 'ConsumedWithoutLaunchTimeBudget'}
        Request-P24Launch $run $state
        $watch=[Diagnostics.Stopwatch]::StartNew()
        $p=Start-Process -FilePath $plan.cli_exe -ArgumentList $state.arguments -WorkingDirectory $repo -WindowStyle Hidden -PassThru -RedirectStandardOutput $state.stdout_path -RedirectStandardError $state.stderr_path
        Set-P24Observation $state 'process_created' @{process_created=$true;pid=$p.Id}
        $null=$p.Handle
        try{Set-P24Observation $state 'running' @{start_utc=$p.StartTime.ToUniversalTime().ToString('o')}}catch{
            Set-P24Observation $state 'running' @{observation_errors=@('StartTime unavailable: '+$_.Exception.Message)}
        }
        while(-not $p.HasExited){
            $polls++
            Set-P24Observation $state 'polling' @{external_ms=$watch.Elapsed.TotalMilliseconds;external_basis='live_observation'}
            if($polls -gt 720 -or $clock.Elapsed.TotalSeconds -ge 720 -or $watch.Elapsed.TotalSeconds -ge 120){throw 'ObservedTimeBudget'}
            $read=$false
            try{$p.Refresh();if(-not $p.HasExited){$working=$p.WorkingSet64;$peak=$p.PeakWorkingSet64;$read=$true}}
            catch{
                Set-P24Observation $state 'polling' @{sampling_status='read_failed';observation_errors=@($state.observation_errors)+@($_.Exception.Message)}
                if(-not $p.HasExited -or $state.sample_count -eq 0){throw}
            }
            if($read){Add-P24MemorySample $state $watch.Elapsed.TotalMilliseconds $working $peak}
            elseif($p.HasExited){Set-P24Observation $state 'polling' @{sampling_status='exit_race'}}
            foreach($path in @($state.stdout_path,$state.stderr_path)){if((Get-Item -LiteralPath $path).Length -gt 8192){throw 'StreamSizeBudget'}}
            OutputGate
            $null=$p.WaitForExit(1000)
        }
        ExitObservation $state $p $watch 'exit_observed'
        if(-not $p.WaitForExit(1000) -or $state.exit_code -ne 0 -or $state.sample_count -eq 0 -or $state.external_ms -gt 120000 -or $clock.Elapsed.TotalSeconds -ge 720){throw 'IncompleteInvocation'}
        if((Hash $plan.cli_exe) -ne $plan.cli_sha256){throw 'ExecutableIdentity'}
        CaptureStreams $state
        if($state.failed -or $state.stderr_bytes -ne 0){throw 'CliCaptureFailure'}
        $result=Read-P24Result $state.stdout_text $case.id $state.external_ms $state
        if($case.id -eq 'A' -and ($result.wins -ne 730541 -or $result.losses -ne 975909 -or $result.ties -ne 5854)){throw 'HistoricalMismatch'}
        if($case.id -eq 'B' -and ($result.wins -ne $records[0].wins -or $result.losses -ne $records[0].losses -or $result.ties -ne $records[0].ties)){throw 'SuitMismatch'}
        if($case.id -eq 'C' -and ($result.wins -ne $records[0].losses -or $result.losses -ne $records[0].wins -or $result.ties -ne $records[0].ties)){throw 'ReversalMismatch'}
        if($case.id -eq 'F' -and $result.wins -ne $result.losses){throw 'SelfReversalMismatch'}
        $ho=Join-Path $run.root ($case.id+'.helper.stdout.txt');$he=Join-Path $run.root ($case.id+'.helper.stderr.txt')
        Set-P24Observation $state 'helper' @{helper_status='attempted'}
        & $plan.helper_exe --case $case.id ([string]$result.wins) ([string]$result.losses) ([string]$result.ties) ([string]$result.total) 1> $ho 2> $he
        if($LASTEXITCODE -ne 0 -or (Get-Item -LiteralPath $he).Length -ne 0 -or (Get-Item -LiteralPath $ho).Length -gt 8192){throw 'ArithmeticHelperFailure'}
        $v=Get-Content -Raw -LiteralPath $ho|ConvertFrom-Json
        $w=$result.wins;$l=$result.losses;$t=$result.ties;$n=$result.total
        $cw=if($case.orientation -eq 'Exchanged'){$l}else{$w}
        if($v.valid -isnot [bool] -or -not $v.valid -or $v.classification -cne 'supplied_counts_arithmetic_only' -or $v.case -cne $case.id -or $v.key -ne $case.key -or $v.orientation -cne $case.orientation -or $v.applications -ne 48 -or $v.visits -ne 0 -or $v.address_checks -ne 0 -or $v.wins -ne $w -or $v.losses -ne $l -or $v.ties -ne $t -or $v.total -ne $n -or $v.canonical_wins -ne $cw -or $v.canonical_losses -ne $n-$cw-$t -or $v.canonical_ties -ne $t -or $v.sb_equity_numerator -ne 2*$w+$t -or $v.bb_equity_numerator -ne 2*$l+$t -or $v.equity_denominator -ne 2*$n -or @($v.utilities).Count -ne 3){throw 'ArithmeticHelperAssociation'}
        for($i=0;$i -lt 3;$i++){
            $stack=@(500,1000,1500)[$i];$u=$v.utilities[$i];$numerator=[long]$stack*($w-$l);$g=Gcd $numerator $n
            if($u.stack -ne $stack -or $u.sb_numerator -ne $numerator -or $u.bb_numerator -ne -$numerator -or $u.denominator -ne $n -or $u.reduced_sb_numerator -ne $numerator/$g -or $u.reduced_denominator -ne $n/$g){throw 'UtilityFraction'}
            $chips=[double]$numerator/$n;$bb=$chips/100
            Assert-P24Near $u.sb_chips $chips (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($chips))) 'SB chips'
            Assert-P24Near $u.bb_chips (-$chips) (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($chips))) 'BB chips'
            Assert-P24Near $u.sb_bb $bb (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($bb))) 'SB BB'
            Assert-P24Near $u.bb_bb (-$bb) (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($bb))) 'BB BB'
        }
        if((Hash $plan.helper_exe) -ne $plan.helper_sha256){throw 'HelperExecutableIdentity'}
        Set-P24Observation $state 'validated' @{validated_boards=$n;helper_status='passed'}
        if(-not (Save-P24Snapshot $run $state ($case.id+'.result.json'))){throw 'ResultPersistenceFailure'}
        Complete-P24Attempt $run $state
        $records.Add($result);OutputGate
        if($clock.Elapsed.TotalSeconds -ge 720){throw 'PilotTimeBudget'}
    } catch {
        Set-P24Failure $run $state 'AttemptFailure' $_.Exception.Message
        ExitObservation $state $p $watch 'exit_observed_after_failure'
        try{
            if($null -ne $p -and -not $p.HasExited){
                Set-P24Cleanup $run $state 'requested'
                $p.Kill()
                if($p.WaitForExit(5000)){Set-P24Cleanup $run $state 'confirmed'}else{Set-P24Cleanup $run $state 'unconfirmed' 'Exit not confirmed'}
            }else{Set-P24Cleanup $run $state 'not_needed'}
        }catch{Set-P24Cleanup $run $state 'failed' $_.Exception.Message}
        ExitObservation $state $p $watch 'cleanup_exit_observed'
        CaptureStreams $state
        if(-not (Save-P24Snapshot $run $state ($case.id+'.failure.json'))){Write-Error -ErrorAction Continue ('Persistence unavailable: '+($state.failure_message))}
        break
    }
}
if($null -ne $state){
    if($clock.Elapsed.TotalSeconds -ge 720){Set-P24Failure $run $state 'ClosureTimeBudget' 'Pilot wall exceeded'}
    $ok=Close-P24Run $run $state
    if($clock.Elapsed.TotalSeconds -ge 720){
        Set-P24Failure $run $state 'ClosureTimeBudget' 'Final readback wall exceeded'
        $null=Save-P24Snapshot $run $state 'closure-time-failure.json';$ok=$false
    }
    if(-not $ok){throw ('FAILED_STOPPED: '+$state.failure_message)}
}

