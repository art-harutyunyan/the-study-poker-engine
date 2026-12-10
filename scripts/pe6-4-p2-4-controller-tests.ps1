# R1 fixture-only regression suite. Never load the genuine pilot entry.
param([ValidateSet('Red','Full')][string]$Selection = 'Full',
      [ValidateRange(0,4)][int]$Invocation = 0)
$ErrorActionPreference = 'Stop'
Import-Module (Join-Path $PSScriptRoot 'pe6-4-p2-4-controller.psm1') -Force -DisableNameChecking
$repo = Split-Path $PSScriptRoot -Parent
$root = Join-Path $repo 'target/pe6-4-p2-4-r1/r1-9ff0471-20261210'
$raw = [IO.File]::ReadAllText((Join-Path $repo 'tests/fixtures/pe6-4-p2-4/retained-a.json'))
$j = $raw | ConvertFrom-Json
$script:checks = 0
$cases = New-Object 'System.Collections.Generic.List[object]'
function Check($Condition, [string]$Message) {
    $script:checks++
    if (-not $Condition) { throw $Message }
}
function Reject([scriptblock]$Body, [string]$Category) {
    $caught = $null
    try { & $Body } catch { $caught = $_.Exception.Message }
    Check ($null -ne $caught -and $caught.Contains($Category)) "Expected $Category; got $caught"
}
function Case([string]$Id, [scriptblock]$Body, $Data) {
    $cases.Add(@{id=$Id; body=$Body; data=$Data})
}
function Synthetic {
    $r = New-P24Run ('fixture-' + $script:caseId) $script:caseRoot
    $s = New-P24Attempt $r 'A'
    return @{run=$r; state=$s}
}
function Observed($Pair, [int]$Level) {
    $r=$Pair.run; $s=$Pair.state
    Use-P24Slot $r $s
    Check (Save-P24Consumption $r $s) 'Consumption must persist before simulated launch'
    Request-P24Launch $r $s
    if ($Level -ge 1) {
        Set-P24Observation $s 'process_created' @{process_created=$true; pid=424242; start_utc='2000-01-01T00:00:00Z'}
    }
    if ($Level -ge 2) {
        Add-P24MemorySample $s 100.0 12345678L 34567890L
        Add-P24MemorySample $s 200.0 23456789L 45678901L
    }
    if ($Level -ge 3) {
        Set-P24Observation $s 'exited' @{
            end_utc='2000-01-01T00:00:04Z'; exit_observed_utc='2000-01-01T00:00:04Z'
            exit_code=0; external_ms=3210.25; external_final=$true; external_basis='exit_observed'
            stdout_text=$raw; stdout_bytes=512L
            stderr_text=''; stderr_bytes=0L; stdout_retention='in_memory_fixture'
            stderr_retention='in_memory_fixture'
            stdout_path='fixture://A.stdout';stderr_path='fixture://A.stderr'
            stdout_sha256='a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01'
            stderr_sha256='e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855'
        }
    }
}
function CompleteSchema($Snapshot) {
    foreach ($key in @('run_id','attempt_id','case','cards','current_slot_consumed',
        'consumed_record_persisted','launch_attempted','process_created','pid',
        'launch_request_utc','start_utc','end_utc','exit_observed_utc','exit_code',
        'external_ms','external_final','external_basis','calculation_ms',
        'calculation_validated','sample_count','first_sample_ms','last_sample_ms',
        'last_working_bytes','maximum_working_bytes','last_peak_bytes','maximum_peak_bytes',
        'sampling_status','observation_errors','full_lifetime_peak_verified',
        'stdout_path','stderr_path','stdout_bytes','stderr_bytes','stdout_sha256',
        'stderr_sha256','stdout_text','stderr_text','stdout_retention','stderr_retention',
        'validation_stage','failure_category','failure_message','secondary_errors',
        'cleanup','slot_board_charge','reported_boards','validated_boards','persistence')) {
        Check ($Snapshot.Contains($key)) "Missing schema field $key"
    }
}
Case 'A01' {
    $v = Read-P24Result $raw 'A' 3210.25
    Check ($v.wins -eq 730541 -and $v.losses -eq 975909 -and $v.ties -eq 5854 -and $v.total -eq 1712304) 'Historical counts changed'
    Check ($v.percentage_fields_validated -eq 8) 'All eight percentages must pass'
    Check ($v.calculation_ms -eq 2887.8493) 'Retained timing changed'
} $null
foreach ($type in @('Decimal','Double','Int32','Int64')) {
    foreach ($value in @(0,42,100)) {
        $inputValue = switch ($type) {
            'Decimal' {if($value -eq 42){[decimal]42.5}else{[decimal]$value}}
            'Double' {if($value -eq 42){[double]42.5}else{[double]$value}}
            'Int32' {[int]$value}
            'Int64' {[long]$value}
        }
        Case ('B' + ('{0:D2}' -f (1 + @($cases | Where-Object {$_.id.StartsWith('B')}).Count))) {
            param($d)
            Assert-P24Near $d.value $d.expected 0.0 'matrix'
            Check $true 'supported representation rejected'
        } @{value=$inputValue; expected=[double]$inputValue}
    }
}
$negative = @(
    @{a=$null;e=0;t=1e-12;want='MissingValue'},
    @{a='42';e=42;t=1e-12;want='UnsupportedNumericType'},
    @{a='bad';e=0;t=1e-12;want='UnsupportedNumericType'},
    @{a=$true;e=1;t=1e-12;want='UnsupportedNumericType'},
    @{a=@(1,2);e=1;t=1e-12;want='UnsupportedNumericType'},
    @{a=[pscustomobject]@{x=1};e=1;t=1e-12;want='UnsupportedNumericType'},
    @{a=[double]::NaN;e=0;t=1e-12;want='NonFiniteValue'},
    @{a=[double]::PositiveInfinity;e=0;t=1e-12;want='NonFiniteValue'},
    @{a=[double]::NegativeInfinity;e=0;t=1e-12;want='NonFiniteValue'},
    @{a=[long]::Parse('9007199254740993');e=0;t=1e-12;want='UnsafeNumericConversion'},
    @{a=[decimal]::Parse('9007199254740993');e=0;t=1e-12;want='UnsafeNumericConversion'},
    @{a=0;e=$null;t=1e-12;want='MissingValue'},
    @{a=0;e='0';t=1e-12;want='UnsupportedNumericType'},
    @{a=0;e=[double]::NaN;t=1e-12;want='NonFiniteValue'},
    @{a=0;e=0;t=-1;want='InvalidTolerance'},
    @{a=0;e=0;t=[double]::NaN;want='InvalidTolerance'},
    @{a=0;e=0;t=[double]::PositiveInfinity;want='InvalidTolerance'},
    @{a=0;e=0;t='wrong';want='InvalidTolerance'}
)
for($i=0;$i -lt $negative.Count;$i++) {
    Case ('C'+('{0:D2}' -f ($i+1))) {
        param($d)
        Reject { Assert-P24Near $d.a $d.e $d.t 'negative' } $d.want
        if($d.t -is [string]) {
            foreach($bad in @($null,$true,@(1),[pscustomobject]@{x=1})) {
                Reject { Assert-P24Near 0 0 $bad 'bad-tolerance' } 'InvalidTolerance'
            }
        }
    } $negative[$i]
}
for($i=0;$i -lt 4;$i++) {
    Case ('D'+('{0:D2}' -f ($i+1))) {
        param($d)
        foreach($t in @([double]1e-12, [double](32*2.2204460492503131e-16))) {
            $value = @([double]0, [double]($t/2), $t, [double]($t*2))[$d]
            if($d -eq 3) { Reject { Assert-P24Near $value 0 $t 'boundary' } 'NumericMismatch' }
            else { Assert-P24Near $value 0 $t 'boundary'; Check $true 'boundary rejected' }
        }
    } $i
}
$counts=@(
    @{v=[int]0;ok=$true;want=0L}, @{v=[long]1712304;ok=$true;want=1712304L},
    @{v=-1;ok=$false}, @{v=[double]0.5;ok=$false},
    @{v=[long]::MaxValue;ok=$false}, @{v=$null;ok=$false},
    @{v='1';ok=$false}, @{v=$true;ok=$false}, @{v=[decimal]1;ok=$false}
)
for($i=0;$i -lt $counts.Count;$i++) {
    Case ('E'+('{0:D2}' -f ($i+1))) {
        param($d)
        if($d.ok){Check ((Get-P24Count $d.v 'count') -eq $d.want) 'Valid integer rejected'}
        else {Reject {Get-P24Count $d.v 'count'} 'InvalidCount'}
    } $counts[$i]
}
Case 'E10' {
    Reject {Read-P24Result ($raw.Replace('"total_boards":1712304','"total_boards":1712303')) 'A' 3210.25} 'CountConservation'
    Reject {Read-P24Result $raw 'A' '3210.25'} 'DurationMismatch'
} $null
Case 'E11' { Reject {Read-P24Result ($raw.Replace('"wins":730541','"wins":730540')) 'A' 3210.25} 'CountConservation' } $null
Case 'E12' { Reject {Read-P24Result ($raw.Replace('"losses":730541','"losses":730540')) 'A' 3210.25} 'CountConservation' } $null
for($i=1;$i -le 12;$i++) {
    Case ('F'+('{0:D2}' -f $i)) {
        param($d)
        $pair=Synthetic; $r=$pair.run; $s=$pair.state
        $level=switch($d){1{-1};2{0};3{1};4{2};default{3}}
        if($level -ge 0){Observed $pair $level}
        if($d -eq 4){Set-P24Observation $s 'polling' @{sampling_status='read_failed';observation_errors=@('Synthetic read error after samples')}}
        if($d -eq 5){Set-P24Observation $s 'exited' @{sampling_status='exit_race';observation_errors=@('Synthetic exit before subsequent sample')}}
        if($d -eq 6) {
            Set-P24Observation $s 'json' @{stdout_text='{';stdout_bytes=1L;stdout_sha256=$null;stdout_retention='in_memory_fixture'}
            try{Read-P24Result '{' 'A' 3210.25 $s}catch{Set-P24Failure $r $s 'JsonParseFailure' $_.Exception.Message}
        } elseif($d -eq 7) {
            $bad=$raw.Replace('"win_percent":42.664211495155065','"win_percent":"42.664211495155065"')
            Set-P24Observation $s 'json' @{stdout_text=$bad;stdout_bytes=[Text.Encoding]::UTF8.GetByteCount($bad);stdout_sha256=$null}
            try{Read-P24Result $bad 'A' 3210.25 $s}catch{Set-P24Failure $r $s 'UnsupportedNumericType' $_.Exception.Message}
        } elseif($d -eq 8) {
            $bad=$raw.Replace('"win_percent":42.664211495155065','"win_percent":0')
            Set-P24Observation $s 'json' @{stdout_text=$bad;stdout_bytes=[Text.Encoding]::UTF8.GetByteCount($bad);stdout_sha256=$null}
            try{Read-P24Result $bad 'A' 3210.25 $s}catch{Set-P24Failure $r $s 'NumericMismatch' $_.Exception.Message}
        } elseif($d -eq 11) {
            $null=Read-P24Result $raw 'A' 3210.25 $s
            Check (-not (Save-P24Snapshot $r $s 'absent/attempt.json')) 'Missing destination must fail'
            $lostRun=New-P24Run 'fixture-all-destinations-lost' (Join-Path $r.root 'absent-all')
            $lost=New-P24Attempt $lostRun 'A'
            Check (-not (Save-P24Snapshot $lostRun $lost 'failure.json')) 'All unavailable destinations claimed success'
            Check ($lostRun.stopped -and $lost.persistence.errors.Count -eq 2 -and $lost.failed) 'All-destination failure concealed'
            Check ($null -eq $lost.pid -and -not $lost.launch_attempted) 'Persistence failure invented a launch'
        } else {
            if($level -ge 3){$null=Read-P24Result $raw 'A' 3210.25 $s}
            if($d -eq 9){Set-P24Observation $s 'helper' @{helper_status='attempted'}}
            $category=if($d -eq 9){'ArithmeticHelperFailure'}else{'SyntheticFailure'}
            Set-P24Failure $r $s $category 'Explicit synthetic failure, not original A measurements'
        }
        if($d -eq 10){Set-P24Cleanup $r $s 'failed' 'Synthetic cleanup exception'}
        if($d -eq 12){
            Write-P24FreshText $r.root 'closure.json' 'pre-existing closure fixture'
            Check (-not (Close-P24Run $r $s)) 'Closure collision must remain failed'
            $secondRoot=Join-Path $r.root 'pending-candidate'
            $null=New-Item -ItemType Directory -Path $secondRoot
            $second=New-P24Run 'fixture-closure' $secondRoot
            $last=New-P24Attempt $second 'F'
            # Explicit synthetic closure preconditions, no completed genuine run.
            $second.completed=6;$second.consumed=6;$second.reserved_seconds=690
            Check (Close-P24Run $second $last) 'Synthetic closure check failed'
            $pending=Get-Content -Raw -LiteralPath (Join-Path $secondRoot 'closure.json')|ConvertFrom-Json
            Check ($pending.status -eq 'CLOSURE_PENDING' -and $pending.provisional -and $pending.failure_precedence.Contains('supersedes')) 'Premature durable success'
            Set-P24Failure $second $last 'FinalReadbackFailure' 'Synthetic post-check failure'
            Check (Save-P24Snapshot $second $last 'final-failure.json') 'Final failure not retained'
            Check ($second.status -eq 'FAILED_STOPPED') 'Post-closure failure became successful'
        }
        $snap=New-P24Snapshot $s
        CompleteSchema $snap
        Check ($r.stopped -and $snap.failed) 'Failure must stop run'
        Check ($snap.failure_message -ne $null) 'Primary error lost'
        Check (-not $snap.full_lifetime_peak_verified) 'Sampled memory falsely certified'
        Check ($snap.run_id -eq ('fixture-F'+('{0:D2}' -f $d)) -and $snap.attempt_id -eq ($snap.run_id+'-A') -and ($snap.cards -join ' ') -eq 'As Kh Qc Qd') 'Attempt identity lost'
        Check ($snap.current_slot_consumed -eq ($level -ge 0) -and $snap.launch_attempted -eq ($level -ge 0)) 'Consumption/launch status lost'
        if($level -ge 0){Check ($snap.consumed_record_persisted -and $snap.reserved_seconds -eq 115 -and $snap.slot_board_charge -eq 1712304 -and $null -ne $snap.launch_request_utc) 'Durable charge or launch timestamp lost'}
        else{Check ($null -eq $snap.launch_request_utc -and $null -eq $snap.exit_code -and $null -eq $snap.external_ms) 'Unavailable observations invented'}
        if($level -lt 1){Check ($null -eq $snap.pid -and -not $snap.process_created) 'Invented process'}
        if($level -lt 2){
            Check ($snap.sample_count -eq 0 -and $null -eq $snap.maximum_peak_bytes -and $null -eq $snap.first_sample_ms) 'Invented memory'
        }else{
            Check ($snap.sample_count -eq 2 -and $snap.first_sample_ms -eq 100 -and $snap.last_sample_ms -eq 200) 'Sample coverage lost'
            Check ($snap.last_working_bytes -eq 23456789 -and $snap.maximum_working_bytes -eq 23456789) 'Working set lost'
            Check ($snap.last_peak_bytes -eq 45678901 -and $snap.maximum_peak_bytes -eq 45678901) 'Peak observation lost'
        }
        if($level -ge 1){Check ($snap.pid -eq 424242 -and $snap.start_utc -eq '2000-01-01T00:00:00Z') 'Known process fields lost'}
        if($level -ge 3){
            Check ($snap.external_ms -eq 3210.25 -and $snap.external_final -and $snap.exit_code -eq 0) 'Measured exit timing lost'
            Check ($snap.end_utc -eq '2000-01-01T00:00:04Z' -and $snap.exit_observed_utc -eq '2000-01-01T00:00:04Z' -and $snap.external_basis -eq 'exit_observed') 'Exit timestamps or timing scope lost'
            Check ($snap.stdout_path -eq 'fixture://A.stdout' -and $snap.stderr_path -eq 'fixture://A.stderr' -and $snap.stderr_bytes -eq 0 -and $snap.stderr_text -eq '') 'Output identity or actual empty stderr lost'
            if($d -in @(6,7,8)){Check ($null -eq $snap.stdout_sha256) 'Unavailable edited-fixture digest invented'}
            else{Check ($snap.stdout_sha256 -eq 'a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01') 'Known capture digest lost'}
            Check ($snap.stderr_sha256 -eq 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855' -and $snap.stdout_bytes -eq [Text.Encoding]::UTF8.GetByteCount($snap.stdout_text)) 'Digest/length evidence lost'
            Check ($snap.stdout_retention -eq 'in_memory_fixture' -and $snap.stderr_retention -eq 'in_memory_fixture') 'Retention classification changed'
            if($d -eq 6){Check ($null -eq $snap.calculation_ms -and $null -eq $snap.reported_boards) 'Invalid JSON invented calculation evidence'}
            else{Check ($snap.calculation_ms -eq 2887.8493 -and $snap.reported_boards -eq 1712304) 'CLI evidence lost'}
            Check ($null -ne $snap.stdout_text) 'Raw capture lost'
        }
        if($d -eq 10){
            Check ($snap.failure_category -eq 'SyntheticFailure' -and $snap.cleanup.status -eq 'failed' -and $snap.secondary_errors.Count -gt 0) 'Cleanup concealed primary failure'
        }
        if($d -eq 4){Check ($snap.sampling_status -eq 'read_failed' -and $snap.observation_errors[0] -eq 'Synthetic read error after samples') 'Read failure coverage lost'}
        if($d -eq 5){Check ($snap.sampling_status -eq 'exit_race' -and $snap.observation_errors[0] -eq 'Synthetic exit before subsequent sample') 'Exit race coverage lost'}
        if($level -lt 2){Check ($snap.sampling_status -eq $(if($level -lt 0){'not_started'}else{'no_sample'})) 'No-sample classification changed'}
        if($d -eq 9){Check ($snap.helper_status -eq 'attempted' -and $snap.failure_category -eq 'ArithmeticHelperFailure' -and $snap.failure_stage -eq 'helper') 'Helper failure stage lost'}
        if($d -eq 11){Check ($snap.persistence.report_readback -and $snap.persistence.errors.Count -gt 0) 'Independent report destination not attempted'}
        if($d -eq 12){Check ($snap.failure_category -eq 'SyntheticFailure' -and $r.status -eq 'FAILED_STOPPED') 'Closure concealed primary failure'}
        if($d -ne 11 -and $d -ne 12){
            Check (Save-P24Snapshot $r $s 'failure.json') 'Failed record not persisted'
            $retained=Get-Content -Raw -LiteralPath (Join-Path $r.root 'failure.json')|ConvertFrom-Json
            Check ($retained.case -eq 'A' -and $retained.failed) 'Persisted failure not readable'
            foreach($name in @('run_id','attempt_id','case','current_slot_consumed','consumed_record_persisted','launch_attempted','process_created','launch_request_utc','consumed','reserved_seconds','slot_board_charge','external_final','external_basis','calculation_validated','full_lifetime_peak_verified','validation_stage','failure_category','failure_message','failure_stage','status','failed','reported_boards','validated_boards','completion_recorded','pid','external_ms','start_utc','end_utc','exit_observed_utc','exit_code','calculation_ms','sample_count','first_sample_ms','last_sample_ms','last_working_bytes','maximum_working_bytes','last_peak_bytes','maximum_peak_bytes','sampling_status','stdout_path','stderr_path','stdout_bytes','stderr_bytes','stdout_sha256','stderr_sha256','stdout_text','stderr_text','stdout_retention','stderr_retention','helper_status')){
                $want=$snap[$name];$actual=$retained.$name
                if($null -eq $want){Check ($null -eq $actual) "Unavailable $name changed after persistence"}
                else{Check ($actual -ceq $want) "Available $name lost after persistence"}
            }
            Check (($retained.cards -join ' ') -eq 'As Kh Qc Qd' -and ($retained.arguments -join ' ') -eq '--json As Kh Qc Qd') 'Persisted exact input changed'
            Check ($retained.cleanup.status -eq $snap.cleanup.status -and $retained.secondary_errors.Count -eq $snap.secondary_errors.Count -and $retained.observation_errors.Count -eq $snap.observation_errors.Count) 'Persisted coverage or secondary failure changed'
            if($d -eq 4 -or $d -eq 5){Check ($retained.observation_errors[0] -eq $snap.observation_errors[0]) 'Observation error detail lost'}
        }
    } $i
}
Case 'G01' {
    $pair=Synthetic;$r=$pair.run;$a=$pair.state
    Set-P24Observation $a 'sampled' @{process_created=$true;pid=424242}
    Add-P24MemorySample $a 100.0 12345678L 34567890L
    $b=New-P24Attempt $r 'B'
    Check ($null -eq $b.pid -and $b.sample_count -eq 0 -and $null -eq $b.external_ms) 'Prior attempt leaked'
    $copy=New-P24Snapshot $a;$copy.cards[0]='2c'
    Check ($a.cards[0] -eq 'As') 'Snapshot aliases original state'
} $null
Case 'G02' {
    $pair=Synthetic;$r=$pair.run;$s=$pair.state
    Use-P24Slot $r $s; Set-P24Failure $r $s 'Failed' 'Synthetic failure'
    Reject {Use-P24Slot $r $s} 'AdmissionStopped'
    Check ($r.consumed -eq 1 -and $r.reserved_seconds -eq 115 -and $s.slot_board_charge -eq 1712304) 'Failed slot refunded'
} $null
Case 'G03' {
    $pair=Synthetic;$r=$pair.run;$s=$pair.state
    Reject {Request-P24Launch $r $s} 'ConsumptionNotDurable'
    Use-P24Slot $r $s
    Set-P24Failure $r $s 'Failed' 'Synthetic failure'
    $b=New-P24Attempt $r 'B'
    Reject {Use-P24Slot $r $b} 'AdmissionStopped'
    Reject {Request-P24Launch $r $b} 'AdmissionStopped'
    Check (-not $b.launch_attempted -and $r.consumed -eq 1) 'Failure allowed another request'
} $null
Case 'G04' {
    $pair=Synthetic;$r=$pair.run;$s=$pair.state
    Observed $pair 3
    $null=Read-P24Result $raw 'A' 3210.25 $s
    Set-P24Observation $s 'validated' @{validated_boards=1712304L;helper_status='passed';calculation_validated=$true}
    Check (Save-P24Snapshot $r $s 'attempt.json') 'Success snapshot failed'
    Complete-P24Attempt $r $s
    Check ($r.completed -eq 1 -and $s.status -eq 'VALIDATED_PENDING_CLOSURE') 'Success did not use shared state'
    $original=[IO.File]::ReadAllBytes((Join-Path $r.root 'attempt.json'))
    Check (-not (Save-P24Snapshot $r $s 'attempt.json')) 'Immutable attempt overwritten'
    Check ([Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($original,[IO.File]::ReadAllBytes((Join-Path $r.root 'attempt.json')))) 'Original file changed'
    Check ($r.stopped -and $r.status -eq 'FAILED_STOPPED') 'Write failure allowed continuation'
    Reject {Write-P24FreshText $r.root '../escape.json' 'forbidden'} 'EvidencePath'
} $null
Case 'G05' {
    $r=New-P24Run 'fixture-accounting' $script:caseRoot
    foreach($id in @('A','B','C','D','E','F')){
        $s=New-P24Attempt $r $id
        Use-P24Slot $r $s
        # Simulated prior completion for admission-only fixture; no genuine work.
        $r.active_case=$null
    }
    Check ($r.consumed -eq 6 -and $r.reserved_seconds -eq 690) 'Cumulative charges incorrect'
    Reject {Use-P24Slot $r (New-P24Attempt $r 'A')} 'AdmissionLimit'
    Set-P24Failure $r $s 'SyntheticFailure' 'Sticky material failure'
    $r.completed=6
    Check (-not (Close-P24Run $r $s)) 'Material failure became success'
    Check ($r.status -eq 'FAILED_STOPPED') 'Failed final status changed'
} $null
Case 'H01' {
    foreach($path in @((Join-Path $PSScriptRoot 'pe6-4-p2-4-controller.psm1'),$PSCommandPath)){
        $tokens=$null;$errors=$null
        $ast=[Management.Automation.Language.Parser]::ParseFile($path,[ref]$tokens,[ref]$errors)
        Check ($errors.Count -eq 0) 'Fixture artifact syntax invalid'
        $bad=@($ast.FindAll({param($n)
            $n -is [Management.Automation.Language.CommandAst] -and
            $n.GetCommandName() -in @('Start-Process','Stop-Process','Invoke-Expression','Start-Job','Start-ThreadJob','Add-Type')
        },$true))
        Check ($bad.Count -eq 0) 'Fixture gained process/dynamic execution capability'
    }
    $tokens=$null;$errors=$null
    $entry=[Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot 'pe6-4-p2-4-pilot.ps1'),[ref]$tokens,[ref]$errors)
    Check ($errors.Count -eq 0 -and $entry.EndBlock.Statements[0].GetType().Name -eq 'ThrowStatementAst') 'Genuine entry is not unconditionally closed'
} $null
if($cases.Count -ne 65){throw "Expected65 fixed fixtures; found $($cases.Count)"}
if($Selection -ne 'Full'){throw 'RED already recorded; do not consume another selection'}
if($Invocation -notin @(3,4)){throw 'Only approved remaining invocations3/4 are supported'}
if($Invocation -eq 4){
    $prior=Get-Content -Raw -LiteralPath (Join-Path $root '03-result.json')|ConvertFrom-Json
    if($prior.failed -ne 0 -or $prior.started -ne 65){throw 'Final run requires successful GREEN'}
}
$prefix='{0:D2}' -f $Invocation
Write-P24FreshText $root ($prefix+'-reserved.json') (@{invocation=$Invocation;selected_cases=65;max_genuine=0;max_boards=0}|ConvertTo-Json -Compress)
$fixtureHash=(Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $repo 'tests/fixtures/pe6-4-p2-4/retained-a.json')).Hash.ToLowerInvariant()
if($fixtureHash -ne 'a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01'){throw 'Historical fixture bytes changed'}
$baseMs=101.8704+180.0173
$baseWrite=0L;$baseScalars=1L;$baseEvents=0L;$baseAssertions=2L
if($Invocation -eq 4){
    $baseMs+=$prior.elapsed_ms
    $baseWrite+=$prior.usage.write_bytes+(Get-Item -LiteralPath (Join-Path $root '03-result.json')).Length
    $baseScalars+=$prior.usage.scalar_calls;$baseEvents+=$prior.usage.state_updates;$baseAssertions+=$prior.assertions
}
$watch=[Diagnostics.Stopwatch]::StartNew()
$failed=0;$started=0
foreach($case in $cases){
    $script:caseId=$case.id
    $script:caseRoot=Join-Path $root ($prefix+'-'+$case.id)
    if(Test-Path -LiteralPath $script:caseRoot){throw 'Existing fixture directory; no retry'}
    $null=New-Item -ItemType Directory -Path $script:caseRoot
    Write-P24FreshText $root ($prefix+'-'+$case.id+'.started.json') ('{"case":"'+$case.id+'","reserved":true}')
    $started++;$before=Get-P24Usage;$beforeChecks=$script:checks
    try{
        & $case.body $case.data
        Write-Output ('PASS '+$case.id)
    }catch{
        $failed++;$message=$_.Exception.Message
        if($message.Length -gt 400){$message=$message.Substring(0,400)}
        Write-Output ('FAIL '+$case.id+': '+$message)
    }
    $after=Get-P24Usage
    if($after.scalar_calls-$before.scalar_calls -gt 32 -or $after.state_updates-$before.state_updates -gt 32 -or $script:checks-$beforeChecks -gt 256){throw "Per-case budget exceeded: $($case.id)"}
    if($watch.Elapsed.TotalSeconds -gt 15 -or $baseMs+$watch.Elapsed.TotalMilliseconds -gt 60000){throw 'Fixture duration budget exceeded'}
}
$watch.Stop()
$usage=Get-P24Usage
if($usage.write_bytes+$baseWrite -gt 4194304 -or $usage.scalar_calls+$baseScalars -gt 6304 -or $usage.state_updates+$baseEvents -gt 6304 -or $script:checks+$baseAssertions -gt 50432){throw 'Cumulative fixture budget exceeded'}
$result=[ordered]@{invocation=$Invocation;started=$started;passed=$started-$failed;failed=$failed;assertions=$script:checks;elapsed_ms=$watch.Elapsed.TotalMilliseconds;usage=$usage;usage_excludes_own_result_record=$true;fixture_hash_operations=1;fixture_hashed_bytes=512;genuine=0;boards=0;mappings=0;synthetic_processes=0}
Write-P24FreshText $root ($prefix+'-result.json') ($result|ConvertTo-Json -Depth 8)
Write-Output ('R1_RESULT '+($result|ConvertTo-Json -Compress -Depth 8))
if($failed -ne 0){exit 1}

