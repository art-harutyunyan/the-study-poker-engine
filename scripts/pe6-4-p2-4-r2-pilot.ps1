# R2 entry. Gate B may invoke Readiness only; Execute needs separate owner approval.
[CmdletBinding()]
param(
    [ValidateSet('ValidatePlan','Readiness','Execute')][string]$Mode='ValidatePlan',
    [string]$PlanPath='', [string]$PlanSha256='', [string]$ExpectedCheckpoint='',
    [string]$OwnerAuthorizationId='', [string]$HelperSha256='',
    [Diagnostics.Stopwatch]$PilotClock=$null
)
$ErrorActionPreference='Stop'
Import-Module (Join-Path $PSScriptRoot 'pe6-4-p2-4-controller.psm1') -Force -DisableNameChecking
$repo=Split-Path $PSScriptRoot -Parent
$script:polls=0;$script:processingMs=0.0;$script:helperCalls=0
$script:cliElapsedMs=0.0;$script:helperElapsedMs=0.0
$script:frozen=@{};$script:frozenEvidence=@{};$script:frozenRunEvidence=@{};$script:run=$null;$script:state=$null
function ReadGit([string[]]$Arguments) {
    $old=$ErrorActionPreference;$ErrorActionPreference='Continue'
    try{$lines=@(& git -c ('safe.directory='+$repo.Replace('\','/')) @Arguments 2>$null);$code=$LASTEXITCODE}finally{$ErrorActionPreference=$old}
    if($code -ne 0){throw ('GitMetadata: '+($Arguments -join ' '))}
    return $lines
}
function InputPaths {
    $paths=@(ReadGit @('ls-files','src','Cargo.toml','Cargo.lock','rust-toolchain.toml','.cargo','build.rs','examples/pe6_4_p2_4_validate.rs','scripts','tests/fixtures/pe6-4-p2-4'))
    [Array]::Sort($paths,[StringComparer]::Ordinal)
    if($paths.Count -gt 64 -or $paths.Count -lt 1 -or $paths.Count+104 -gt 160){throw 'SourceManifestOrHashOperationReservation'}
    return ,$paths
}
function SourceFacts($Plan,[string]$ManifestPath) {
    if(-not [IO.File]::Exists($ManifestPath) -or (Get-Item -LiteralPath $ManifestPath).Length -gt 32768){throw 'SourceManifestFile'}
    $script:frozenEvidence[$ManifestPath]=[IO.File]::ReadAllBytes($ManifestPath)
    $manifest=Read-P24R2Json ([IO.File]::ReadAllText($ManifestPath)) @('entries') 'manifest' 32768
    $paths=InputPaths;$entries=@();$total=0L
    foreach($path in $paths){
        if($path -notmatch '^[A-Za-z0-9_./-]+$' -or $path.Contains('..')){throw 'SourcePath'}
        $full=Join-Path $repo $path;Assert-P24R2Ancestors $full
        $bytes=[IO.File]::ReadAllBytes($full);$total+=$bytes.Length
        if($total -gt 8388608){throw 'SourceBytes'}
        $script:frozen[$path]=$bytes
        $entries+=@(@{path=$path;bytes=$bytes.Length;sha256=(Get-P24R2Digest $full)})
    }
    if($manifest.entries.Count -ne $entries.Count){throw 'SourceManifestCoverage'}
    for($i=0;$i -lt $entries.Count;$i++){
        $item=$manifest.entries[$i];Assert-P24R2Fields $item @('path','bytes','sha256') 'manifest.entry'
        if($item.path -cne $entries[$i].path -or $item.bytes -ne $entries[$i].bytes -or $item.sha256 -cne $entries[$i].sha256){throw 'SourceManifestBytes'}
    }
    $evidenceDir=Split-Path $ManifestPath -Parent
    $buildPath=Join-Path $evidenceDir 'build-binding.json';$inputsPath=Join-Path $evidenceDir 'build-input-manifest.json';$callerPath=Join-Path $evidenceDir 'caller-command.txt'
    foreach($path in @($buildPath,$inputsPath,$callerPath)){Assert-P24R2Ancestors $path;if(-not [IO.File]::Exists($path) -or (Get-Item -LiteralPath $path).Length -gt 65536){throw 'BuildOrCallerEvidenceUnavailable'};$script:frozenEvidence[$path]=[IO.File]::ReadAllBytes($path)}
    $binding=Read-P24R2Json ([IO.File]::ReadAllText($buildPath)) @('build_checkpoint','build_input_sha256','cli_sha256','helper_sha256','builds','toolchain','environment','configurations') 'build-binding' 65536
    $buildInput=Read-P24R2Json ([IO.File]::ReadAllText($inputsPath)) @('entries') 'build-input-manifest' 32768
    $expectedBuild=@($entries|Where-Object {$_.path.StartsWith('src/') -or $_.path.StartsWith('.cargo/') -or $_.path -in @('Cargo.toml','Cargo.lock','rust-toolchain.toml','build.rs','examples/pe6_4_p2_4_validate.rs')})
    if($buildInput.entries.Count -ne $expectedBuild.Count -or $binding.builds -isnot [array] -or $binding.builds.Count -ne 2){throw 'BuildInputCoverage'}
    for($i=0;$i -lt $expectedBuild.Count;$i++){
        $v=$buildInput.entries[$i];Assert-P24R2Fields $v @('path','bytes','sha256') 'build-input'
        if($v.path -cne $expectedBuild[$i].path -or $v.bytes -ne $expectedBuild[$i].bytes -or $v.sha256 -cne $expectedBuild[$i].sha256){throw 'BuildInputChanged'}
    }
    $expectedCommands=@('cargo build --release --locked --bin equity-calculator','cargo build --release --locked --example pe6_4_p2_4_validate')
    for($i=0;$i -lt 2;$i++){
        $build=$binding.builds[$i];Assert-P24R2Fields $build @('command','exit_code','elapsed_ms') 'build'
        if($build.command -cne $expectedCommands[$i] -or ($build.exit_code -isnot [int] -and $build.exit_code -isnot [long]) -or $build.exit_code -ne 0){throw 'BuildEvidenceInvalid'}
        $null=Get-P24R2Elapsed $build.elapsed_ms 180000 'build'
    }
    $inputDigest=Get-P24R2Digest $inputsPath
    if($binding.build_input_sha256 -cne $inputDigest -or $binding.cli_sha256 -cne $Plan.cli_sha256 -or $binding.helper_sha256 -cne $Plan.helper_sha256){throw 'BuildBindingMismatch'}
    $cliBytes=(Get-Item -LiteralPath $Plan.cli_path).Length;$helperBytes=(Get-Item -LiteralPath $Plan.helper_path).Length
    $binaryBytes=$cliBytes+$helperBytes
    if($binaryBytes -gt 16777216){throw 'ExecutableHashByteAllowance'}
    if($total+14*$cliBytes+20*$helperBytes+2097152 -gt 268435456){throw 'WorstCasePilotHashByteReservation'}
    return @{checkpoint=([string](ReadGit @('rev-parse','HEAD')));branch=([string](ReadGit @('branch','--show-current')));clean=(@(ReadGit @('status','--porcelain','--untracked-files=all')).Count -eq 0);source_paths=$paths;source_manifest=@{entries=$entries};manifest_sha256=(Get-P24R2Digest $ManifestPath);plan_sha256=(Get-P24R2Digest $PlanPath);cli_sha256=(Get-P24R2Digest $Plan.cli_path);helper_sha256=(Get-P24R2Digest $Plan.helper_path);build_checkpoint=$binding.build_checkpoint;build_input_sha256=$inputDigest;build_binding_sha256=(Get-P24R2Digest $buildPath);caller_sha256=(Get-P24R2Digest $callerPath)}
}
function ProcessingGate {
    if($null -ne $PilotClock){
        # All clock time outside observed CLI/helper intervals, including startup,
        # hashes, capture and closure. This avoids gaps between manual timers.
        $script:processingMs=$PilotClock.Elapsed.TotalMilliseconds-$script:cliElapsedMs-$script:helperElapsedMs
        if($script:processingMs -lt 0 -or $script:processingMs -gt 18000){throw 'CumulativeProcessingTimeBudget'}
    }
}
function FrozenSourceGate($Plan) {
    if(([string](ReadGit @('rev-parse','HEAD'))) -cne $Plan.checkpoint -or ([string](ReadGit @('branch','--show-current'))) -cne $Plan.branch -or @(ReadGit @('status','--porcelain','--untracked-files=all')).Count -ne 0){throw 'CleanSourceCheckpointChanged'}
    foreach($path in $script:frozen.Keys){if(-not [Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($script:frozen[$path],[IO.File]::ReadAllBytes((Join-Path $repo $path)))){throw 'FrozenSourceChanged'}}
    foreach($path in $script:frozenEvidence.Keys){if(-not [Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($script:frozenEvidence[$path],[IO.File]::ReadAllBytes($path))){throw 'FrozenPlanOrBuildEvidenceChanged'}}
}
function EvidenceGate([int]$ReserveBytes=0) {
    if($null -ne $script:run){
        $bytes=(Get-ChildItem -LiteralPath $script:run.root -File -Recurse|Measure-Object -Property Length -Sum).Sum
        if($bytes+$ReserveBytes -gt 1048576){throw 'EvidenceSizeBudget'}
    }
    $hash=Get-P24R2HashUsage
    if($hash.operations -gt 160 -or $hash.bytes -gt 268435456){throw 'PilotHashBudget'}
    Assert-P24R2Budget (Get-P24Usage) 'Pilot'
}
function VerifyRunEvidence {
    $manifest=@()
    foreach($state in $script:run.attempts){
        foreach($source in @($state,$state.helper)){
            foreach($prefix in @('stdout','stderr')){
                $path=$source[$prefix+'_path'];$bytes=(Get-Item -LiteralPath $path).Length
                if($bytes -ne $source[$prefix+'_bytes'] -or $bytes -gt 8192){throw 'RunArtifactLengthChanged'}
                $digest=Get-P24R2Digest $path
                if($digest -cne $source[$prefix+'_sha256']){throw 'RunArtifactDigestChanged'}
                $manifest+=@(@{path=[IO.Path]::GetFileName($path);bytes=$bytes;sha256=$digest})
            }
        }
    }
    foreach($path in $script:frozenRunEvidence.Keys){
        $current=[IO.File]::ReadAllBytes($path)
        if(-not [Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($script:frozenRunEvidence[$path],$current)){throw 'RunSnapshotChanged'}
        $manifest+=@(@{path=[IO.Path]::GetFileName($path);bytes=$current.Length;sha256=(Get-P24R2Digest $path)})
    }
    if($manifest.Count -ne 36){throw 'RunArtifactCoverage'}
    $script:run.evidence_manifest=$manifest
}
function Capture([string]$Path) {
    if(-not [IO.File]::Exists($Path)){return @{path=$Path;bytes=$null;text=$null;sha256=$null;retention='unavailable'}}
    $length=(Get-Item -LiteralPath $Path).Length
    if($length -gt 8192){return @{path=$Path;bytes=$length;text=$null;sha256=$null;retention='oversize_file_not_loaded'}}
    return @{path=$Path;bytes=$length;text=[IO.File]::ReadAllText($Path,[Text.Encoding]::UTF8);sha256=(Get-P24R2Digest $Path);retention='file_and_memory_utf8'}
}
function CaptureCli($State) {
    foreach($prefix in @('stdout','stderr')){
        try{
            $v=Capture $State[$prefix+'_path'];$patch=@{}
            foreach($key in @('bytes','text','sha256','retention')){$patch[$prefix+'_'+$key]=$v[$key]}
            Set-P24Observation $State $State.validation_stage $patch
            if($null -eq $v.bytes -or $v.bytes -gt 8192){throw 'CliStreamUnavailableOrOversize'}
        }catch{Set-P24Failure $script:run $State 'CaptureFailure' $_.Exception.Message}
    }
}
function ObserveExit($State,$Process,$Watch) {
    if($null -eq $Process -or $null -eq $Watch){return}
    if(-not $State.external_final){Set-P24Observation $State $State.validation_stage @{external_ms=$Watch.Elapsed.TotalMilliseconds;external_basis='last_observation'}}
    if($Process.HasExited -and -not $State.external_final){
        Set-P24Observation $State $State.validation_stage @{exit_code=$Process.ExitCode;external_ms=$Watch.Elapsed.TotalMilliseconds;external_final=$true;external_basis='exit_observed';exit_observed_utc=[DateTime]::UtcNow.ToString('o')}
        $script:cliElapsedMs+=$State.external_ms
        try{Set-P24Observation $State $State.validation_stage @{end_utc=$Process.ExitTime.ToUniversalTime().ToString('o')}}catch{Set-P24Failure $script:run $State 'RequiredExitTimestamp' $_.Exception.Message}
    }
}
function Cleanup($State,$Process) {
    if($null -eq $Process -or $Process.HasExited){Set-P24Cleanup $script:run $State 'not_needed';return}
    try{
        Set-P24Cleanup $script:run $State 'requested'
        $Process.Kill()
        $remaining=if($null -eq $PilotClock){5000}else{[Math]::Max(0,[Math]::Min(5000,720000-$PilotClock.Elapsed.TotalMilliseconds))}
        if($remaining -gt 0 -and $Process.WaitForExit([int]$remaining)){Set-P24Cleanup $script:run $State 'confirmed'}else{Set-P24Cleanup $script:run $State 'unconfirmed' 'No confirmed exit within remaining observation allowance'}
    }catch{Set-P24Cleanup $script:run $State 'failed' $_.Exception.Message}
}
function InvokeHelper($State,$Result) {
    $script:helperCalls++
    if($script:helperCalls -gt $(if($Mode -eq 'Readiness'){1}else{6})){throw 'HelperInvocationBudget'}
    Set-P24HelperObservation $State @{reserved_applications=48;reserved_utilities=3}
    Set-P24Observation $State 'helper' @{helper_status='attempted'}
    if($Mode -eq 'Execute'){FrozenSourceGate $plan}
    $exe=Join-Path $repo 'target/release/examples/pe6_4_p2_4_validate.exe'
    $args=@('--case',$State.case,[string]$Result.wins,[string]$Result.losses,[string]$Result.ties,[string]$Result.total)
    $out=Join-Path $script:run.root ($State.case+'.helper.stdout.txt');$err=Join-Path $script:run.root ($State.case+'.helper.stderr.txt')
    foreach($path in @($out,$err)){if(Test-Path -LiteralPath $path){throw 'ExistingHelperEvidence'}}
    if((Get-P24R2Digest $exe) -cne $HelperSha256){throw 'HelperExecutableIdentity'}
    Set-P24HelperObservation $State @{attempted=$true;executable=$exe;sha256=$HelperSha256;arguments=$args;stdout_path=$out;stderr_path=$err;reserved_applications=48;reserved_utilities=3}
    $watch=[Diagnostics.Stopwatch]::StartNew();$p=$null
    try{
        $p=Start-Process -FilePath $exe -ArgumentList $args -WorkingDirectory $repo -WindowStyle Hidden -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
        $null=$p.Handle
        Set-P24HelperObservation $State @{process_created=$true;pid=$p.Id;start_utc=$p.StartTime.ToUniversalTime().ToString('o')}
        while(-not $p.HasExited){
            $script:polls++;if($script:polls -gt 720 -or $watch.Elapsed.TotalMilliseconds -gt 2000 -or ($null -ne $PilotClock -and $PilotClock.Elapsed.TotalMilliseconds -gt 713000)){throw 'HelperObservedDeadline'}
            $p.Refresh()
            if(-not $p.HasExited -and ($p.WorkingSet64 -gt 268435456 -or $p.PeakWorkingSet64 -gt 268435456)){throw 'HelperMemoryThreshold'}
            foreach($path in @($out,$err)){if([IO.File]::Exists($path) -and (Get-Item -LiteralPath $path).Length -gt 8192){throw 'HelperOutputThreshold'}}
            $null=$p.WaitForExit(100)
        }
        Set-P24HelperObservation $State @{exit_code=$p.ExitCode;elapsed_ms=$watch.Elapsed.TotalMilliseconds;end_utc=$p.ExitTime.ToUniversalTime().ToString('o')}
    }catch{
        Set-P24HelperObservation $State @{elapsed_ms=$watch.Elapsed.TotalMilliseconds}
        Set-P24R2HelperFailure $script:run $State $_.Exception.Message
        $priorCleanup=$State.cleanup
        Cleanup $State $p
        Set-P24HelperObservation $State @{cleanup=(New-P24Snapshot $State.cleanup)}
        $State.cleanup=$priorCleanup
        if($null -ne $p -and $p.HasExited){
            try{Set-P24HelperObservation $State @{exit_code=$p.ExitCode;end_utc=$p.ExitTime.ToUniversalTime().ToString('o')}}catch{Set-P24Failure $script:run $State 'HelperFinalObservation' $_.Exception.Message}
        }
        throw
    }finally{
        foreach($prefix in @('stdout','stderr')){
            try{$capture=Capture $(if($prefix -eq 'stdout'){$out}else{$err});$patch=@{};foreach($key in @('bytes','text','sha256')){$patch[$prefix+'_'+$key]=$capture[$key]};Set-P24HelperObservation $State $patch}catch{Set-P24HelperObservation $State @{error=$_.Exception.Message}}
        }
        if($null -ne $State.helper.elapsed_ms){$script:helperElapsedMs+=$State.helper.elapsed_ms}
        if($null -ne $p){$p.Dispose()}
    }
    try{
        if($State.helper.exit_code -ne 0 -or $State.helper.stderr_bytes -ne 0 -or $State.helper.stdout_bytes -gt 8192 -or $State.helper.elapsed_ms -gt 2000 -or $null -ne $State.helper.error){throw 'ArithmeticHelperInvocationFailure'}
        $report=Read-P24HelperResult $State.helper.stdout_text $Result $State.case
        Set-P24HelperObservation $State @{report=$report;applications=[long]$report.applications;utilities=3L;validated=$true}
        Assert-P24R2HelperObservation $State.helper
        if((Get-P24R2Digest $exe) -cne $HelperSha256){throw 'HelperExecutableIdentity'}
        ProcessingGate
    }catch{Set-P24R2HelperFailure $script:run $State $_.Exception.Message;throw}
}

if($Mode -eq 'Readiness'){
    if($HelperSha256 -cnotmatch '^[a-f0-9]{64}$'){throw 'ReadinessRequiresExactHelperDigest'}
    $root=Join-Path $repo 'target/pe6-4-p2-4-r2/fixtures/r2-acb0917-20261210/arithmetic-readiness'
    if(Test-Path -LiteralPath $root){throw 'ReadinessAllowanceAlreadyConsumed'}
    Reserve-P24R2Root (Split-Path $root -Parent) 'arithmetic-readiness'
    $null=New-Item -ItemType Directory -Path $root
    $script:run=New-P24Run 'arithmetic-readiness' $root 'R2Fixture'
    $script:state=New-P24Attempt $script:run 'A'
    try{
        InvokeHelper $script:state @{wins=730541L;losses=975909L;ties=5854L;total=1712304L}
        if(-not (Save-P24Snapshot $script:run $script:state 'A.readiness.json')){throw 'ReadinessPersistenceFailure'}
        return @{classification='ARITHMETIC_ONLY_READINESS';genuine=0;boards=0;helper_calls=1;reserved_applications=48;reserved_utilities=3;helper=$script:state.helper;hash_usage=(Get-P24R2HashUsage);usage=(Get-P24Usage)}
    }catch{
        Set-P24Failure $script:run $script:state 'ReadinessFailure' $_.Exception.Message
        Save-P24R2Failure $script:run $script:state
        throw
    }
}

# No default, fixture plan, old authorization or environment variable opens Execute.
if([string]::IsNullOrWhiteSpace($PlanPath) -or [string]::IsNullOrWhiteSpace($OwnerAuthorizationId) -or $PlanSha256 -cnotmatch '^[a-f0-9]{64}$' -or $ExpectedCheckpoint -cnotmatch '^[a-f0-9]{40}$'){throw 'R2_GENUINE_EXECUTION_CLOSED: concrete Gate C plan/checkpoint/digest/owner authorization required'}
$plans=[IO.Path]::GetFullPath((Join-Path $repo 'target/pe6-4-p2-4-r2/plans'))+[IO.Path]::DirectorySeparatorChar
$PlanPath=[IO.Path]::GetFullPath($PlanPath)
if(-not $PlanPath.StartsWith($plans,[StringComparison]::OrdinalIgnoreCase)){throw 'ExecutionPlanBoundary'}
Assert-P24R2Ancestors $PlanPath
if(-not [IO.File]::Exists($PlanPath) -or (Get-Item -LiteralPath $PlanPath).Length -gt 65536){throw 'ExecutionPlanSize'}
$script:frozenEvidence[$PlanPath]=[IO.File]::ReadAllBytes($PlanPath)
$fields=@('version','phase','checkpoint','build_checkpoint','build_input_sha256','build_binding_sha256','branch','run_id','run_root','owner_authorization','caller_sha256','source_manifest','source_manifest_sha256','cli_path','helper_path','cli_sha256','helper_sha256','limits','cases')
$plan=Read-P24R2Json ([IO.File]::ReadAllText($PlanPath)) $fields 'plan' 65536
if($plan.cli_path -cne (Join-Path $repo 'target/release/equity-calculator.exe') -or $plan.helper_path -cne (Join-Path $repo 'target/release/examples/pe6_4_p2_4_validate.exe')){throw 'FixedExecutablePathsRequired'}
$facts=SourceFacts $plan (Join-Path (Split-Path $PlanPath -Parent) 'source-manifest.json')
Assert-P24R2Plan $plan $facts $ExpectedCheckpoint $OwnerAuthorizationId $PlanSha256
FrozenSourceGate $plan
if($Mode -eq 'ValidatePlan'){return @{status='VALID_PLAN_NO_EXECUTION';checkpoint=$plan.checkpoint;plan_sha256=$PlanSha256;hash_usage=(Get-P24R2HashUsage)}}
if($null -eq $PilotClock -or -not $PilotClock.IsRunning -or $PilotClock.Elapsed.TotalMilliseconds -gt 10000){throw 'ApprovedExistingShellCallerClockRequired'}
ProcessingGate
$HelperSha256=$plan.helper_sha256
$root=[IO.Path]::GetFullPath($plan.run_root)
if(Test-Path -LiteralPath $root){throw 'ExistingRunIdentity'}
$runParent=Split-Path $root -Parent
if(-not (Test-Path -LiteralPath $runParent)){$null=New-Item -ItemType Directory -Path $runParent}
Reserve-P24R2Root $runParent $plan.run_id
$null=New-Item -ItemType Directory -Path $root
$script:run=New-P24Run $plan.run_id $root 'R2'
try{
    Write-P24FreshText $root 'attempt-set.json' ([Text.Encoding]::UTF8.GetString($script:frozenEvidence[$PlanPath]))
    foreach($case in @(Get-P24Cases)){
        $script:state=New-P24Attempt $script:run $case.id;$s=$script:state;$p=$null;$watch=$null
        try{
            FrozenSourceGate $plan;EvidenceGate 65536
            ProcessingGate
            Assert-P24R2Time $PilotClock.Elapsed.TotalMilliseconds $script:processingMs
            if((Get-P24R2Digest $plan.cli_path) -cne $plan.cli_sha256 -or (Get-P24R2Digest $plan.helper_path) -cne $plan.helper_sha256){throw 'ExecutableIdentity'}
            Set-P24Observation $s 'admission' @{executable=$plan.cli_path;source_manifest_sha256=$plan.source_manifest_sha256;cli_sha256=$plan.cli_sha256;helper_sha256=$plan.helper_sha256;stdout_path=(Join-Path $root ($case.id+'.stdout.txt'));stderr_path=(Join-Path $root ($case.id+'.stderr.txt'))}
            foreach($path in @($s.stdout_path,$s.stderr_path)){if(Test-Path -LiteralPath $path){throw 'ExistingAttemptEvidence'}}
            Assert-P24R2Time $PilotClock.Elapsed.TotalMilliseconds $script:processingMs
            Use-P24Slot $script:run $s
            if(-not (Save-P24Consumption $script:run $s)){throw 'ConsumptionNotDurable'}
            $consumedPath=Join-Path $root ($case.id+'.consumed.json')
            $script:frozenRunEvidence[$consumedPath]=[IO.File]::ReadAllBytes($consumedPath)
            Assert-P24R2Time $PilotClock.Elapsed.TotalMilliseconds $script:processingMs
            Request-P24Launch $script:run $s
            ProcessingGate
            $watch=[Diagnostics.Stopwatch]::StartNew()
            $p=Start-Process -FilePath $plan.cli_path -ArgumentList $s.arguments -WorkingDirectory $repo -WindowStyle Hidden -PassThru -RedirectStandardOutput $s.stdout_path -RedirectStandardError $s.stderr_path
            $null=$p.Handle
            Set-P24Observation $s 'running' @{process_created=$true;pid=$p.Id;start_utc=$p.StartTime.ToUniversalTime().ToString('o')}
            while(-not $p.HasExited){
                $script:polls++;if($script:polls -gt 720 -or $watch.Elapsed.TotalMilliseconds -gt 120000 -or $PilotClock.Elapsed.TotalMilliseconds -gt 713000){throw 'ObservedTimeBudget'}
                Set-P24Observation $s 'polling' @{external_ms=$watch.Elapsed.TotalMilliseconds;external_basis='live_observation'}
                try{$p.Refresh();if(-not $p.HasExited){Add-P24MemorySample $s $watch.Elapsed.TotalMilliseconds $p.WorkingSet64 $p.PeakWorkingSet64}else{Set-P24Observation $s 'polling' @{sampling_status='exit_race'}}}catch{
                    if($p.HasExited -and $s.sample_count -gt 0){Set-P24Observation $s 'polling' @{sampling_status='exit_race';observation_errors=@($s.observation_errors)+@($_.Exception.Message)}}else{throw}
                }
                foreach($path in @($s.stdout_path,$s.stderr_path)){if([IO.File]::Exists($path) -and (Get-Item -LiteralPath $path).Length -gt 8192){throw 'StreamSizeBudget'}}
                EvidenceGate;$null=$p.WaitForExit(1000)
            }
            ObserveExit $s $p $watch
            CaptureCli $s
            Assert-P24R2Observed $s
            $result=Read-P24Result $s.stdout_text $case.id $s.external_ms $s
            $s.Add('result',$result)
            if($case.id -in @('A','B') -and ($result.wins -ne 730541 -or $result.losses -ne 975909 -or $result.ties -ne 5854)){throw 'HistoricalOrSuitMismatch'}
            if($case.id -eq 'B' -and ($result.wins -ne $script:run.records[0].result.wins -or $result.losses -ne $script:run.records[0].result.losses -or $result.ties -ne $script:run.records[0].result.ties)){throw 'FreshSuitMismatch'}
            if($case.id -eq 'C' -and ($result.wins -ne $script:run.records[0].result.losses -or $result.losses -ne $script:run.records[0].result.wins -or $result.ties -ne $script:run.records[0].result.ties)){throw 'FreshReversalMismatch'}
            if($case.id -eq 'F' -and $result.wins -ne $result.losses){throw 'SelfReversalMismatch'}
            if((Get-P24R2Digest $plan.cli_path) -cne $plan.cli_sha256){throw 'ExecutableIdentity'}
            ProcessingGate
            InvokeHelper $s $result
            Set-P24Observation $s 'validated' @{validated_boards=$result.total;helper_status='passed'}
            if(-not (Save-P24R2Result $script:run $s ($case.id+'.result.json'))){throw 'ResultPersistenceFailure'}
            $resultPath=Join-Path $root ($case.id+'.result.json')
            $script:frozenRunEvidence[$resultPath]=[IO.File]::ReadAllBytes($resultPath)
            Complete-P24Attempt $script:run $s
            ProcessingGate
            EvidenceGate
            if($script:processingMs -gt 18000 -or $PilotClock.Elapsed.TotalMilliseconds -ge 720000){throw 'CumulativeProcessingTimeBudget'}
        }catch{
            Set-P24Failure $script:run $s 'AttemptFailure' $_.Exception.Message
            try{Cleanup $s $p;ObserveExit $s $p $watch;CaptureCli $s}catch{Set-P24Failure $script:run $s 'FailureObservation' $_.Exception.Message}
            Save-P24R2Failure $script:run $s
            throw
        }finally{if($null -ne $p){$p.Dispose()}}
    }
    FrozenSourceGate $plan
    VerifyRunEvidence
    if((Get-P24R2Digest $plan.cli_path) -cne $plan.cli_sha256 -or (Get-P24R2Digest $plan.helper_path) -cne $plan.helper_sha256){throw 'FinalExecutableIdentity'}
    EvidenceGate
    ProcessingGate
    if(-not (Close-P24R2Run $script:run $script:state $PilotClock.Elapsed.TotalMilliseconds)){throw 'TerminalClosureFailure'}
    EvidenceGate
    ProcessingGate
    if($PilotClock.Elapsed.TotalMilliseconds -ge 720000){throw 'FinalClosureTimeBudget'}
    return @{status='SUCCESS_PENDING_CALLER';root=$root;terminal_sha256=(Get-P24R2Digest (Join-Path $root 'terminal.json'));consumed=$script:run.consumed;completed=$script:run.completed;processing_ms=$script:processingMs;polls=$script:polls;hash_usage=(Get-P24R2HashUsage);usage=(Get-P24Usage)}
}catch{
    if($null -ne $script:state){Set-P24Failure $script:run $script:state 'RunFailure' $_.Exception.Message}
    if($null -ne $script:run){Save-P24R2Failure $script:run $script:state}
    throw
}
