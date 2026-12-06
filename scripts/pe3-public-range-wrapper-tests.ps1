param([switch]$LegacyControls, [string]$Only='')
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$passed = 0; $failed = 0
$root = Join-Path ([IO.Path]::GetTempPath()) ('pe3-synthetic-' + [Guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($root)
$syntheticPids = [Collections.Generic.List[int]]::new()
function Assert($condition, [string]$message) { if (-not $condition) { throw $message } }
function Test([string]$name, [scriptblock]$body) {
    if ($Only -ne '' -and $name -notmatch $Only) { return }
    try { & $body; $script:passed++; Write-Output "PASS $name" }
    catch { $script:failed++; Write-Output "FAIL ${name}: $($_.Exception.Message)" }
}
function Reject([scriptblock]$body) {
    $rejected=$false; try { & $body | Out-Null } catch { $rejected=$true }
    Assert $rejected 'Expected rejection'
}
function Encoded([string]$code) { '-NoProfile -NonInteractive -EncodedCommand ' + [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($code)) }
function StartSyntheticChildCode([string]$arguments) {
    # Use direct CreateProcess through .NET; ShellExecute may involve an external
    # broker and is unsuitable for verifying inheritance of a process Job.
    '$si=New-Object Diagnostics.ProcessStartInfo; $si.FileName='''+(Join-Path $PSHOME 'powershell.exe').Replace("'","''")+'''; $si.Arguments='''+$arguments.Replace("'","''")+'''; $si.UseShellExecute=$false; $si.CreateNoWindow=$true; $p=[Diagnostics.Process]::Start($si); '
}
function RunSynthetic([string]$code, [string]$fault='', [int]$timeout=3000, [long]$cap=4096) {
    $output=Join-Path $root ([Guid]::NewGuid().ToString('N') + '.out')
    $result=[Pe3Safety.Core]::Run((Join-Path $PSHOME 'powershell.exe'), (Encoded $code), $root, $output, $timeout, 2000, $cap, $fault)
    if ($result.ProcessId -gt 0) { $syntheticPids.Add([int]$result.ProcessId) }
    $text=if (Test-Path -LiteralPath $output) { [IO.File]::ReadAllText($output) } else { '' }
    $observed=@()
    foreach ($match in [regex]::Matches($text,'SYNTHETIC_PID=(\d+)')) { $observed+=([int]$match.Groups[1].Value); $syntheticPids.Add([int]$match.Groups[1].Value) }
    [PSCustomObject]@{ Result=$result; Text=$text; Path=$output; DescendantPids=$observed }
}
function Clean($result) {
    Assert $result.CleanupConfirmed ('Cleanup unconfirmed: ' + ($result | ConvertTo-Json -Compress))
    Assert $result.RootExited 'Root exit unconfirmed'
    Assert ($result.ActiveAfter -eq 0) 'Job has remaining members'
    Assert $result.ReadersStopped 'Capture shutdown unconfirmed'
    Assert $result.OutputClosed 'Output stream not disposed'
    Assert $result.WatchdogStopped 'Watchdog shutdown unconfirmed'
}
try {
    if ($LegacyControls) {
        # Reproduce only the old mechanisms with disposable data; NEVER run the old draft.
        Test 'old directory primitive must reject an existing directory' {
            $path=Join-Path $root 'old'; [void][IO.Directory]::CreateDirectory($path)
            Reject { [IO.Directory]::CreateDirectory($path) }
        }
        Test 'old partial marker flag must recover conservatively' {
            $marker=Join-Path $root 'old-marker'; [IO.File]::WriteAllText($marker,'synthetic')
            $inMemoryConsumed=$false
            Assert ($inMemoryConsumed -or -not [IO.File]::Exists($marker)) 'Old flag falsely reports unconsumed after durable marker'
        }
        Test 'old capture must guarantee post-launch finally containment' {
            $old=[IO.File]::ReadAllText((Join-Path $PSScriptRoot '../target/pe3-task5f2-once.ps1'))
            Assert ($old.Contains('AssignProcessToJobObject') -and $old.Contains('TerminateJobObject')) 'Old capture has no whole-tree Job ownership or unconditional Job termination'
        }
    } else {
        $wrapper=Join-Path $PSScriptRoot 'pe3-public-range-once.ps1'
        if (Test-Path -LiteralPath $wrapper) { . $wrapper -Mode Library }
        Test 'native safety API exists' { Assert ($null -ne ('Pe3Safety.Core' -as [type])) 'Native safety implementation missing' }
        if ($null -ne ('Pe3Safety.Core' -as [type])) {
            Test 'first directory succeeds; existing directory/file rejected without overwrite' {
                $path=Join-Path $root 'exclusive'; $lease=[Pe3Safety.Core]::CreateDirectoryExclusive($path)
                try { Reject { [Pe3Safety.Core]::CreateDirectoryExclusive($path) }; Assert ([IO.Directory]::Exists($path)) 'Directory lost' }
                finally { $lease.Dispose() }
                $file=Join-Path $root 'file'; [IO.File]::WriteAllText($file,'preserve')
                Reject { [Pe3Safety.Core]::CreateDirectoryExclusive($file) }
                Assert ([IO.File]::ReadAllText($file) -eq 'preserve') 'Existing file modified'
            }
            Test 'directory lease rejects rename substitution while held' {
                $path=Join-Path $root 'locked'; $lease=[Pe3Safety.Core]::CreateDirectoryExclusive($path)
                try { Reject { [IO.Directory]::Move($path,($path+'-moved')) } } finally { $lease.Dispose() }
                Assert ([IO.Directory]::Exists($path)) 'Lease directory replaced'
            }
            Test 'concurrent creators yield exactly one winner' {
                $path=Join-Path $root 'race'
                $jobs=@(1..4 | ForEach-Object { Start-Job -ArgumentList $wrapper,$path -ScriptBlock {
                    param($library,$candidate); . $library -Mode Library
                    try { $lease=[Pe3Safety.Core]::CreateDirectoryExclusive($candidate); $lease.Dispose(); 'WIN' } catch { 'REJECT' }
                } })
                try {
                    $done=@($jobs | Wait-Job -Timeout 40)
                    Assert ($done.Count -eq 4) 'Concurrent probes exceeded bound'
                    $answers=@($jobs | Receive-Job -ErrorAction Stop)
                    Assert (@($answers | Where-Object { $_ -eq 'WIN' }).Count -eq 1) ('Winner count: ' + ($answers -join ','))
                    Assert (@($answers | Where-Object { $_ -eq 'REJECT' }).Count -eq 3) 'Missing rejection'
                } finally { $jobs | Stop-Job; $jobs | Remove-Job -Force }
            }
            Test 'junction ancestor and existing junction rejected' {
                $target=Join-Path $root 'junction-target'; [void][IO.Directory]::CreateDirectory($target)
                $junction=Join-Path $root 'junction'
                [void](New-Item -ItemType Junction -Path $junction -Target $target)
                Reject { [Pe3Safety.Core]::CreateDirectoryExclusive($junction) }
                Reject { [Pe3Safety.Core]::CreateDirectoryExclusive((Join-Path $junction 'child')) }
                Assert (-not [IO.Directory]::Exists((Join-Path $target 'child'))) 'Followed reparse point'
            }
            Test 'marker create-new refuses overwrite and duplicate invocation' {
                $marker=Join-Path $root 'marker'; New-Pe3Marker $marker 'synthetic-only'
                Reject { New-Pe3Marker $marker 'overwrite' }
                Assert ([IO.File]::ReadAllText($marker) -eq 'synthetic-only') 'Marker overwritten'
            }
            Test 'before marker NOT STARTED; after marker CONSUMPTION UNCERTAIN; invoked CONSUMED' {
                $marker=Join-Path $root 'state-marker'; $ledger=Join-Path $root 'state-ledger'
                Add-Pe3Ledger $ledger @{phase='PREPARED';synthetic=$true}
                Add-Pe3Ledger $ledger @{phase='REVIEWED';synthetic=$true}
                Assert ((Get-Pe3ConsumptionState $marker $ledger) -eq 'NOT STARTED') 'Wrong pre-marker state'
                New-Pe3Marker $marker 'synthetic-only'
                Assert ((Get-Pe3ConsumptionState $marker $ledger) -eq 'CONSUMPTION UNCERTAIN') 'False unconsumed'
                Add-Pe3Ledger $ledger @{phase='INVOKED';synthetic=$true}
                Assert ((Get-Pe3ConsumptionState $marker $ledger) -eq 'CONSUMED') 'Invoked state lost'
                Add-Pe3Ledger $ledger @{phase='TERMINAL';classification='FAILED'}
                Assert ((Get-Pe3ConsumptionState $marker $ledger) -eq 'CONSUMED') 'Terminal reset consumption'
                Reject { Add-Pe3Ledger $ledger @{phase='PREPARED'} }
            }
            Test 'partial and missing terminal records never imply unconsumed' {
                $marker=Join-Path $root 'partial-marker'; $ledger=Join-Path $root 'partial-ledger'
                New-Pe3Marker $marker 'synthetic-only'
                [IO.File]::WriteAllText($ledger,'{"phase":')
                Assert ((Get-Pe3ConsumptionState $marker $ledger) -eq 'CONSUMPTION UNCERTAIN') 'Partial evidence became unconsumed'
                Assert ((Get-Pe3ConsumptionState $marker ($ledger+'missing')) -eq 'CONSUMPTION UNCERTAIN') 'Missing ledger became unconsumed'
                Reject { Add-Pe3Ledger $ledger @{phase='TERMINAL'} }
                $empty=Join-Path $root 'empty-marker'; [IO.File]::WriteAllBytes($empty,[byte[]]@())
                Assert ((Get-Pe3ConsumptionState $empty ($ledger+'missing')) -eq 'CONSUMPTION UNCERTAIN') 'Interrupted marker write became unconsumed'
                $invoked=Join-Path $root 'invoked-ledger'
                Add-Pe3Ledger $invoked @{phase='INVOKED';synthetic=$true}
                [IO.File]::AppendAllText($invoked,'{"phase":"TERMINAL"')
                Assert ((Get-Pe3ConsumptionState $empty $invoked) -eq 'CONSUMED') 'Truncated terminal reset durable invocation'
                Assert ((Get-Pe3ConsumptionState ($empty+'absent') $invoked) -eq 'CONSUMED') 'Missing marker reset durable invocation'
            }
            Test 'synthetic success captures both streams and numeric exit' {
                $run=RunSynthetic '[Console]::Out.WriteLine("hello"); [Console]::Error.WriteLine("stderr"); exit 0'
                Clean $run.Result; Assert $run.Result.Success 'Not successful'; Assert ($run.Result.ExitCode -eq 0) 'Wrong exit'
                Assert ($run.Text.Contains('hello') -and $run.Text.Contains('stderr')) 'Missing stream'
                Assert ($run.Result.RawBytes -eq (Get-Item -LiteralPath $run.Path).Length) 'Byte count mismatch'
            }
            Test 'nonzero exit is preserved without success' {
                $run=RunSynthetic 'exit 42'
                Clean $run.Result; Assert (-not $run.Result.Success) 'Nonzero exit accepted'; Assert ($run.Result.ExitCode -eq 42) 'Numeric exit lost'
            }
            Test 'timeout cleans synthetic child and grandchild including inherited pipes' {
                $childFile=Join-Path $root 'child.pid'; $grandFile=Join-Path $root 'grandchild.pid'
                $grand=Encoded ("[IO.File]::WriteAllText('"+$grandFile.Replace("'","''")+"',[string]"+'$PID); Start-Sleep -Seconds 30')
                $child=Encoded ("[IO.File]::WriteAllText('"+$childFile.Replace("'","''")+"',[string]"+'$PID); '+(StartSyntheticChildCode $grand)+'Start-Sleep -Seconds 30')
                $code=(StartSyntheticChildCode $child)+'[Console]::Out.WriteLine("SYNTHETIC_PID="+$p.Id); Start-Sleep -Seconds 30'
                $run=RunSynthetic $code '' 4000
                Assert ([IO.File]::Exists($childFile) -and [IO.File]::Exists($grandFile)) ('This run did not establish both generation handshakes; output='+$run.Text+'; child='+[IO.File]::Exists($childFile)+'; grandchild='+[IO.File]::Exists($grandFile))
                $generationPids=@([int][IO.File]::ReadAllText($childFile),[int][IO.File]::ReadAllText($grandFile))
                Assert (@($generationPids | Select-Object -Unique).Count -eq 2) 'Generation PIDs not distinct'
                foreach ($generationPid in $generationPids) { $syntheticPids.Add($generationPid); Assert ($null -eq (Get-Process -Id $generationPid -ErrorAction SilentlyContinue)) 'Synthetic descendant survived' }
                Clean $run.Result; Assert $run.Result.TimedOut 'Timeout not recorded'; Assert (-not $run.Result.Success) 'False timeout success'
                Write-Output ('DESCENDANT_GENERATIONS_CONFIRMED_GONE='+($generationPids -join ','))
            }
            foreach ($fault in @('after-launch','capture-failure','reader-block')) {
                Test "fault $fault always cleans process and reader" {
                    $run=RunSynthetic '[Console]::Out.WriteLine("alive"); Start-Sleep -Seconds 30' $fault 1000
                    Assert $run.Result.Started 'Post-launch fault did not launch synthetic process'
                    Clean $run.Result; Assert (-not $run.Result.Success) 'Fault published SUCCESS'
                    Assert ($run.Result.ElapsedMs -lt 6000) 'Cleanup exceeded test bound'
                }
            }
            foreach ($fault in @('watchdog-start','flush-failure')) {
                Test "cleanup operation failure $fault cannot skip remaining disposal" {
                    $run=RunSynthetic 'Start-Sleep -Seconds 30' $fault 1000
                    Clean $run.Result; Assert (-not $run.Result.Success) 'Cleanup fault accepted'
                    Assert $run.Result.Started 'Expected contained synthetic process'
                }
            }
            Test 'unacknowledged watchdog keeps an independently owned Job handle' {
                $text=[IO.File]::ReadAllText($wrapper)
                Assert ($text.Contains('DuplicateHandle')) 'Live watchdog can retain a recycled raw Job handle'
                $run=RunSynthetic 'Start-Sleep -Seconds 30' 'watchdog-delayed' 1000
                Assert $run.Result.Started 'Expected actual contained process'
                Assert (-not $run.Result.Success -and -not $run.Result.CleanupConfirmed) 'Missing watchdog acknowledgement accepted'
                $bound=[Diagnostics.Stopwatch]::StartNew()
                while ([Pe3Safety.Core]::PendingWatchdogs -ne 0 -and $bound.ElapsedMilliseconds -lt 2000) { Start-Sleep -Milliseconds 10 }
                Assert ([Pe3Safety.Core]::PendingWatchdogs -eq 0) 'Synthetic watchdog still running'
                Assert ($run.Result.RootExited -and $run.Result.ActiveAfter -eq 0 -and $run.Result.ReadersStopped -and $run.Result.OutputClosed) 'Remaining cleanup skipped'
            }
            Test 'root exit with living descendant cannot produce success' {
                $child=Encoded 'Start-Sleep -Seconds 30'
                $run=RunSynthetic ((StartSyntheticChildCode $child)+'[Console]::Out.WriteLine("SYNTHETIC_PID="+$p.Id); exit 0') '' 2500
                Assert ($run.DescendantPids.Count -eq 1) ('No actual descendant PID; text='+$run.Text+'; result='+($run.Result | ConvertTo-Json -Compress))
                Assert ($run.Result.ExitCode -eq 0) 'Root did not exit successfully before descendant timeout'
                Clean $run.Result; Assert (-not $run.Result.Success) 'Living descendant accepted'
                Assert $run.Result.TimedOut 'Descendant was not bounded by watchdog'
            }
            Test 'output overflow is bounded and cleans process' {
                $run=RunSynthetic 'while($true){[Console]::Out.WriteLine(("x"*512))}' '' 3000 1024
                Clean $run.Result; Assert $run.Result.Overflow 'No overflow recorded'; Assert (-not $run.Result.Success) 'Overflow success'
                Assert ($run.Result.RetainedBytes -le 1024) 'Capture cap exceeded'
                Assert ((Get-Item -LiteralPath $run.Path).Length -le 1024) 'Disk cap exceeded'
            }
            foreach ($fault in @('orphan-report','cleanup-report')) {
                Test "$fault prevents false success" {
                    $run=RunSynthetic 'exit 0' $fault
                    Assert (-not $run.Result.Success) 'Unconfirmed cleanup accepted'
                    Assert (-not $run.Result.CleanupConfirmed) 'Missing conservative cleanup status'
                }
            }
            Test 'all observed synthetic processes are gone' {
                Assert ([Pe3Safety.Core]::PendingWatchdogs -eq 0) 'A synthetic watchdog remains'
                foreach ($idValue in $syntheticPids) { Assert ($null -eq (Get-Process -Id $idValue -ErrorAction SilentlyContinue)) ("Synthetic orphan PID=$idValue") }
                Write-Output ('CONFIRMED_GONE_PIDS=' + ($syntheticPids -join ','))
            }
            Test 'default entry is inert and future guards retain exact literal identities' {
                & $wrapper | Out-Null
                $text=[IO.File]::ReadAllText($wrapper)
                Assert ($text.Contains("Local\TheStudyPe3EquitySupervisor")) 'Wrong shared mutex literal'
                Assert ($text.Contains("'target\release\'")) 'Wrong release-path literal'
                Assert ($text.Contains("Replace('\','/')")) 'Wrong Git path normalization'
                Assert ($text.Contains("TrimEnd('\')")) 'Wrong checkout path normalization'
                Assert ($text.Contains('pe3_public_range_supervisor -- --ignored --exact --nocapture --test-threads=1')) 'Wrong sole selector'
                Assert (-not $text.Contains('EXECUTE-ONE-PE3-PUBLIC-RANGE-B')) 'Reusable authorization embedded'
                Assert ($text.Contains('$FutureOwnerApproval') -and $text.Contains('$ReviewedSourceIdentity') -and $text.Contains('$ApprovedExecutableSha256')) 'Missing future gates'
                Assert ($text.Contains('if ($executionEnvironmentOwned)')) 'Cleanup must preserve pre-existing caller variables on denied preflight'
            }
        }
    }
} finally {
    # Delete only this suite's resolved unique temporary root; junction removal never traverses target.
    $full=[IO.Path]::GetFullPath($root); $temp=[IO.Path]::GetFullPath([IO.Path]::GetTempPath())
    if (-not $full.StartsWith($temp,[StringComparison]::OrdinalIgnoreCase) -or (Split-Path $full -Leaf) -notmatch '^pe3-synthetic-[0-9a-f]{32}$') { throw 'Unsafe synthetic cleanup path' }
    if (Test-Path -LiteralPath (Join-Path $full 'junction')) { [IO.Directory]::Delete((Join-Path $full 'junction')) }
    Remove-Item -LiteralPath $full -Recurse -Force
}
Write-Output "SYNTHETIC_RESULTS passed=$passed failed=$failed"
if ($failed -ne 0) { exit 1 }; exit 0
