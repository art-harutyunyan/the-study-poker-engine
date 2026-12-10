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
function New-P24Run([string]$RunId, [string]$Root) {
    if($RunId -notmatch '^[A-Za-z0-9-]+$'){throw 'RunIdentity'}
    $full=[IO.Path]::GetFullPath($Root)
    $allowed=[IO.Path]::GetFullPath((Join-Path (Split-Path $PSScriptRoot -Parent) 'target/pe6-4-p2-4-r1'))+[IO.Path]::DirectorySeparatorChar
    if(-not $full.StartsWith($allowed,[StringComparison]::OrdinalIgnoreCase)){throw 'EvidencePath: R1 root required'}
    return @{id=$RunId;root=$full;status='READY';stopped=$false;consumed=0;reserved_seconds=0;next_index=0;active_case=$null;completed=0}
}
function New-P24Attempt($Run, [string]$Case) {
    $spec=@(Get-P24Cases|Where-Object{$_.id -ceq $Case})
    if($spec.Count -ne 1){throw 'CaseIdentity'}
    return [ordered]@{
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
}
function Use-P24Slot($Run, $State) {
    Add-P24Update
    if($Run.stopped){throw 'AdmissionStopped'}
    if($Run.consumed -ge 6 -or $Run.reserved_seconds+115 -gt 690){throw 'AdmissionLimit'}
    $cases=@(Get-P24Cases)
    if($State.current_slot_consumed -or $null -ne $Run.active_case -or $State.run_id -cne $Run.id -or $State.case -cne $cases[$Run.next_index].id){throw 'AdmissionOrder'}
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
    return $Value
}
function New-P24Snapshot($State) { return (Copy-P24Value $State) }
function Get-P24EvidencePath([string]$Root,[string]$Name) {
    $rootPath=[IO.Path]::GetFullPath($Root).TrimEnd([IO.Path]::DirectorySeparatorChar)+[IO.Path]::DirectorySeparatorChar
    $allowed=[IO.Path]::GetFullPath((Join-Path (Split-Path $PSScriptRoot -Parent) 'target/pe6-4-p2-4-r1'))+[IO.Path]::DirectorySeparatorChar
    $path=[IO.Path]::GetFullPath((Join-Path $rootPath $Name))
    if(-not $rootPath.StartsWith($allowed,[StringComparison]::OrdinalIgnoreCase) -or -not $path.StartsWith($rootPath,[StringComparison]::OrdinalIgnoreCase)){throw 'EvidencePath: outside admitted R1 root'}
    return $path
}
function Write-P24FreshText([string]$Root,[string]$Name,[string]$Text) {
    $path=Get-P24EvidencePath $Root $Name
    $bytes=(New-Object Text.UTF8Encoding($false)).GetBytes($Text)
    $script:usage.write_bytes+=$bytes.Length
    if($bytes.Length -gt 8192 -or $script:usage.write_bytes -gt 4194304){throw 'EvidenceWriteBudget'}
    $file=[IO.File]::Open($path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read)
    try{$file.Write($bytes,0,$bytes.Length);$file.Flush($true)}finally{$file.Dispose()}
    if(-not [Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($bytes,[IO.File]::ReadAllBytes($path))){throw 'EvidenceReadbackFailure'}
}
function Append-P24Report($Run,[string]$Text) {
    $path=Get-P24EvidencePath $Run.root 'report.txt'
    $bytes=(New-Object Text.UTF8Encoding($false)).GetBytes($Text)
    $script:usage.write_bytes+=$bytes.Length
    if($bytes.Length -gt 8192 -or $script:usage.write_bytes -gt 4194304){throw 'EvidenceWriteBudget'}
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
    if($State.completion_recorded -or -not $State.current_slot_consumed -or -not $State.consumed_record_persisted -or -not $State.launch_attempted -or $Run.active_case -cne $State.case -or $State.validation_stage -ne 'validated' -or -not $State.process_created -or $State.exit_code -ne 0 -or -not $State.external_final -or $State.sample_count -lt 1 -or $State.validated_boards -ne 1712304 -or $State.helper_status -ne 'passed' -or -not $State.calculation_validated -or -not $State.persistence.file_readback -or -not $State.persistence.report_readback){throw 'IncompleteAttempt'}
    $State.completion_recorded=$true;$State.status='VALIDATED_PENDING_CLOSURE'
    $Run.completed++;$Run.active_case=$null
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

