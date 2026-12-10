# Narrow PE6.4-P2.4 controller functions. No executable/process capability.
$script:usage = @{scalar_calls=0L; state_updates=0L; write_bytes=0L}
function Get-P24Usage { return $script:usage.Clone() }
function Add-P24Update { $script:usage.state_updates++ }
function Convert-P24Number($Value, [string]$Role, [string]$Context) {
    $script:usage.scalar_calls++
    $typeOk=$Value -is [double] -or $Value -is [decimal] -or $Value -is [int] -or $Value -is [long]
    $category=$null
    if($null -eq $Value){$category='MissingValue'}
    elseif(-not $typeOk){$category='UnsupportedNumericType'}
    elseif($Value -is [double] -and ([double]::IsNaN($Value) -or [double]::IsInfinity($Value))){$category='NonFiniteValue'}
    elseif($Value -gt 9007199254740992L -or $Value -lt -9007199254740992L){$category='UnsafeNumericConversion'}
    if($category){if($Role -eq 'tolerance'){$category='InvalidTolerance'};throw ($category+': '+$Context+' ('+$Role+')')}
    $converted=[double]$Value
    if([double]::IsNaN($converted) -or [double]::IsInfinity($converted)){
        if($Role -eq 'tolerance'){throw "InvalidTolerance: $Context"}
        throw "UnsafeNumericConversion: $Context ($Role)"
    }
    if($Role -eq 'tolerance' -and $converted -lt 0){throw "InvalidTolerance: $Context"}
    return $converted
}
function Assert-P24Near($Actual, $Expected, $Tolerance, [string]$Context) {
    $a=Convert-P24Number $Actual 'actual' $Context
    $e=Convert-P24Number $Expected 'expected' $Context
    $t=Convert-P24Number $Tolerance 'tolerance' $Context
    $difference=[Math]::Abs($a-$e)
    if([double]::IsInfinity($difference) -or [double]::IsNaN($difference)){throw "UnsafeNumericConversion: $Context (difference)"}
    if($difference -gt $t){throw "NumericMismatch: $Context actual=$a expected=$e tolerance=$t"}
}
function Get-P24Count($Value, [string]$Context) {
    $script:usage.scalar_calls++
    if(($Value -isnot [int] -and $Value -isnot [long]) -or $Value -lt 0 -or $Value -gt 1712304){throw "InvalidCount: $Context"}
    return [long]$Value
}
function Get-P24Cases {
    return @(
        @{id='A';cards=@('As','Kh','Qc','Qd');key=1672075;orientation='Exchanged'},
        @{id='B';cards=@('Ac','Kd','Qh','Qs');key=1672075;orientation='Exchanged'},
        @{id='C';cards=@('Qc','Qd','As','Kh');key=1672075;orientation='Preserved'},
        @{id='D';cards=@('As','Ah','Kc','Kd');key=1722473;orientation='Exchanged'},
        @{id='E';cards=@('As','Ks','Qh','Jh');key=1604442;orientation='Exchanged'},
        @{id='F';cards=@('As','Kh','Ah','Ks');key=1727759;orientation='Preserved'}
    )
}
function Assert-P24Fields($Object, [string[]]$Names, [string]$Context) {
    if($null -eq $Object -or $Object -isnot [pscustomobject]){throw "JsonSchema: $Context object"}
    $actual=@($Object.PSObject.Properties.Name)
    if($actual.Count -ne $Names.Count){throw "JsonSchema: $Context fields"}
    foreach($name in $Names){if($actual -cnotcontains $name){throw "JsonSchema: $Context missing $name"}}
}
function Read-P24Result([string]$Raw, [string]$Case, $ExternalMs, $ObservationState=$null) {
    if($ExternalMs -isnot [double] -or [double]::IsNaN($ExternalMs) -or [double]::IsInfinity($ExternalMs) -or $ExternalMs -le 0 -or $ExternalMs -gt 120000){throw "DurationMismatch: $Case external observation"}
    if($Raw.Length -gt 8192){throw 'JsonSchema: bounded capture exceeded'}
    try{$json=$Raw|ConvertFrom-Json -ErrorAction Stop}catch{throw "JsonParseFailure: $Case $($_.Exception.Message)"}
    $root=@('method','player1','player2','total_boards','calculation_ms')
    $player=@('cards','wins','losses','ties','win_percent','loss_percent','tie_percent','equity_percent')
    Assert-P24Fields $json $root $Case
    Assert-P24Fields $json.player1 $player ($Case+'.player1')
    Assert-P24Fields $json.player2 $player ($Case+'.player2')
    $keys=@([regex]::Matches($Raw,'"([a-z_0-9]+)"\s*:')|ForEach-Object{$_.Groups[1].Value})
    if($keys.Count -ne 21){throw "JsonSchema: $Case raw key count"}
    foreach($key in $root){if(@($keys|Where-Object{$_ -ceq $key}).Count -ne 1){throw "JsonSchema: $Case duplicate root key"}}
    foreach($key in $player){if(@($keys|Where-Object{$_ -ceq $key}).Count -ne 2){throw "JsonSchema: $Case duplicate player key"}}
    $spec=@(Get-P24Cases|Where-Object{$_.id -ceq $Case})
    if($spec.Count -ne 1 -or $json.method -cne 'exact_preflop_heads_up_enumeration'){throw "JsonSchema: $Case method/case"}
    if($json.player1.cards -isnot [array] -or $json.player2.cards -isnot [array] -or $json.player1.cards.Count -ne 2 -or $json.player2.cards.Count -ne 2){throw "JsonSchema: $Case cards"}
    $cards=@($json.player1.cards)+@($json.player2.cards)
    for($i=0;$i -lt 4;$i++){if($cards[$i] -isnot [string] -or $cards[$i] -cne $spec[0].cards[$i]){throw "JsonSchema: $Case card identity"}}
    $w=Get-P24Count $json.player1.wins "$Case.player1.wins"
    $l=Get-P24Count $json.player1.losses "$Case.player1.losses"
    $t=Get-P24Count $json.player1.ties "$Case.player1.ties"
    $n=Get-P24Count $json.total_boards "$Case.total_boards"
    $opw=Get-P24Count $json.player2.wins "$Case.player2.wins"
    $opl=Get-P24Count $json.player2.losses "$Case.player2.losses"
    $opt=Get-P24Count $json.player2.ties "$Case.player2.ties"
    if($n -ne 1712304 -or $w+$l+$t -ne $n -or $opw -ne $l -or $opl -ne $w -or $opt -ne $t){throw "CountConservation: $Case"}
    $ms=Convert-P24Number $json.calculation_ms 'actual' "$Case.calculation_ms"
    if($ms -le 0 -or $ms -gt 115000 -or [double]::IsNaN($ExternalMs) -or [double]::IsInfinity($ExternalMs) -or $ExternalMs -le 0 -or $ExternalMs -gt 120000 -or $ms -gt $ExternalMs+1){throw "DurationMismatch: $Case"}
    if($null -ne $ObservationState){Set-P24Observation $ObservationState 'validating_percentages' @{calculation_ms=$ms;calculation_validated=$true;reported_boards=$n}}
    foreach($side in @(@{name='player1';w=$w;l=$l},@{name='player2';w=$l;l=$w})){
        $p=$json.($side.name)
        Assert-P24Near $p.win_percent (100.0*$side.w/$n) 1e-12 "$Case.$($side.name).win_percent"
        Assert-P24Near $p.loss_percent (100.0*$side.l/$n) 1e-12 "$Case.$($side.name).loss_percent"
        Assert-P24Near $p.tie_percent (100.0*$t/$n) 1e-12 "$Case.$($side.name).tie_percent"
        Assert-P24Near $p.equity_percent (100.0*(2*$side.w+$t)/(2*$n)) 1e-12 "$Case.$($side.name).equity_percent"
    }
    return @{wins=$w;losses=$l;ties=$t;total=$n;calculation_ms=$ms;percentage_fields_validated=8}
}
function New-P24Run([string]$RunId, [string]$Root, [ValidateSet('R1','R2LegacyFixture','R2Fixture','R2')][string]$Profile='R1') {
    if($RunId -notmatch '^[A-Za-z0-9-]+$'){throw 'RunIdentity'}
    $full=[IO.Path]::GetFullPath($Root)
    $suffix=if($Profile -eq 'R1'){'target/pe6-4-p2-4-r1'}elseif($Profile -eq 'R2'){'target/pe6-4-p2-4-r2/runs'}else{'target/pe6-4-p2-4-r2/fixtures'}
    $allowed=[IO.Path]::GetFullPath((Join-Path (Split-Path $PSScriptRoot -Parent) $suffix))+[IO.Path]::DirectorySeparatorChar
    if(-not $full.StartsWith($allowed,[StringComparison]::OrdinalIgnoreCase)){throw 'EvidencePath: R1 root required'}
    Assert-P24R2Ancestors $full
    return @{id=$RunId;root=$full;profile=$Profile;status='READY';stopped=$false;consumed=0;reserved_seconds=0;next_index=0;active_case=$null;completed=0;records=@();attempts=@()}
}
function New-P24Attempt($Run, [string]$Case) {
    $spec=@(Get-P24Cases|Where-Object{$_.id -ceq $Case})
    if($spec.Count -ne 1){throw 'CaseIdentity'}
    $state=[ordered]@{
        run_id=$Run.id; attempt_id=($Run.id+'-'+$Case); case=$Case; cards=@($spec[0].cards)
        executable=$null; arguments=@('--json')+@($spec[0].cards)
        source_manifest_sha256=$null; cli_sha256=$null; helper_sha256=$null
        current_slot_consumed=$false; consumed_record_persisted=$false; consumed=0; reserved_seconds=0
        launch_attempted=$false; process_created=$false; pid=$null; launch_request_utc=$null
        start_utc=$null; end_utc=$null; exit_observed_utc=$null; exit_code=$null
        external_ms=$null; external_final=$false; external_basis='unavailable'
        calculation_ms=$null; calculation_validated=$false
        sample_count=0; first_sample_ms=$null; last_sample_ms=$null
        last_working_bytes=$null; maximum_working_bytes=$null; last_peak_bytes=$null; maximum_peak_bytes=$null
        sampling_status='not_started'; observation_errors=@(); full_lifetime_peak_verified=$false
        stdout_path=$null; stderr_path=$null; stdout_bytes=$null; stderr_bytes=$null
        stdout_sha256=$null; stderr_sha256=$null; stdout_text=$null; stderr_text=$null
        stdout_retention='unavailable'; stderr_retention='unavailable'
        validation_stage='created'; helper_status='unavailable'; status='PENDING'; failed=$false
        failure_category=$null; failure_message=$null; failure_stage=$null; secondary_errors=@(); errors_truncated=$false
        cleanup=@{status='not_attempted';error=$null;exit_confirmed=$null}
        slot_board_charge=0; reported_boards=$null; validated_boards=$null; completion_recorded=$false
        persistence=@{attempted=$false;file_readback=$false;report_readback=$false;errors=@()}
    }
    if($Run.profile -in @('R2','R2Fixture')){
        $state.Add('profile',$Run.profile)
        $state.Add('helper',(New-P24HelperObservation))
        $Run.attempts+=@($state)
    }
    return $state
}
function Use-P24Slot($Run, $State) {
    Add-P24Update
    if($Run.stopped){throw 'AdmissionStopped'}
    if($Run.consumed -ge 6 -or $Run.reserved_seconds+115 -gt 690){throw 'AdmissionLimit'}
    $cases=@(Get-P24Cases)
    if($State.current_slot_consumed -or $null -ne $Run.active_case -or $State.run_id -cne $Run.id -or $State.case -cne $cases[$Run.next_index].id -or ($Run.profile -in @('R2','R2Fixture') -and $State.profile -cne $Run.profile)){throw 'AdmissionOrder'}
    $Run.consumed++;$Run.reserved_seconds+=115;$Run.next_index++;$Run.active_case=$State.case
    $State.current_slot_consumed=$true;$State.consumed=$Run.consumed;$State.reserved_seconds=$Run.reserved_seconds
    $State.slot_board_charge=1712304;$State.validation_stage='consumed_before_launch'
}
function Request-P24Launch($Run, $State) {
    Add-P24Update
    if($Run.stopped){throw 'AdmissionStopped'}
    if(-not $State.current_slot_consumed -or -not $State.consumed_record_persisted){throw 'ConsumptionNotDurable'}
    if($State.launch_attempted -or $Run.active_case -cne $State.case){throw 'DuplicateLaunch'}
    $State.launch_attempted=$true;$State.launch_request_utc=[DateTime]::UtcNow.ToString('o')
    $State.sampling_status='no_sample'
    $State.validation_stage='launch_requested'
}
function Set-P24Observation($State, [string]$Stage, [hashtable]$Values) {
    Add-P24Update
    $allowed=@('process_created','pid','start_utc','end_utc','exit_observed_utc','exit_code',
        'external_ms','external_final','external_basis','calculation_ms','calculation_validated',
        'sampling_status','observation_errors','stdout_path','stderr_path','stdout_bytes','stderr_bytes',
        'stdout_sha256','stderr_sha256','stdout_text','stderr_text','stdout_retention','stderr_retention',
        'reported_boards','validated_boards','helper_status','executable','source_manifest_sha256','cli_sha256','helper_sha256')
    foreach($key in $Values.Keys){if($allowed -cnotcontains $key){throw "ObservationField: $key"}}
    foreach($key in $Values.Keys){$State[$key]=$Values[$key]}
    $State.validation_stage=$Stage
}
function Add-P24MemorySample($State, [double]$ElapsedMs, [long]$Working, [long]$Peak) {
    Add-P24Update
    if([double]::IsNaN($ElapsedMs) -or [double]::IsInfinity($ElapsedMs) -or $ElapsedMs -lt 0 -or $Working -le 0 -or $Peak -le 0 -or ($null -ne $State.last_sample_ms -and $ElapsedMs -lt $State.last_sample_ms)){throw 'MemoryObservationInvalid'}
    if($State.sample_count -eq 0){$State.first_sample_ms=$ElapsedMs;$State.maximum_working_bytes=$Working;$State.maximum_peak_bytes=$Peak}
    $State.sample_count++;$State.last_sample_ms=$ElapsedMs;$State.last_working_bytes=$Working;$State.last_peak_bytes=$Peak
    $State.maximum_working_bytes=[Math]::Max([long]$State.maximum_working_bytes,$Working)
    $State.maximum_peak_bytes=[Math]::Max([long]$State.maximum_peak_bytes,$Peak);$State.sampling_status='sampled'
    if($Working -gt 268435456 -or $Peak -gt 268435456){throw 'MemoryThreshold'}
}
function Add-P24Secondary($State, [string]$Category, [string]$Message) {
    if($Message.Length -gt 1200){$Message=$Message.Substring(0,1200)}
    if($State.secondary_errors.Count -lt 16){$State.secondary_errors+=@(@{category=$Category;message=$Message})}
    else{$State.errors_truncated=$true}
}
function Set-P24Failure($Run, $State, [string]$Category, [string]$Message) {
    Add-P24Update
    if($Message.Length -gt 1200){$Message=$Message.Substring(0,1200)}
    if(-not $State.failed){$State.failure_category=$Category;$State.failure_message=$Message;$State.failure_stage=$State.validation_stage}
    else{Add-P24Secondary $State $Category $Message}
    $State.failed=$true;$State.status='FAILED_STOPPED';$Run.stopped=$true;$Run.status='FAILED_STOPPED'
}
function Set-P24Cleanup($Run, $State, [ValidateSet('not_needed','not_attempted','requested','confirmed','unconfirmed','failed')][string]$Status, [string]$Message='') {
    Add-P24Update
    $State.cleanup=@{status=$Status;error=$(if($Message){$Message}else{$null});exit_confirmed=$(if($Status -eq 'confirmed'){$true}elseif($Status -in @('unconfirmed','failed')){$false}else{$null})}
    if($Status -in @('failed','unconfirmed')){Set-P24Failure $Run $State 'CleanupFailure' $Message}
}
function Copy-P24Value($Value) {
    if($Value -is [Collections.IDictionary]){
        $copy=[ordered]@{};foreach($key in $Value.Keys){$copy[$key]=Copy-P24Value $Value[$key]};return $copy
    }
    if($Value -is [array]){
        $copy=New-Object 'System.Collections.Generic.List[object]'
        foreach($item in $Value){$copy.Add((Copy-P24Value $item))}
        return ,($copy.ToArray())
    }
    if($Value -is [pscustomobject] -and $Value.GetType().FullName -eq 'System.Management.Automation.PSCustomObject'){
        $copy=[ordered]@{};foreach($property in $Value.PSObject.Properties){$copy[$property.Name]=Copy-P24Value $property.Value};return $copy
    }
    return $Value
}
function New-P24Snapshot($State) { return (Copy-P24Value $State) }
function New-P24ResultCandidate($State) {
    $candidate=New-P24Snapshot $State
    if($State.profile -in @('R2','R2Fixture')){
        Assert-P24R2Observed $State
        Assert-P24R2HelperObservation $State.helper
        if($State.failed -or $State.validation_stage -cne 'validated' -or $State.validated_boards -ne 1712304){throw 'IncompleteR2Candidate'}
        $candidate.status='VALIDATED_PENDING_CLOSURE'
    }
    return $candidate
}
function New-P24SummaryCandidate($Run,$State) {
    if($Run.profile -in @('R2','R2Fixture')){
        $attempts=@($Run.records|ForEach-Object {New-P24Snapshot $_})
        if($Run.stopped){$attempts=@($Run.attempts|ForEach-Object {New-P24Snapshot $_})}
        return @{version=2;profile=$Run.profile;run_id=$Run.id;status=$(if($Run.stopped){'FAILED_STOPPED'}else{'CLOSURE_PENDING'});consumed=$Run.consumed;completed=$Run.completed;reserved_seconds=$Run.reserved_seconds;canonical_count=@($attempts|ForEach-Object {$_.key}|Sort-Object -Unique).Count;attempts=$attempts;evidence_manifest=$Run.evidence_manifest}
    }
    return @{status=$(if($Run.stopped){'FAILED_STOPPED'}else{'CLOSURE_PENDING'});consumed=$Run.consumed;completed=$Run.completed;last_attempt=(New-P24Snapshot $State)}
}
function Read-P24HelperResult([string]$Raw,$Result,[string]$Case) {
    $fields=@('case','canonical_tuple','key','orientation','orbit','self_reversing','classification','valid','wins','losses','ties','total','canonical_wins','canonical_losses','canonical_ties','sb_equity_numerator','bb_equity_numerator','equity_denominator','utilities','applications','visits','address_checks')
    $v=Read-P24R2Json $Raw $fields 'helper' 8192
    $caseSpec=@(Get-P24Cases|Where-Object {$_.id -ceq $Case})[0]
    $w=$Result.wins;$l=$Result.losses;$t=$Result.ties;$n=$Result.total
    $cw=if($caseSpec.orientation -eq 'Exchanged'){$l}else{$w}
    $struct=Get-P24R2Structure $Case
    foreach($name in @('key','orbit','applications','visits','address_checks','wins','losses','ties','total','canonical_wins','canonical_losses','canonical_ties','sb_equity_numerator','bb_equity_numerator','equity_denominator')){$null=Get-P24R2Integer $v.$name 0 3424608 ('helper.'+$name)}
    if($v.self_reversing -isnot [bool] -or $v.self_reversing -ne $struct.self_reversing -or $v.orbit -ne $struct.orbit -or $v.canonical_tuple -isnot [array] -or $v.canonical_tuple.Count -ne 4){throw 'ArithmeticHelperStructure'}
    for($i=0;$i -lt 4;$i++){if((Get-P24R2Integer $v.canonical_tuple[$i] 0 51 'tuple') -ne $struct.tuple[$i]){throw 'ArithmeticHelperTuple'}}
    foreach($name in @('case','orientation','classification')){if($v.$name -isnot [string]){throw 'ArithmeticHelperString'}}
    if($v.utilities -isnot [array]){throw 'ArithmeticHelperUtilities'}
    if($v.valid -isnot [bool] -or -not $v.valid -or $v.classification -cne 'supplied_counts_arithmetic_only' -or $v.case -cne $Case -or $v.key -ne $caseSpec.key -or $v.orientation -cne $caseSpec.orientation -or $v.applications -ne 48 -or $v.visits -ne 0 -or $v.address_checks -ne 0 -or $v.wins -ne $w -or $v.losses -ne $l -or $v.ties -ne $t -or $v.total -ne $n -or $v.canonical_wins -ne $cw -or $v.canonical_losses -ne $n-$cw-$t -or $v.canonical_ties -ne $t -or $v.sb_equity_numerator -ne 2*$w+$t -or $v.bb_equity_numerator -ne 2*$l+$t -or $v.equity_denominator -ne 2*$n -or @($v.utilities).Count -ne 3){throw 'ArithmeticHelperAssociation'}
    for($i=0;$i -lt 3;$i++){
        $stack=@(500,1000,1500)[$i];$u=$v.utilities[$i];$numerator=[long]$stack*($w-$l)
        Assert-P24Fields $u @('stack','sb_numerator','bb_numerator','denominator','reduced_sb_numerator','reduced_denominator','sb_chips','bb_chips','sb_bb','bb_bb') 'helper.utility'
        foreach($name in @('stack','sb_numerator','bb_numerator','denominator','reduced_sb_numerator','reduced_denominator')){$null=Get-P24R2Integer $u.$name ([long]-2568456000) ([long]2568456000) ('utility.'+$name)}
        $a=[Math]::Abs($numerator);$b=$n;while($b -ne 0){$r=$a%$b;$a=$b;$b=$r};$g=$a
        if($u.stack -ne $stack -or $u.sb_numerator -ne $numerator -or $u.bb_numerator -ne -$numerator -or $u.denominator -ne $n -or $u.reduced_sb_numerator -ne $numerator/$g -or $u.reduced_denominator -ne $n/$g){throw 'UtilityFraction'}
        $chips=[double]$numerator/$n;$bb=$chips/100
        Assert-P24Near $u.sb_chips $chips (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($chips))) 'SB chips'
        Assert-P24Near $u.bb_chips (-$chips) (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($chips))) 'BB chips'
        Assert-P24Near $u.sb_bb $bb (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($bb))) 'SB BB'
        Assert-P24Near $u.bb_bb (-$bb) (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($bb))) 'BB BB'
    }
    $keys=@([regex]::Matches($Raw,'"([a-z_0-9]+)"\s*:')|ForEach-Object {$_.Groups[1].Value})
    if($keys.Count -ne 52){throw 'HelperDuplicateFields'}
    foreach($name in $fields){if(@($keys|Where-Object {$_ -ceq $name}).Count -ne 1){throw 'HelperDuplicateFields'}}
    foreach($name in @('stack','sb_numerator','bb_numerator','denominator','reduced_sb_numerator','reduced_denominator','sb_chips','bb_chips','sb_bb','bb_bb')){if(@($keys|Where-Object {$_ -ceq $name}).Count -ne 3){throw 'HelperDuplicateFields'}}
    return $v
}
Export-ModuleMember -Function New-P24ResultCandidate,New-P24SummaryCandidate,Read-P24HelperResult
function Get-P24EvidencePath([string]$Root,[string]$Name) {
    $rootPath=[IO.Path]::GetFullPath($Root).TrimEnd([IO.Path]::DirectorySeparatorChar)+[IO.Path]::DirectorySeparatorChar
    $allowed=[IO.Path]::GetFullPath((Join-Path (Split-Path $PSScriptRoot -Parent) 'target/pe6-4-p2-4-r1'))+[IO.Path]::DirectorySeparatorChar
    $path=[IO.Path]::GetFullPath((Join-Path $rootPath $Name))
    if(-not $rootPath.StartsWith($allowed,[StringComparison]::OrdinalIgnoreCase)){return (Get-P24R2Path $Root $Name)}
    if(-not $path.StartsWith($rootPath,[StringComparison]::OrdinalIgnoreCase)){throw 'EvidencePath: outside admitted R1 root'}
    return $path
}
function Write-P24FreshText([string]$Root,[string]$Name,[string]$Text) {
    $path=Get-P24EvidencePath $Root $Name
    $bytes=(New-Object Text.UTF8Encoding($false)).GetBytes($Text)
    $script:usage.write_bytes+=$bytes.Length
    $r2=$path.IndexOf('pe6-4-p2-4-r2',[StringComparison]::OrdinalIgnoreCase) -ge 0
    $singleLimit=if($r2){if($Name -in @('summary.pending.json','summary.failed.json')){131072}elseif($Name -eq 'attempt-set.json'){65536}else{32768}}else{8192}
    if($bytes.Length -gt $singleLimit -or $script:usage.write_bytes -gt $(if($r2){8388608}else{4194304})){throw 'EvidenceWriteBudget'}
    $file=[IO.File]::Open($path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read)
    try{$file.Write($bytes,0,$bytes.Length);$file.Flush($true)}finally{$file.Dispose()}
    if(-not [Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($bytes,[IO.File]::ReadAllBytes($path))){throw 'EvidenceReadbackFailure'}
}
function Append-P24Report($Run,[string]$Text) {
    $path=Get-P24EvidencePath $Run.root 'report.txt'
    $bytes=(New-Object Text.UTF8Encoding($false)).GetBytes($Text)
    $script:usage.write_bytes+=$bytes.Length
    $r2=$Run.profile -ne 'R1'
    if($bytes.Length -gt $(if($r2){32768}else{8192}) -or $script:usage.write_bytes -gt $(if($r2){8388608}else{4194304})){throw 'EvidenceWriteBudget'}
    $file=[IO.File]::Open($path,[IO.FileMode]::Append,[IO.FileAccess]::Write,[IO.FileShare]::Read)
    try{$file.Write($bytes,0,$bytes.Length);$file.Flush($true)}finally{$file.Dispose()}
    if(-not [IO.File]::ReadAllText($path).EndsWith($Text,[StringComparison]::Ordinal)){throw 'EvidenceReadbackFailure'}
}
function Save-P24Snapshot($Run,$State,[string]$Name) {
    Add-P24Update
    $State.persistence.attempted=$true
    $State.persistence.file_readback=$false;$State.persistence.report_readback=$false
    $ok=$true
    try{$json=New-P24Snapshot $State|ConvertTo-Json -Depth 12 -Compress;Write-P24FreshText $Run.root $Name $json;$State.persistence.file_readback=$true}
    catch{$ok=$false;$State.persistence.errors+=@($_.Exception.Message);Set-P24Failure $Run $State 'PersistenceFailure' $_.Exception.Message}
    try{
        $report=(New-P24Snapshot $State|ConvertTo-Json -Depth 12 -Compress)+[char]10
        Append-P24Report $Run $report;$State.persistence.report_readback=$true
    }catch{$ok=$false;$State.persistence.errors+=@($_.Exception.Message);Set-P24Failure $Run $State 'PersistenceFailure' $_.Exception.Message}
    return $ok
}
function Save-P24Consumption($Run,$State) {
    if(-not $State.current_slot_consumed -or $State.launch_attempted){throw 'ConsumptionOrder'}
    $ok=Save-P24Snapshot $Run $State ($State.case+'.consumed.json')
    $State.consumed_record_persisted=$ok
    return $ok
}
function Complete-P24Attempt($Run,$State) {
    Add-P24Update
    if($Run.stopped -or $State.failed){throw 'CompletionStopped'}
    if($Run.profile -in @('R2','R2Fixture')){
        if($State.profile -cne $Run.profile){throw 'R2ProfileMismatch'}
        Assert-P24R2Observed $State
        Assert-P24R2HelperObservation $State.helper
        if($State.status -cne 'VALIDATED_PENDING_CLOSURE'){throw 'R2CandidateNotDurable'}
    }
    if($State.completion_recorded -or -not $State.current_slot_consumed -or -not $State.consumed_record_persisted -or -not $State.launch_attempted -or $Run.active_case -cne $State.case -or $State.validation_stage -ne 'validated' -or -not $State.process_created -or $State.exit_code -ne 0 -or -not $State.external_final -or $State.sample_count -lt 1 -or $State.validated_boards -ne 1712304 -or $State.helper_status -ne 'passed' -or -not $State.calculation_validated -or -not $State.persistence.file_readback -or -not $State.persistence.report_readback){throw 'IncompleteAttempt'}
    $State.completion_recorded=$true;$State.status='VALIDATED_PENDING_CLOSURE'
    $Run.completed++;$Run.active_case=$null
    if($Run.profile -in @('R2','R2Fixture')){
        $record=New-P24Snapshot $State;$record.Add('key',(@(Get-P24Cases|Where-Object {$_.id -ceq $State.case})[0].key))
        $Run.records+=@($record)
    }
}
function Close-P24Run($Run,$State) {
    Add-P24Update
    if(($Run.completed -ne 6 -or $Run.consumed -ne 6 -or $Run.reserved_seconds -ne 690 -or $null -ne $Run.active_case) -and -not $Run.stopped){Set-P24Failure $Run $State 'ClosureIncomplete' 'Six complete results required'}
    $candidate=if($Run.stopped){'FAILED_STOPPED'}else{'CLOSURE_PENDING'}
    try{
        Write-P24FreshText $Run.root 'closure.json' (@{status=$candidate;provisional=$true;failure_precedence='Any later material failure supersedes this pending record; final size/time/readback required';consumed=$Run.consumed;reserved_seconds=$Run.reserved_seconds;completed=$Run.completed;last_attempt=(New-P24Snapshot $State)}|ConvertTo-Json -Depth 15 -Compress)
        $size=(Get-ChildItem -LiteralPath $Run.root -File -Recurse|Measure-Object -Property Length -Sum).Sum
        if($size -gt 1048576){throw 'EvidenceSizeBudget'}
    }catch{
        Set-P24Failure $Run $State 'ClosureFailure' $_.Exception.Message
        $null=Save-P24Snapshot $Run $State 'closure-failure.json'
        return $false
    }
    if($Run.stopped){return $false}
    $Run.status='SIX_COMPLETE_VALIDATED'
    return $true
}
Export-ModuleMember -Function Get-P24Usage,Assert-P24Near,Get-P24Count,Get-P24Cases,Read-P24Result,New-P24Run,New-P24Attempt,Use-P24Slot,Request-P24Launch,Set-P24Observation,Add-P24MemorySample,Set-P24Failure,Set-P24Cleanup,New-P24Snapshot,Write-P24FreshText,Save-P24Snapshot,Save-P24Consumption,Complete-P24Attempt,Close-P24Run

# R2 shared functions have no process-launch capability. The entry owns native I/O.
function Get-P24R2Integer($Value,[long]$Min,[long]$Max,[string]$Context) {
    $script:usage.scalar_calls++
    if(($Value -isnot [int] -and $Value -isnot [long]) -or $Value -lt $Min -or $Value -gt $Max){throw ('InvalidHelperInteger: '+$Context)}
    return [long]$Value
}
function Get-P24R2Elapsed($Value,[double]$Max,[string]$Context) {
    $number=Convert-P24Number $Value 'actual' $Context
    if($number -le 0 -or $number -gt $Max){throw ('DurationMismatch: '+$Context)}
    return $number
}
Export-ModuleMember -Function Get-P24R2Elapsed
function Read-P24R2Json([string]$Raw,[string[]]$Fields,[string]$Context,[int]$MaxBytes=65536) {
    if([Text.Encoding]::UTF8.GetByteCount($Raw) -gt $MaxBytes){throw ('JsonSize: '+$Context)}
    Assert-P24R2JsonKeys $Raw
    try{$v=$Raw|ConvertFrom-Json -ErrorAction Stop}catch{throw ('JsonParse: '+$Context)}
    Assert-P24Fields $v $Fields $Context
    foreach($name in $Fields){if([regex]::Matches($Raw,('"'+[regex]::Escape($name)+'"\s*:')).Count -ne 1){throw ('JsonDuplicate: '+$Context+'.'+$name)}}
    return $v
}
function Assert-P24R2JsonKeys([string]$Raw) {
    # JSON parsing below checks grammar; this bounded scan rejects duplicate keys
    # before ConvertFrom-Json could discard them. Escaped contract keys are unsupported.
    $stack=New-Object 'System.Collections.Generic.List[object]'
    foreach($match in [regex]::Matches($Raw,'"(?:\\.|[^"\\])*"|[{}\[\]]')){
        $token=$match.Value
        if($token -eq '{'){$stack.Add(@{});if($stack.Count -gt 32){throw 'JsonDepth'};continue}
        if($token -eq '['){$stack.Add($null);if($stack.Count -gt 32){throw 'JsonDepth'};continue}
        if($token -in @('}',']')){if($stack.Count -eq 0){throw 'JsonShape'};$stack.RemoveAt($stack.Count-1);continue}
        $end=$match.Index+$match.Length
        while($end -lt $Raw.Length -and [char]::IsWhiteSpace($Raw[$end])){$end++}
        if($end -lt $Raw.Length -and $Raw[$end] -eq ':'){
            if($stack.Count -eq 0 -or $null -eq $stack[$stack.Count-1] -or $token -cnotmatch '^"[A-Za-z0-9_]+"$'){throw 'JsonKeyEncoding'}
            $key=$token.Substring(1,$token.Length-2);$scope=$stack[$stack.Count-1]
            if($scope.ContainsKey($key)){throw ('JsonDuplicate: '+$key)};$scope[$key]=$true
        }
    }
}
function Get-P24R2Structure([string]$Case) {
    switch -CaseSensitive ($Case){
        {$_ -in @('A','B','C')} {return @{tuple=@(40,41,46,51);orbit=24;self_reversing=$false}}
        'D' {return @{tuple=@(44,45,50,51);orbit=12;self_reversing=$false}}
        'E' {return @{tuple=@(36,40,45,49);orbit=24;self_reversing=$false}}
        'F' {return @{tuple=@(44,49,45,48);orbit=12;self_reversing=$true}}
        default {throw 'CaseIdentity'}
    }
}
function Assert-P24R2AncestorAttributes([IO.FileAttributes]$Attributes) {
    if(($Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){throw 'EvidenceReparsePoint'}
}
function Assert-P24R2Ancestors([string]$Path) {
    $cursor=[IO.Path]::GetFullPath($Path)
    while($cursor){
        if([IO.File]::Exists($cursor) -or [IO.Directory]::Exists($cursor)){Assert-P24R2AncestorAttributes ([IO.File]::GetAttributes($cursor))}
        $cursor=[IO.Path]::GetDirectoryName($cursor)
    }
}
function Get-P24R2Path([string]$Root,[string]$Name) {
    $base=[IO.Path]::GetFullPath((Join-Path (Split-Path $PSScriptRoot -Parent) 'target/pe6-4-p2-4-r2'))
    $full=[IO.Path]::GetFullPath($Root).TrimEnd('\','/')
    $accepted=$false
    foreach($scope in @('fixtures','runs','plans')){
        $prefix=[IO.Path]::GetFullPath((Join-Path $base $scope))+[IO.Path]::DirectorySeparatorChar
        if($full.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase)){$accepted=$true}
        if($full -ceq $prefix.TrimEnd('\','/') -and $Name -match '^[A-Za-z0-9-]+\.claim\.json$'){$accepted=$true}
    }
    if(-not $accepted -or [IO.Path]::IsPathRooted($Name) -or $Name -notmatch '^[A-Za-z0-9_.-]+$' -or $Name -in @('.','..')){throw 'EvidencePath: R2 boundary'}
    Assert-P24R2Ancestors $full
    $path=Join-Path $full $Name
    Assert-P24R2Ancestors $path
    return $path
}
function Reserve-P24R2Root([string]$Root,[string]$RunId) {
    if($RunId -notmatch '^[A-Za-z0-9-]+$'){throw 'RunIdentity'}
    Write-P24FreshText $Root ($RunId+'.claim.json') ('{"run_id":"'+$RunId+'","reserved":true}')
}
function New-P24HelperObservation {
    return [ordered]@{attempted=$false;process_created=$false;executable=$null;sha256=$null;arguments=@();pid=$null;exit_code=$null;elapsed_ms=$null;start_utc=$null;end_utc=$null;stdout_path=$null;stderr_path=$null;stdout_bytes=$null;stderr_bytes=$null;stdout_sha256=$null;stderr_sha256=$null;stdout_text=$null;stderr_text=$null;report=$null;validated=$false;applications=$null;utilities=$null;reserved_applications=0;reserved_utilities=0;error=$null;cleanup=$null}
}
function Set-P24HelperObservation($State,[hashtable]$Values) {
    Add-P24Update
    if($State.profile -notin @('R2','R2Fixture') -or $null -eq $State.helper){throw 'R2HelperProfile'}
    foreach($key in $Values.Keys){if(-not $State.helper.Contains($key)){throw ('HelperField: '+$key)}}
    foreach($key in $Values.Keys){$State.helper[$key]=$Values[$key]}
}
function Set-P24R2HelperFailure($Run,$State,[string]$Message) {
    Set-P24HelperObservation $State @{error=$Message}
    Set-P24Failure $Run $State 'HelperFailure' $Message
}
Export-ModuleMember -Function Set-P24R2HelperFailure
function Assert-P24R2HelperObservation($Helper) {
    if($null -eq $Helper -or $Helper.attempted -ne $true -or $Helper.process_created -ne $true -or $Helper.validated -ne $true -or ($Helper.pid -isnot [int] -and $Helper.pid -isnot [long]) -or $Helper.pid -le 0 -or ($Helper.exit_code -isnot [int] -and $Helper.exit_code -isnot [long]) -or $Helper.exit_code -ne 0 -or $Helper.elapsed_ms -isnot [double] -or [double]::IsNaN($Helper.elapsed_ms) -or [double]::IsInfinity($Helper.elapsed_ms) -or $Helper.elapsed_ms -le 0 -or $Helper.elapsed_ms -gt 2000 -or $Helper.stdout_bytes -le 0 -or $Helper.stdout_bytes -gt 8192 -or $null -eq $Helper.stderr_bytes -or $Helper.stderr_bytes -ne 0 -or $null -eq $Helper.report -or $Helper.applications -ne 48 -or $Helper.utilities -ne 3){throw 'IncompleteHelperObservation'}
    foreach($key in @('start_utc','end_utc')){
        $date=[DateTimeOffset]::MinValue
        if($Helper[$key] -isnot [string] -or -not [DateTimeOffset]::TryParse($Helper[$key],[ref]$date)){throw ('HelperRequiredTimestamp: '+$key)}
    }
    if([DateTimeOffset]::Parse($Helper.end_utc) -lt [DateTimeOffset]::Parse($Helper.start_utc)){throw 'HelperObservationTimeline'}
    foreach($key in @('executable','stdout_path','stderr_path')){if($Helper[$key] -isnot [string] -or [string]::IsNullOrWhiteSpace($Helper[$key])){throw ('HelperIdentity: '+$key)}}
    foreach($key in @('sha256','stdout_sha256','stderr_sha256')){if($Helper[$key] -isnot [string] -or $Helper[$key] -cnotmatch '^[a-f0-9]{64}$'){throw ('HelperDigest: '+$key)}}
    if($Helper.arguments -isnot [array] -or $Helper.arguments.Count -ne 6 -or $Helper.stdout_text -isnot [string] -or [string]::IsNullOrWhiteSpace($Helper.stdout_text) -or $Helper.stderr_text -isnot [string] -or $Helper.stderr_text.Length -ne 0 -or $null -ne $Helper.error){throw 'HelperCaptureIdentity'}
    $expected=@('--case',[string]$Helper.report.case,[string]$Helper.report.wins,[string]$Helper.report.losses,[string]$Helper.report.ties,[string]$Helper.report.total)
    for($i=0;$i -lt 6;$i++){if($Helper.arguments[$i] -isnot [string] -or $Helper.arguments[$i] -cne $expected[$i]){throw 'HelperArgumentIdentity'}}
}
function Assert-P24R2Observed($State) {
    if($State.profile -notin @('R2','R2Fixture') -or -not $State.process_created -or ($State.pid -isnot [int] -and $State.pid -isnot [long]) -or $State.pid -le 0 -or ($State.exit_code -isnot [int] -and $State.exit_code -isnot [long]) -or $State.exit_code -ne 0 -or -not $State.external_final -or $State.external_basis -cne 'exit_observed' -or $State.external_ms -isnot [double] -or [double]::IsNaN($State.external_ms) -or [double]::IsInfinity($State.external_ms) -or $State.external_ms -le 0 -or $State.external_ms -gt 120000 -or $State.sample_count -lt 1 -or $State.sampling_status -notin @('sampled','exit_race') -or $State.maximum_working_bytes -le 0 -or $State.maximum_working_bytes -gt 268435456 -or $State.maximum_peak_bytes -le 0 -or $State.maximum_peak_bytes -gt 268435456 -or $State.stdout_bytes -le 0 -or $State.stdout_bytes -gt 8192 -or $null -eq $State.stderr_bytes -or $State.stderr_bytes -ne 0){throw 'IncompleteRuntimeObservation'}
    foreach($key in @('start_utc','end_utc','exit_observed_utc')){
        if($State[$key] -isnot [string]){throw ('RequiredTimestamp: '+$key)}
        $date=[DateTimeOffset]::MinValue
        if(-not [DateTimeOffset]::TryParse($State[$key],[ref]$date)){throw ('RequiredTimestamp: '+$key)}
    }
    foreach($key in @('first_sample_ms','last_sample_ms')){if($State[$key] -isnot [double] -or [double]::IsNaN($State[$key]) -or [double]::IsInfinity($State[$key])){throw 'RequiredMemorySampleClock'}}
    if([DateTimeOffset]::Parse($State.end_utc) -lt [DateTimeOffset]::Parse($State.start_utc) -or $State.first_sample_ms -lt 0 -or $State.last_sample_ms -lt $State.first_sample_ms -or $State.last_sample_ms -gt $State.external_ms){throw 'ObservationTimeline'}
}
function Save-P24R2Result($Run,$State,[string]$Name) {
    $candidate=New-P24ResultCandidate $State
    $State.status=$candidate.status
    return (Save-P24Snapshot $Run $State $Name)
}
function Assert-P24R2Summary($Summary) {
    if($null -eq $Summary -or $Summary.status -cne 'CLOSURE_PENDING' -or $Summary.consumed -ne 6 -or $Summary.completed -ne 6 -or $Summary.reserved_seconds -ne 690 -or $Summary.canonical_count -ne 4 -or $Summary.attempts.Count -ne 6){throw 'IncompleteR2Summary'}
    if($Summary.profile -eq 'R2' -and @($Summary.evidence_manifest).Count -ne 36){throw 'RunEvidenceManifestRequired'}
    $cases=@(Get-P24Cases)
    for($i=0;$i -lt 6;$i++){
        $v=$Summary.attempts[$i]
        if($v.case -cne $cases[$i].id -or $v.key -ne $cases[$i].key -or $v.status -cne 'VALIDATED_PENDING_CLOSURE'){throw 'R2SummaryAssociation'}
    }
}
function Get-P24R2Digest([string]$Path) {
    $bytes=(Get-Item -LiteralPath $Path).Length
    $script:r2Hashes++;$script:r2HashBytes+=$bytes
    if($script:r2Hashes -gt 256 -or $script:r2HashBytes -gt 268435456){throw 'R2HashBudget'}
    return (Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant()
}
$script:r2Hashes=0L;$script:r2HashBytes=0L
function Get-P24R2HashUsage {return @{operations=$script:r2Hashes;bytes=$script:r2HashBytes}}
function Save-P24R2Failure($Run,$State) {
    if($null -eq $State){
        $State=New-P24Attempt $Run 'A';$Run.attempts=@()
        Set-P24Failure $Run $State 'InitializationFailure' 'No genuine attempt admitted'
    }
    if(-not [IO.File]::Exists((Join-Path $Run.root 'failure-override.json'))){$null=Save-P24Snapshot $Run $State 'failure-override.json'}
    else{try{Append-P24Report $Run ((New-P24Snapshot $State|ConvertTo-Json -Depth 20 -Compress)+[char]10)}catch{Set-P24Failure $Run $State 'SecondaryPersistenceFailure' $_.Exception.Message}}
    if(-not [IO.File]::Exists((Join-Path $Run.root 'summary.failed.json'))){
        try{Write-P24FreshText $Run.root 'summary.failed.json' ((New-P24SummaryCandidate $Run $State)|ConvertTo-Json -Depth 20 -Compress)}catch{Set-P24Failure $Run $State 'FailureSummaryPersistence' $_.Exception.Message}
    }
}
function Close-P24R2Run($Run,$State,[double]$ElapsedMs) {
    try{
        $summary=New-P24SummaryCandidate $Run $State
        Assert-P24R2Summary $summary
        if($Run.stopped -or $ElapsedMs -lt 0 -or $ElapsedMs -ge 720000){throw 'ClosureTimeOrFailure'}
        $text=$summary|ConvertTo-Json -Compress -Depth 20
        $existing=(Get-ChildItem -LiteralPath $Run.root -File -Recurse|Measure-Object -Property Length -Sum).Sum
        if($existing+[Text.Encoding]::UTF8.GetByteCount($text)+8192 -gt 1048576){throw 'TerminalEvidenceReservation'}
        Write-P24FreshText $Run.root 'summary.pending.json' $text
        $digest=Get-P24R2Digest (Join-Path $Run.root 'summary.pending.json')
        $terminal=@{status='SUCCESS_PENDING_CALLER';run_id=$Run.id;summary_sha256=$digest;consumed=6;completed=6;canonical_count=4;elapsed_before_terminal_ms=$ElapsedMs;requires_caller_receipt=$true}
        Write-P24FreshText $Run.root 'terminal.json' ($terminal|ConvertTo-Json -Compress)
        $size=(Get-ChildItem -LiteralPath $Run.root -File -Recurse|Measure-Object -Property Length -Sum).Sum
        if($size -gt 1048576){throw 'EvidenceSizeBudget'}
        $Run.status='SUCCESS_PENDING_CALLER'
        return $true
    }catch{
        Set-P24Failure $Run $State 'R2ClosureFailure' $_.Exception.Message
        Save-P24R2Failure $Run $State
        return $false
    }
}
function Assert-P24R2Terminal($Summary,$Terminal,$Caller,[double]$FinalElapsedMs,[bool]$FailureOverride,$ObservedIdentity) {
    Assert-P24R2Summary $Summary
    if($FailureOverride -or $null -eq $Terminal -or $Terminal.status -cne 'SUCCESS_PENDING_CALLER' -or $Terminal.summary_sha256 -notmatch '^[a-f0-9]{64}$' -or $null -eq $Caller -or $Caller.status -cne 'SUCCESS' -or $Caller.script_returned -ne $true -or $Caller.terminal_sha256 -notmatch '^[a-f0-9]{64}$' -or [double]::IsNaN($FinalElapsedMs) -or [double]::IsInfinity($FinalElapsedMs) -or $FinalElapsedMs -lt 0 -or $FinalElapsedMs -gt 720000){throw 'CallerCompletionUncertified'}
    if($null -eq $ObservedIdentity -or $ObservedIdentity.run_id -cne $Summary.run_id -or $Terminal.run_id -cne $Summary.run_id -or $Caller.run_id -cne $Summary.run_id -or $ObservedIdentity.summary_sha256 -cne $Terminal.summary_sha256 -or $ObservedIdentity.terminal_sha256 -cne $Caller.terminal_sha256){throw 'CallerCompletionIdentity'}
}
function Get-P24R2Limits {
    return [ordered]@{attempts=6;boards=1712304;new_boards=10273824;deadline_seconds=115;reservation_seconds=690;invocation_seconds=120;wall_seconds=720;memory_bytes=268435456;stream_bytes=8192;evidence_bytes=1048576;helper_seconds=2;helper_calls=6;applications=288;utilities=18;hashes=160;hash_bytes=268435456;scalar_calls=2048;state_updates=24000;polls=720;write_bytes=4194304;processing_ms=18000}
}
function Assert-P24R2Time([double]$ElapsedMs,[double]$ProcessingMs) {
    if([double]::IsNaN($ElapsedMs) -or [double]::IsInfinity($ElapsedMs) -or $ElapsedMs -lt 0 -or 720000-$ElapsedMs -lt 129000 -or $ProcessingMs -lt 0 -or $ProcessingMs -gt 18000){throw 'R2AdmissionTimeBudget'}
}
function Assert-P24R2Budget($Usage,[ValidateSet('Fixture','Pilot')][string]$Scope) {
    $scalar=if($Scope -eq 'Fixture'){43776}else{2048};$events=if($Scope -eq 'Fixture'){21888}else{24000};$writes=if($Scope -eq 'Fixture'){8388608}else{4194304}
    if($Usage.scalar_calls -gt $scalar -or $Usage.state_updates -gt $events -or $Usage.write_bytes -gt $writes){throw 'R2CumulativeBudget'}
}
function Assert-P24R2Fields($Value,[string[]]$Fields,[string]$Context) {
    if($Value -is [Collections.IDictionary]){$keys=@($Value.Keys)}elseif($Value -is [pscustomobject]){$keys=@($Value.PSObject.Properties.Name)}else{throw ('PlanObject: '+$Context)}
    if($keys.Count -ne $Fields.Count){throw ('PlanFields: '+$Context)}
    foreach($field in $Fields){if($keys -cnotcontains $field){throw ('PlanField: '+$Context+'.'+$field)}}
}
function Assert-P24R2Plan($Plan,$Facts,[string]$ExpectedCheckpoint,[string]$OwnerId,[string]$ExpectedDigest,[switch]$Fixture) {
    Assert-P24R2Fields $Plan @('version','phase','checkpoint','build_checkpoint','build_input_sha256','build_binding_sha256','branch','run_id','run_root','owner_authorization','caller_sha256','source_manifest','source_manifest_sha256','cli_path','helper_path','cli_sha256','helper_sha256','limits','cases') 'plan'
    if(($Plan.version -isnot [int] -and $Plan.version -isnot [long]) -or $Plan.version -ne 1 -or $ExpectedCheckpoint -cnotmatch '^[a-f0-9]{40}$' -or $Plan.checkpoint -cne $ExpectedCheckpoint -or $Facts.checkpoint -cne $ExpectedCheckpoint -or $Facts.branch -cne 'feature/pe6-independent-verification' -or $Plan.branch -cne $Facts.branch -or $Facts.clean -ne $true -or [string]::IsNullOrWhiteSpace($OwnerId) -or $Plan.owner_authorization -cne $OwnerId -or $ExpectedDigest -cnotmatch '^[a-f0-9]{64}$' -or $Facts.plan_sha256 -cne $ExpectedDigest){throw 'R2PlanIdentity'}
    if(($Fixture -and $Plan.phase -cne 'Fixture') -or (-not $Fixture -and $Plan.phase -cne 'GateC')){throw 'R2AuthorizationRequired'}
    if($Plan.build_checkpoint -isnot [string] -or $Plan.build_checkpoint -cnotmatch '^[a-f0-9]{40}$' -or $Plan.build_checkpoint -cne $Facts.build_checkpoint -or $Plan.build_input_sha256 -cne $Facts.build_input_sha256 -or $Plan.build_binding_sha256 -cne $Facts.build_binding_sha256 -or $Plan.caller_sha256 -cne $Facts.caller_sha256){throw 'R2BuildOrCallerIdentity'}
    $repo=Split-Path $PSScriptRoot -Parent
    $runRoot=[IO.Path]::GetFullPath((Join-Path $repo ('target/pe6-4-p2-4-r2/runs/'+$Plan.run_id)))
    if($Plan.run_id -notmatch '^[A-Za-z0-9-]+$' -or [IO.Path]::GetFullPath($Plan.run_root) -cne $runRoot -or $Plan.cli_path -cne (Join-Path $repo 'target/release/equity-calculator.exe') -or $Plan.helper_path -cne (Join-Path $repo 'target/release/examples/pe6_4_p2_4_validate.exe')){throw 'R2PlanPaths'}
    $limits=Get-P24R2Limits
    Assert-P24R2Fields $Plan.limits @($limits.Keys) 'limits'
    foreach($key in $limits.Keys){if(($Plan.limits.$key -isnot [int] -and $Plan.limits.$key -isnot [long]) -or $Plan.limits.$key -ne $limits[$key]){throw ('R2PlanAllowance: '+$key)}}
    $cases=@(Get-P24Cases)
    if($Plan.cases -isnot [array] -or $Plan.cases.Count -ne 6){throw 'R2PlanCases'}
    for($i=0;$i -lt 6;$i++){
        $v=$Plan.cases[$i];Assert-P24R2Fields $v @('id','cards','key','orientation') 'case'
        if($v.id -isnot [string] -or $v.id -cne $cases[$i].id -or ($v.key -isnot [int] -and $v.key -isnot [long]) -or $v.key -ne $cases[$i].key -or $v.orientation -cne $cases[$i].orientation -or $v.cards -isnot [array] -or $v.cards.Count -ne 4){throw 'R2PlanCaseIdentity'}
        for($j=0;$j -lt 4;$j++){if($v.cards[$j] -isnot [string] -or $v.cards[$j] -cne $cases[$i].cards[$j]){throw 'R2PlanCaseCards'}}
    }
    foreach($key in @('source_manifest_sha256','cli_sha256','helper_sha256','caller_sha256','build_input_sha256','build_binding_sha256')){if($Plan.$key -isnot [string] -or $Plan.$key -cnotmatch '^[a-f0-9]{64}$'){throw 'R2PlanDigest'}}
    if($Plan.source_manifest_sha256 -cne $Facts.manifest_sha256 -or $Plan.cli_sha256 -cne $Facts.cli_sha256 -or $Plan.helper_sha256 -cne $Facts.helper_sha256){throw 'R2PlanDigestMismatch'}
    Assert-P24R2Fields $Plan.source_manifest @('entries') 'manifest'
    $entries=@($Plan.source_manifest.entries);$expected=@($Facts.source_paths);[Array]::Sort($expected,[StringComparer]::Ordinal)
    if($entries.Count -gt 64 -or $entries.Count -ne $expected.Count -or $entries.Count -eq 0){throw 'R2ManifestCoverage'}
    $sourceBytes=0L;$last=$null
    for($i=0;$i -lt $entries.Count;$i++){
        $entry=$entries[$i];Assert-P24R2Fields $entry @('path','bytes','sha256') 'manifest.entry'
        if($entry.path -isnot [string] -or $entry.path -cne $expected[$i] -or $entry.path -notmatch '^[A-Za-z0-9_./-]+$' -or $entry.path.Contains('..') -or ($null -ne $last -and [StringComparer]::OrdinalIgnoreCase.Equals($last,$entry.path)) -or ($entry.bytes -isnot [int] -and $entry.bytes -isnot [long]) -or $entry.bytes -lt 0 -or $entry.sha256 -cnotmatch '^[a-f0-9]{64}$'){throw 'R2ManifestEntry'}
        $sourceBytes+=$entry.bytes;$last=$entry.path
        $actual=$Facts.source_manifest.entries[$i]
        if($actual.path -cne $entry.path -or $actual.bytes -ne $entry.bytes -or $actual.sha256 -cne $entry.sha256){throw 'R2ManifestContent'}
    }
    if($sourceBytes -gt 8388608 -or ($Plan.source_manifest|ConvertTo-Json -Depth 10 -Compress).Length -gt 32768){throw 'R2ManifestSize'}
}
Export-ModuleMember -Function Get-P24R2Integer,Read-P24R2Json,Get-P24R2Structure,Assert-P24R2AncestorAttributes,Assert-P24R2Ancestors,Get-P24R2Path,Reserve-P24R2Root,New-P24HelperObservation,Set-P24HelperObservation,Assert-P24R2HelperObservation,Assert-P24R2Observed,Save-P24R2Result,Assert-P24R2Summary,Get-P24R2Digest,Get-P24R2HashUsage,Save-P24R2Failure,Close-P24R2Run,Assert-P24R2Terminal,Get-P24R2Limits,Assert-P24R2Time,Assert-P24R2Budget,Assert-P24R2Fields,Assert-P24R2Plan

