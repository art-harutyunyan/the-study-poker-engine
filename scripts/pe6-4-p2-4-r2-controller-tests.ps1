# R1 fixture-only regression suite. Never load the genuine pilot entry.
param([ValidateSet('Red','Full')][string]$Selection = 'Full',
      [ValidateRange(0,5)][int]$Invocation = 0)
$ErrorActionPreference = 'Stop'
Import-Module (Join-Path $PSScriptRoot 'pe6-4-p2-4-controller.psm1') -Force -DisableNameChecking
$repo = Split-Path $PSScriptRoot -Parent
$root = Join-Path $repo 'target/pe6-4-p2-4-r2/fixtures/r2-acb0917-20261210'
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
    $r = New-P24Run ('fixture-' + $script:caseId) $script:caseRoot 'R2LegacyFixture'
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
            $lostRun=New-P24Run 'fixture-all-destinations-lost' (Join-Path $r.root 'absent-all') 'R2LegacyFixture'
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
            $second=New-P24Run 'fixture-closure' $secondRoot 'R2LegacyFixture'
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
    $r=New-P24Run 'fixture-accounting' $script:caseRoot 'R2LegacyFixture'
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

# New integration cases are prefixed R2 to retain the accepted R1 case identities.
$helperRaw=[IO.File]::ReadAllText((Join-Path $repo 'tests/fixtures/pe6-4-p2-4/retained-helper-a.json'))
$known=@{wins=730541L;losses=975909L;ties=5854L;total=1712304L}
function Deny([scriptblock]$Body){$caught=$false;try{& $Body|Out-Null}catch{$caught=$true};Check $caught 'Expected fail-closed rejection'}
function Select-FixtureResults($Files) {
    return @($Files|Where-Object {$_.Name -cmatch '^[0-9]{2}-result\.json$'})
}
function R2Pair {
    $r=New-P24Run ('fixture-'+$script:caseId) $script:caseRoot 'R2Fixture'
    $s=New-P24Attempt $r 'A'
    return @{run=$r;state=$s}
}
function Ready($p) {
    Observed $p 3
    Set-P24Observation $p.state 'validated' @{start_utc='2000-01-01T00:00:00Z';end_utc='2000-01-01T00:00:04Z';validated_boards=1712304L;calculation_ms=2887.8493;calculation_validated=$true;helper_status='passed'}
    $report=Read-P24HelperResult $helperRaw $known 'A'
    Set-P24HelperObservation $p.state @{attempted=$true;process_created=$true;pid=424243;exit_code=0;elapsed_ms=31.0542;stdout_bytes=2518L;stderr_bytes=0L;report=$report;validated=$true;applications=48L;utilities=3L;executable='fixture://helper.exe';sha256=('a'*64);arguments=@('--case','A','730541','975909','5854','1712304');start_utc='2000-01-01T00:00:00Z';end_utc='2000-01-01T00:00:00.0310542Z';stdout_path='fixture://helper.stdout';stderr_path='fixture://helper.stderr';stdout_sha256=('b'*64);stderr_sha256=('c'*64);stdout_text=$helperRaw;stderr_text=''}
}
function PlanPair {
    $sha='a'*64;$head='b'*40
    $entries=@(@{path='src/lib.rs';bytes=1L;sha256=$sha})
    $plan=@{version=1;phase='Fixture';checkpoint=$head;build_checkpoint=$head;branch='feature/pe6-independent-verification';run_id='fixture-plan';run_root=(Join-Path $repo 'target/pe6-4-p2-4-r2/runs/fixture-plan');owner_authorization='fixture-only';caller_sha256=$sha;source_manifest=@{entries=$entries};source_manifest_sha256=$sha;cli_path=(Join-Path $repo 'target/release/equity-calculator.exe');helper_path=(Join-Path $repo 'target/release/examples/pe6_4_p2_4_validate.exe');cli_sha256=$sha;helper_sha256=$sha;limits=(Get-P24R2Limits);cases=@(Get-P24Cases)}
    $facts=@{checkpoint=$head;branch=$plan.branch;clean=$true;source_paths=@('src/lib.rs');manifest_sha256=$sha;plan_sha256=$sha;cli_sha256=$sha;helper_sha256=$sha;source_manifest=$plan.source_manifest;build_checkpoint=$head;build_input_sha256=$sha;build_binding_sha256=$sha;caller_sha256=$sha}
    $plan.build_input_sha256=$sha;$plan.build_binding_sha256=$sha
    return @{plan=$plan;facts=$facts;head=$head;sha=$sha}
}
function PlanCheck($p){Assert-P24R2Plan $p.plan $p.facts $p.head 'fixture-only' $p.sha -Fixture}
Case 'R2P01' {$p=PlanPair;PlanCheck $p;Check $true 'Valid fixture plan'} $null
Case 'R2P02' {$p=PlanPair;$p.facts.checkpoint='c'*40;Deny {PlanCheck $p};$p=PlanPair;$p.facts.build_checkpoint='d'*40;Deny {PlanCheck $p}} $null
Case 'R2P03' {$p=PlanPair;$p.facts.branch='main';Deny {PlanCheck $p};$p.facts.branch=$p.plan.branch;$p.facts.clean=$false;Deny {PlanCheck $p}} $null
Case 'R2P04' {$p=PlanPair;$p.facts.source_paths+=@('src/equity.rs');Deny {PlanCheck $p}} $null
Case 'R2P05' {$p=PlanPair;$p.facts.manifest_sha256='d'*64;Deny {PlanCheck $p}} $null
Case 'R2P06' {$p=PlanPair;$p.facts.cli_sha256='d'*64;Deny {PlanCheck $p}} $null
Case 'R2P07' {$p=PlanPair;$p.plan.owner_authorization='old';Deny {PlanCheck $p};$p.plan.owner_authorization='fixture-only';$p.facts.plan_sha256='d'*64;Deny {PlanCheck $p};$p=PlanPair;$p.facts.caller_sha256='d'*64;Deny {PlanCheck $p}} $null
Case 'R2P08' {$p=PlanPair;$p.plan.cases[0].id='B';Deny {PlanCheck $p};$p=PlanPair;$p.plan.limits.attempts=7;Deny {PlanCheck $p}} $null
Case 'R2P09' {$p=PlanPair;$p.plan.version='1';Deny {PlanCheck $p};$p=PlanPair;$p.plan.extra=$true;Deny {PlanCheck $p};Deny {Read-P24R2Json '{"x":1,"x":2}' @('x') 'plan' 1024}} $null
Case 'R2P10' {$p=PlanPair;Deny {Assert-P24R2Plan $p.plan $p.facts $p.head '' $p.sha};$p.plan.phase='GateC';Deny {PlanCheck $p}} $null
Case 'R2R01' {$p=R2Pair;Check ($p.run.profile -eq 'R2Fixture') 'R2 root rejected'} $null
Case 'R2R02' {Reserve-P24R2Root $script:caseRoot 'claim';Deny {Reserve-P24R2Root $script:caseRoot 'claim'};$path=Get-P24R2Path (Join-Path $repo 'target/pe6-4-p2-4-r2/runs') 'fixture.claim.json';Check ($path.EndsWith('fixture.claim.json')) 'Actual run-parent claim boundary'} $null
Case 'R2R03' {Deny {New-P24Run 'bad' (Join-Path $repo 'target/pe6-4-p2-4-r1/forbidden') 'R2Fixture'}} $null
Case 'R2R04' {Deny {Get-P24R2Path $script:caseRoot '../escape'};Deny {New-P24Run 'bad' (Join-Path $repo 'target/pe6-4-p2-4-r2/fixtures-evil/a') 'R2Fixture'}} $null
Case 'R2R05' {Deny {Get-P24R2Path $script:caseRoot 'C:/escape.json'};Deny {Assert-P24R2AncestorAttributes ([IO.FileAttributes]::ReparsePoint)}} $null
Case 'R2R06' {$p=R2Pair;Write-P24FreshText $p.run.root 'one.json' 'one';Deny {Write-P24FreshText $p.run.root 'one.json' 'two'};Check ([IO.File]::ReadAllText((Join-Path $p.run.root 'one.json')) -eq 'one') 'Overwrite'} $null
Case 'R2H01' {$v=Read-P24HelperResult $helperRaw $known 'A';Check ($v.canonical_wins -eq 975909 -and $v.utilities.Count -eq 3) 'Retained full helper report'} $null
Case 'R2H02' {$p=R2Pair;Ready $p;Set-P24Failure $p.run $p.state 'SyntheticHelperLaterFailure' 'synthetic';Check (Save-P24Snapshot $p.run $p.state 'helper-failure.json') 'Persistence';$v=Get-Content -Raw (Join-Path $p.run.root 'helper-failure.json')|ConvertFrom-Json;Check ($v.helper.report.wins -eq 730541 -and $v.helper.elapsed_ms -eq 31.0542 -and $v.pid -eq 424242) 'Lost helper or CLI evidence'} $null
Case 'R2H03' {Deny {Read-P24HelperResult ($helperRaw.Replace('"key":1672075','"key":"1672075"')) $known 'A'};Deny {Read-P24HelperResult ($helperRaw.Replace('"key":1672075','"key":1672075.0')) $known 'A'}} $null
Case 'R2H04' {Deny {Read-P24HelperResult ($helperRaw.Replace('"sb_numerator":-122684000','"sb_numerator":"-122684000"')) $known 'A'}} $null
Case 'R2H05' {Deny {Read-P24HelperResult ($helperRaw.Replace('"valid":true','"valid":true,"valid":true')) $known 'A'};Deny {Read-P24HelperResult ($helperRaw.Replace('"valid":true','"extra":true')) $known 'A'}} $null
Case 'R2H06' {Deny {Read-P24HelperResult ($helperRaw.Replace('[40, 41, 46, 51]','[40, 41, 46, 50]')) $known 'A'}} $null
Case 'R2H07' {foreach($pair in @(@('"orientation":"Exchanged"','"orientation":"Preserved"'),@('"orbit":24','"orbit":12'),@('"self_reversing":false','"self_reversing":true'))){Deny {Read-P24HelperResult ($helperRaw.Replace($pair[0],$pair[1])) $known 'A'}}} $null
Case 'R2H08' {Deny {Read-P24HelperResult ($helperRaw.Replace('"sb_equity_numerator":1466936','"sb_equity_numerator":1466937')) $known 'A'}} $null
Case 'R2H09' {Deny {Read-P24HelperResult ($helperRaw.Replace('"reduced_denominator":107019','"reduced_denominator":107020')) $known 'A'};Deny {Read-P24HelperResult ($helperRaw.Replace('"stack":1500','"stack":1501')) $known 'A'}} $null
Case 'R2H10' {Assert-P24Near 1.0 (1.0+1e-15) (32*2.2204460492503131e-16) 'utility boundary';Deny {Read-P24HelperResult ($helperRaw.Replace('"sb_chips":-71.64849232379296','"sb_chips":-71.6484923')) $known 'A'}} $null
Case 'R2H11' {$p=R2Pair;Ready $p;Set-P24HelperObservation $p.state @{elapsed_ms=2000.1};Deny {Assert-P24R2HelperObservation $p.state.helper};Set-P24HelperObservation $p.state @{elapsed_ms=1.0;stdout_bytes=8193L};Deny {Assert-P24R2HelperObservation $p.state.helper};Set-P24HelperObservation $p.state @{stdout_bytes=2518L;start_utc=$null};Deny {Assert-P24R2HelperObservation $p.state.helper}} $null
Case 'R2H12' {$p=R2Pair;Ready $p;Set-P24HelperObservation $p.state @{applications=49L};Deny {Assert-P24R2HelperObservation $p.state.helper};Set-P24R2HelperFailure $p.run $p.state 'Synthetic helper failure';Set-P24Cleanup $p.run $p.state 'failed' 'Synthetic cleanup failure';Check ($p.state.failure_category -eq 'HelperFailure') 'Cleanup replaced primary helper failure';Check ((New-P24Snapshot $p.state).helper.applications -eq 49) 'Counter disappeared'} $null
Case 'R2O01' {$p=R2Pair;Ready $p;$p.state.start_utc=$null;Deny {Assert-P24R2Observed $p.state};$p.state.start_utc='2000-01-01T00:00:00Z';$p.state.end_utc=$null;Deny {Assert-P24R2Observed $p.state}} $null
Case 'R2O02' {$p=R2Pair;Ready $p;Assert-P24R2Observed $p.state;Check $true 'Required observations'} $null
Case 'R2O03' {$p=R2Pair;Ready $p;$p.state.sampling_status='exit_race';$p.state.observation_errors=@('Synthetic final race');Assert-P24R2Observed $p.state;Check ($p.state.sample_count -eq 2) 'Prior samples lost'} $null
Case 'R2O04' {$p=R2Pair;Ready $p;$p.state.sampling_status='read_failed';Deny {Assert-P24R2Observed $p.state}} $null
Case 'R2O05' {$p=R2Pair;Ready $p;$p.state.exit_code=$null;Deny {Assert-P24R2Observed $p.state}} $null
Case 'R2O06' {$p=R2Pair;Ready $p;$p.state.external_ms=[double]::NaN;Deny {Assert-P24R2Observed $p.state};$p.state.external_ms=3210.25;$p.state.external_basis='last_observation';Deny {Assert-P24R2Observed $p.state}} $null
Case 'R2O07' {$p=R2Pair;Use-P24Slot $p.run $p.state;Check (Save-P24Consumption $p.run $p.state) 'Consume';Request-P24Launch $p.run $p.state;Set-P24Failure $p.run $p.state 'SyntheticLaunchFailure' 'No process created';Check ($p.run.consumed -eq 1 -and -not $p.state.process_created) 'Launch failure accounting';Deny {Complete-P24Attempt $p.run $p.state}} $null
Case 'R2O08' {$p=R2Pair;Ready $p;Set-P24Failure $p.run $p.state 'Original' 'synthetic';Set-P24Cleanup $p.run $p.state 'failed' 'synthetic cleanup';Check ($p.state.failure_category -eq 'Original' -and $p.state.secondary_errors.Count -eq 1) 'Original failure overwritten'} $null
function Six {
    $p=R2Pair;$r=$p.run
    # Synthetic closure assembly only; these are not six executions/mappings.
    $r.records=@(Get-P24Cases|ForEach-Object {@{case=$_.id;status='VALIDATED_PENDING_CLOSURE';key=$_.key;wins=1;losses=1;ties=1712302;total=1712304}})
    $r.consumed=6;$r.completed=6;$r.reserved_seconds=690;$r.active_case=$null
    return $p
}
Case 'R2C01' {$p=Six;$v=New-P24SummaryCandidate $p.run $p.state;Assert-P24R2Summary $v;Check ($v.attempts.Count -eq 6 -and $v.canonical_count -eq 4) 'Six/four summary'} $null
Case 'R2C02' {$p=Six;$p.run.records=$p.run.records[0..4];Deny {Assert-P24R2Summary (New-P24SummaryCandidate $p.run $p.state)}} $null
Case 'R2C03' {$p=Six;$p.run.records[0].status='FAILED_STOPPED';Deny {Assert-P24R2Summary (New-P24SummaryCandidate $p.run $p.state)}} $null
Case 'R2C04' {$p=Six;$p.run.records[3].key=1672075;Deny {Assert-P24R2Summary (New-P24SummaryCandidate $p.run $p.state)}} $null
Case 'R2C05' {$p=R2Pair;Ready $p;Check (Save-P24R2Result $p.run $p.state 'result.json') 'Candidate persistence';$v=Get-Content -Raw (Join-Path $p.run.root 'result.json')|ConvertFrom-Json;Check ($v.status -eq 'VALIDATED_PENDING_CLOSURE') 'Wrong durable status';Complete-P24Attempt $p.run $p.state;Check ($p.run.completed -eq 1) 'Publication'} $null
Case 'R2C06' {$p=Six;Write-P24FreshText $p.run.root 'summary.pending.json' 'collision';Check (-not (Close-P24R2Run $p.run $p.state 100.0)) 'Closure collision succeeded';Check $p.run.stopped 'Not sticky'} $null
Case 'R2C07' {$p=Six;Check (Close-P24R2Run $p.run $p.state 100.0) 'Closure candidate';Set-P24Failure $p.run $p.state 'LateFailure' 'synthetic';Save-P24R2Failure $p.run $p.state;Check (Test-Path (Join-Path $p.run.root 'failure-override.json')) 'No late failure override'} $null
Case 'R2C08' {$p=Six;$summary=New-P24SummaryCandidate $p.run $p.state;$terminal=@{status='SUCCESS_PENDING_CALLER';summary_sha256='a'*64;run_id=$p.run.id};$identity=@{summary_sha256='a'*64;terminal_sha256='b'*64;run_id=$p.run.id};Deny {Assert-P24R2Terminal $summary $terminal $null 100.0 $false $identity};$caller=@{status='SUCCESS';terminal_sha256='b'*64;script_returned=$true;run_id=$p.run.id};Assert-P24R2Terminal $summary $terminal $caller 100.0 $false $identity;Deny {Assert-P24R2Terminal $summary $terminal $caller 721000.0 $false $identity};Deny {Assert-P24R2Terminal $summary $terminal $caller 100.0 $true $identity};$identity.terminal_sha256='c'*64;Deny {Assert-P24R2Terminal $summary $terminal $caller 100.0 $false $identity}} $null
Case 'R2B01' {Assert-P24R2Time 0.0 0.0;Deny {Assert-P24R2Time 592000.0 0.0};Deny {Assert-P24R2Time 1.0 18001.0}} $null
Case 'R2B02' {Deny {Assert-P24R2Budget @{scalar_calls=43777;state_updates=0;write_bytes=0} 'Fixture'};Deny {Assert-P24R2Budget @{scalar_calls=0;state_updates=24001;write_bytes=0} 'Pilot'};$selected=@(Select-FixtureResults @([pscustomobject]@{Name='03-result.json'},[pscustomobject]@{Name='readiness-result.json'}));Check ($selected.Count -eq 1 -and $selected[0].Name -ceq '03-result.json') 'Readiness record polluted fixture ledger'} $null
Case 'R2B03' {$p=R2Pair;Use-P24Slot $p.run $p.state;Set-P24Failure $p.run $p.state 'Synthetic' 'No refund';Deny {Use-P24Slot $p.run $p.state};Check ($p.run.consumed -eq 1 -and $p.run.reserved_seconds -eq 115) 'Refund';$legacy=New-P24Run 'legacy' $script:caseRoot 'R2LegacyFixture';$s=New-P24Attempt $legacy 'A';Deny {Use-P24Slot $p.run $s}} $null

if($cases.Count -ne 112){throw ('Expected112 cases, found '+$cases.Count)}
if($Selection -ne 'Full' -or $Invocation -notin @(2,3,4,5)){throw 'RED consumed; only remaining full invocations allowed'}
$prefix='{0:D2}' -f $Invocation
$prior=@((Select-FixtureResults @(Get-ChildItem -LiteralPath $root -File))|ForEach-Object {Get-Content -Raw -LiteralPath $_.FullName|ConvertFrom-Json})
if($prior.Count -ne $Invocation-1){throw 'Invocation ledger gap'}
$baseCases=0;$baseScalar=0L;$baseEvents=0L;$baseChecks=0L;$baseMs=0.0;$baseWrites=0L
foreach($v in $prior){$baseCases+=$v.started;$baseScalar+=$v.usage.scalar_calls;$baseEvents+=$v.usage.state_updates;$baseChecks+=$v.assertions;$baseMs+=$v.elapsed_ms;$baseWrites+=$v.usage.write_bytes}
Write-P24FreshText $root ($prefix+'-reserved.json') (@{selection='Full';cases=112;genuine=0}|ConvertTo-Json -Compress)
$watch=[Diagnostics.Stopwatch]::StartNew();$failed=0;$started=0
foreach($case in $cases){
    $script:caseId=$case.id;$script:caseRoot=Join-Path $root ($prefix+'-'+$case.id)
    if(Test-Path -LiteralPath $script:caseRoot){throw 'No retry of existing fixture identity'}
    $null=New-Item -ItemType Directory -Path $script:caseRoot
    Write-P24FreshText $root ($prefix+'-'+$case.id+'.started.json') ('{"case":"'+$case.id+'","synthetic":true}')
    $started++;$before=Get-P24Usage;$beforeChecks=$script:checks
    try{& $case.body $case.data;Write-Output ('PASS '+$case.id)}catch{$failed++;$message=$_.Exception.Message;if($message.Length -gt 400){$message=$message.Substring(0,400)};Write-Output ('FAIL '+$case.id+': '+$message)}
    $after=Get-P24Usage
    if($after.scalar_calls-$before.scalar_calls -gt 128 -or $after.state_updates-$before.state_updates -gt 64 -or $script:checks-$beforeChecks -gt 512){throw ('Per-case budget: '+$case.id)}
    if($watch.Elapsed.TotalSeconds -gt 20 -or $baseMs+$watch.Elapsed.TotalMilliseconds -gt 80000){throw 'Fixture observed duration budget'}
}
$watch.Stop();$usage=Get-P24Usage
Assert-P24R2Budget @{scalar_calls=$usage.scalar_calls+$baseScalar;state_updates=$usage.state_updates+$baseEvents;write_bytes=$usage.write_bytes+$baseWrites} 'Fixture'
if($baseCases+$started -gt 342 -or $baseChecks+$script:checks -gt 175104){throw 'Cumulative case/assertion budget'}
$record=[ordered]@{invocation=$Invocation;selection='Full';started=$started;passed=$started-$failed;failed=$failed;assertions=$script:checks;usage=$usage;hash_usage=(Get-P24R2HashUsage);elapsed_ms=$watch.Elapsed.TotalMilliseconds;genuine=0;boards=0;mappings=0;synthetic_processes=0}
Write-P24FreshText $root ($prefix+'-result.json') ($record|ConvertTo-Json -Depth 8)
Write-Output ('R2_RESULT '+($record|ConvertTo-Json -Depth 8 -Compress))
if($failed -ne 0){exit 1}
