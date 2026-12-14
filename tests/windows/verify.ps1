# Checks to run on a real Windows, as administrator:
# extraction, runner script, lists, registry values of the catalogue, policies.
# ASCII only (PowerShell 5.1).

param(
    # The catalogue as JSON, written by: cargo run --example catalogue
    [Parameter(Mandatory = $true)][string]$Export
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$runner = Join-Path $root 'src\runner.ps1'
$Export = (Resolve-Path $Export).Path
$work = Join-Path $env:TEMP ("autounattend-" + [Guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $work
$script:Failed = New-Object System.Collections.Generic.List[string]

function Check([bool]$Condition, [string]$Text) {
    if ($Condition) { Write-Host "  ok     $Text" }
    else { Write-Host "  FAILED $Text"; $script:Failed.Add($Text) }
}

function Title([string]$Text) { Write-Host ""; Write-Host "== $Text ==" }

# Starts a program with exactly this command line, the way Windows Setup does.
function Invoke-CommandLine([string]$Line) {
    $program, $arguments = $Line -split ' ', 2
    $start = New-Object System.Diagnostics.ProcessStartInfo
    $start.FileName = $program
    $start.Arguments = $arguments
    $start.UseShellExecute = $false
    $process = [System.Diagnostics.Process]::Start($start)
    $process.WaitForExit()
    return $process.ExitCode
}

function Invoke-Runner([string]$Phase, [string]$Manifest, [string]$Log, [string]$Hive, [string]$Dir) {
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $runner -Phase $Phase -Manifest $Manifest -Log $Log `
        -ScriptDir $Dir -DefaultHive $Hive -UserRoot 'AutounattendTestHive'
    return $LASTEXITCODE
}

# Runs the runner script as the SYSTEM account, as in the specialize pass.
function Invoke-RunnerAsSystem([string]$Manifest, [string]$Log, [string]$Hive, [string]$Dir) {
    $arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$runner`" -Phase System -Manifest `"$Manifest`" -Log `"$Log`" -ScriptDir `"$Dir`" -DefaultHive `"$Hive`" -UserRoot AutounattendTestHive"
    $action = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument $arguments
    $principal = New-ScheduledTaskPrincipal -UserId 'SYSTEM' -RunLevel Highest
    $null = Register-ScheduledTask -TaskPath '\AutounattendTest\' -TaskName 'AsSystem' -Action $action -Principal $principal -Force
    Start-ScheduledTask -TaskPath '\AutounattendTest\' -TaskName 'AsSystem'
    $done = $false
    for ($try = 0; $try -lt 120 -and -not $done; $try++) {
        Start-Sleep -Seconds 2
        $ended = (Test-Path $Log) -and (@(Get-Content -LiteralPath $Log -Encoding UTF8 | Where-Object { $_ -match 'end of phase' }).Count -gt 0)
        $state = (Get-ScheduledTask -TaskPath '\AutounattendTest\' -TaskName 'AsSystem').State
        $done = $ended -and $state -ne 'Running'
    }
    Unregister-ScheduledTask -TaskPath '\AutounattendTest\' -TaskName 'AsSystem' -Confirm:$false
    return $done
}

function Write-Json($Value, [string]$Path) {
    $json = $Value | ConvertTo-Json -Depth 12
    [IO.File]::WriteAllText($Path, $json, (New-Object Text.UTF8Encoding($false)))
}

# An empty user hive, standing in for the default profile.
function New-TestHive([string]$Path) {
    $null = & reg.exe add 'HKCU\Software\AutounattendTestSeed' /v Seed /t REG_DWORD /d 1 /f
    $null = & reg.exe save 'HKCU\Software\AutounattendTestSeed' $Path /y
    $null = & reg.exe delete 'HKCU\Software\AutounattendTestSeed' /f
    if (-not (Test-Path $Path)) { throw "the test hive could not be created" }
}

$eAcute = [string][char]0xE9

# 1. Extraction

Title 'Extraction of the embedded files'
# The reference file: the Rust tests guarantee it is what the library generates.
$answer = Join-Path $root 'tests\data\full.xml'

$xml = [xml]::new()
$xml.Load($answer)
$specialize = $xml.unattend.settings | Where-Object { $_.pass -eq 'specialize' }
$deployment = $specialize.component | Where-Object { $_.name -eq 'Microsoft-Windows-Deployment' }
$commands = @($deployment.RunSynchronous.RunSynchronousCommand)
$extract = ($commands | Where-Object { $_.Order -eq '1' }).Path
Check ($extract.Length -le 259) "the extraction command is $($extract.Length) characters long (259 at most)"

$panther = 'C:\Windows\Panther'
$target = Join-Path $panther 'unattend.xml'
$backup = Join-Path $work 'unattend.backup.xml'
$null = New-Item -ItemType Directory -Path $panther -Force
$hadOne = Test-Path $target
if ($hadOne) { Copy-Item $target $backup -Force }
$scripts = 'C:\Windows\Setup\Scripts'
Remove-Item (Join-Path $scripts 'Autounattend.*') -Force -ErrorAction SilentlyContinue
try {
    Copy-Item $answer $target -Force
    $code = Invoke-CommandLine $extract
    Check ($code -eq 0) "the extraction command exits with code 0"
}
finally {
    if ($hadOne) { Copy-Item $backup $target -Force } else { Remove-Item $target -Force -ErrorAction SilentlyContinue }
}

$extracted = Join-Path $scripts 'Autounattend.ps1'
$list = Join-Path $scripts 'Autounattend.json'
Check (Test-Path $extracted) 'Autounattend.ps1 is extracted'
Check (Test-Path $list) 'Autounattend.json is extracted'
if ((Test-Path $extracted) -and (Test-Path $list)) {
    $same = (Get-FileHash $extracted).Hash -eq (Get-FileHash $runner).Hash
    Check $same 'the extracted script is byte for byte the one in the sources'
    $errors = $null
    $null = [System.Management.Automation.Language.Parser]::ParseFile($extracted, [ref]$null, [ref]$errors)
    Check ($errors.Count -eq 0) "Windows PowerShell parses the extracted script without a syntax error"
    $read = Get-Content -LiteralPath $list -Raw -Encoding UTF8 | ConvertFrom-Json
    Check (@($read.rows).Count -gt 0) "the extracted list parses and holds $(@($read.rows).Count) rows"
    $withAccent = @($read.firstLogonScripts)[0].content
    Check ($withAccent -like "*Install$eAcute < & > avec succ*") 'accents and the characters < & > come out intact'
}
Remove-Item (Join-Path $scripts 'Autounattend.*') -Force -ErrorAction SilentlyContinue

# The script started the way Setup starts it: no path given, everything is derived from its location.
Title 'Runner started without paths, as during setup'
$bare = Join-Path $work 'no-path'
$null = New-Item -ItemType Directory -Path $bare
Copy-Item $runner (Join-Path $bare 'Autounattend.ps1')
$bareKey = 'SOFTWARE\AutounattendTestNoPath'
Write-Json @{
    rows = @(@{ id = 'no-path'; label = 'No path'; effects = @(@{ kind = 'reg'; hive = 'machine'; key = $bareKey; name = 'Done'; value = @{ type = 'dword'; data = 1 } }) })
    systemScripts = @(); programs = @(); firstLogonScripts = @()
} (Join-Path $bare 'Autounattend.json')
$bareRunner = Join-Path $bare 'Autounattend.ps1'
$code = Invoke-CommandLine "powershell.exe -NoProfile -ExecutionPolicy Bypass -File $bareRunner -Phase System"
Check ($code -eq 0) 'System phase without paths: code 0'
Check (Test-Path (Join-Path $bare 'Autounattend.log')) 'the log is written next to the script'
Check ((Get-ItemProperty -LiteralPath "HKLM:\$bareKey" -ErrorAction SilentlyContinue).Done -eq 1) 'the list next to the script is applied'
$code = Invoke-CommandLine "powershell.exe -NoProfile -ExecutionPolicy Bypass -File $bareRunner -Phase FirstLogon"
Check ($code -eq 0) 'FirstLogon phase without paths: code 0'
$null = & reg.exe delete "HKLM\$bareKey" /f

# 2. The runner script

Title 'Runner on a test list'
$hive = Join-Path $work 'profile.dat'
New-TestHive $hive
$machineKey = 'SOFTWARE\AutounattendTest'
$null = & reg.exe add "HKLM\$machineKey" /v ToRemove /t REG_SZ /d x /f
$null = & sc.exe create AutounattendTestSvc binPath= 'C:\Windows\System32\cmd.exe /c exit' start= demand
$action = New-ScheduledTaskAction -Execute 'cmd.exe' -Argument '/c exit'
$null = Register-ScheduledTask -TaskPath '\AutounattendTest\' -TaskName 'Removed' -Action $action -Force
$null = Register-ScheduledTask -TaskPath '\AutounattendTest\' -TaskName 'Disabled' -Action $action -Force

function Reg($hiveName, $key, $name, $type, $data) {
    $value = @{ type = $type }
    if ($type -ne 'absent') { $value.data = $data }
    return @{ kind = 'reg'; hive = $hiveName; key = $key; name = $name; value = $value }
}

$scriptMarker = Join-Path $work 'marker-ps1.txt'
$cmdMarker = Join-Path $work 'marker-cmd.txt'
$manifest = @{
    rows = @(
        @{ id = 'machine-registry'; label = "Machine registry, caf$eAcute"; effects = @(
                (Reg 'machine' $machineKey 'Number' 'dword' 1),
                (Reg 'machine' $machineKey 'Large' 'dword' 4294967295),
                (Reg 'machine' "$machineKey\Sub\Key" 'Text' 'sz' "caf$eAcute au lait"),
                (Reg 'machine' $machineKey 'Bytes' 'binary' @(1, 2, 255))
            )
        },
        @{ id = 'absent-registry'; label = 'Removed value'; effects = @(
                (Reg 'machine' $machineKey 'ToRemove' 'absent' $null),
                (Reg 'machine' $machineKey 'NeverExisted' 'absent' $null),
                (Reg 'machine' 'SOFTWARE\AutounattendTestMissingKey' 'Nothing' 'absent' $null)
            )
        },
        @{ id = 'user-registry'; label = 'Default profile'; effects = @(
                (Reg 'user' 'Software\AutounattendTest\Sub' 'Number' 'dword' 7),
                (Reg 'user' 'Software\AutounattendTest' 'Text' 'sz' 'profile')
            )
        },
        @{ id = 'service'; label = 'Service'; effects = @(@{ kind = 'service'; name = 'AutounattendTestSvc'; start = 'disabled' }) },
        @{ id = 'partial-failure'; label = 'One state fails, the next one passes'; effects = @(
                @{ kind = 'service'; name = 'AutounattendMissingService'; start = 'disabled' },
                (Reg 'machine' $machineKey 'AfterFailure' 'dword' 1)
            )
        },
        @{ id = 'tasks'; label = 'Tasks'; effects = @(
                @{ kind = 'task'; path = '\AutounattendTest\'; name = 'Removed'; state = 'absent' },
                @{ kind = 'task'; path = '\AutounattendTest\'; name = 'Disabled'; state = 'disabled' },
                @{ kind = 'task'; path = '\AutounattendTest\'; name = 'AlreadyAbsent'; state = 'absent' }
            )
        },
        @{ id = 'already-absent'; label = 'App and capability already absent'; effects = @(
                @{ kind = 'appx'; name = 'Autounattend.MissingApp' },
                @{ kind = 'capability'; name = 'Autounattend.MissingCapability' }
            )
        },
        @{ id = 'command'; label = 'Successful command'; effects = @(@{ kind = 'run'; file = 'cmd.exe'; args = @('/c', 'exit', '0') }) },
        @{ id = 'failing-command'; label = 'Failing command'; effects = @(@{ kind = 'run'; file = 'cmd.exe'; args = @('/c', 'exit', '3') }) },
        @{ id = 'next'; label = 'Row after a failure'; effects = @((Reg 'machine' $machineKey 'Next' 'dword' 1)) }
    )
    systemScripts = @(
        @{ name = 'test-ps1'; kind = 'ps1'; content = "Set-Content -LiteralPath '$scriptMarker' -Value 'cr$($eAcute)$($eAcute)' -Encoding UTF8`n" },
        @{ name = 'test-cmd'; kind = 'cmd'; content = "@echo off`necho done> `"$cmdMarker`"`n" },
        @{ name = 'test-reg'; kind = 'reg'; content = "[HKEY_LOCAL_MACHINE\$machineKey]`n`"FromFile`"=dword:00000005`n" },
        @{ name = 'test-failure'; kind = 'cmd'; content = "exit /b 4`n" }
    )
    programs = @()
    firstLogonScripts = @(@{ name = 'test-logon'; kind = 'ps1'; content = "Set-Content -LiteralPath '$scriptMarker.session' -Value 'ok'`n" })
}
$manifestPath = Join-Path $work 'list.json'
$log = Join-Path $work 'run.log'
Write-Json $manifest $manifestPath

$code = Invoke-Runner 'System' $manifestPath $log $hive $work
Check ($code -eq 0) 'the script exits with code 0 even when states fail'
$journal = Get-Content -LiteralPath $log -Encoding UTF8
$journal | ForEach-Object { Write-Host "    | $_" }

$machine = Get-ItemProperty -LiteralPath "HKLM:\$machineKey"
Check ($machine.Number -eq 1) 'number written to the machine registry'
$big = [Microsoft.Win32.Registry]::GetValue("HKEY_LOCAL_MACHINE\$machineKey", 'Large', 0)
Check ([BitConverter]::ToUInt32([BitConverter]::GetBytes([int]$big), 0) -eq 4294967295) 'large number written on its 32 bits'
Check ((Get-ItemProperty -LiteralPath "HKLM:\$machineKey\Sub\Key").Text -eq "caf$eAcute au lait") 'accented text written, keys created on the way'
Check ((($machine.Bytes) -join ',') -eq '1,2,255') 'bytes written'
Check ($null -eq $machine.ToRemove) 'existing value removed'
Check ($machine.AfterFailure -eq 1) 'after a failed state, the other states of the row are applied'
Check ($machine.Next -eq 1) 'after a failed row, the following rows are applied'
Check ($machine.FromFile -eq 5) 'user registry file imported'

$null = & reg.exe load 'HKU\AutounattendCheck' $hive 2>&1
Check ($LASTEXITCODE -eq 0) 'the default profile was unloaded by the script (it loads again)'
if ($LASTEXITCODE -eq 0) {
    $user = Get-ItemProperty -LiteralPath 'Registry::HKEY_USERS\AutounattendCheck\Software\AutounattendTest'
    $sub = Get-ItemProperty -LiteralPath 'Registry::HKEY_USERS\AutounattendCheck\Software\AutounattendTest\Sub'
    Check ($user.Text -eq 'profile' -and $sub.Number -eq 7) 'values written to the default profile'
    $once = [string][Microsoft.Win32.Registry]::GetValue('HKEY_USERS\AutounattendCheck\Software\Microsoft\Windows\CurrentVersion\RunOnce', 'Autounattend', '')
    Check (($once -like '*-Phase User') -and ($once -like "*`"$runner`"*")) "the default profile registers the reapply step for every new account: $once"
    Remove-Variable user, sub
    [GC]::Collect(); [GC]::WaitForPendingFinalizers()
    $null = & reg.exe unload 'HKU\AutounattendCheck' 2>&1
}

$start = (Get-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Services\AutounattendTestSvc').Start
Check ($start -eq 4) 'service set to disabled'
Check ($null -eq (Get-ScheduledTask -TaskPath '\AutounattendTest\' -TaskName 'Removed' -ErrorAction SilentlyContinue)) 'task removed'
$disabled = Get-ScheduledTask -TaskPath '\AutounattendTest\' -TaskName 'Disabled' -ErrorAction SilentlyContinue
Check ($disabled -and $disabled.State -eq 'Disabled') 'task disabled'
Check ((Test-Path $scriptMarker) -and ((Get-Content $scriptMarker -Encoding UTF8) -eq "cr$($eAcute)$($eAcute)")) 'user PowerShell script run, accents intact'
Check (Test-Path $cmdMarker) 'user batch file run'

$ok = @($journal | Where-Object { $_ -match ' OK ' }).Count
$ko = @($journal | Where-Object { $_ -match ' FAILED ' }).Count
Check ($ko -eq 3) "3 failures logged (state, command, script): $ko found"
Check ($ok -eq 12) "12 successes logged: $ok found"
Check (@($journal | Where-Object { $_ -match 'partial-failure.*AutounattendMissingService' }).Count -eq 1) 'the log names the failed row and state'
Check ($journal[-1] -match '3 failure') 'the last log line gives the total'

$code = Invoke-Runner 'FirstLogon' $manifestPath $log $hive $work
Check ($code -eq 0 -and (Test-Path "$scriptMarker.session")) 'first logon phase: script run'

# What Windows settles at the restart is read again at first logon, against the real state of this Windows.
Title 'Features, components and apps read again at first logon'
$features = @(Get-WindowsOptionalFeature -Online)
$on = @($features | Where-Object { $_.State -eq 'Enabled' })[0].FeatureName
$off = @($features | Where-Object { $_.State -like 'Disabled*' })[0].FeatureName
$installed = @(Get-WindowsCapability -Online | Where-Object { $_.State -eq 'Installed' })[0].Name
$given = @(Get-AppxProvisionedPackage -Online | ForEach-Object { $_.DisplayName })[0]
Write-Host "  on this Windows: feature on $on, feature off $off, component $installed, app $given"
function Feature($name, $enabled) { return @{ kind = 'feature'; name = $name; enabled = $enabled } }
$checkRows = @(
    @{ id = 'held-on'; label = 'Feature on, wanted on'; effects = @((Feature $on $true)) },
    @{ id = 'held-off'; label = 'Feature off, wanted off'; effects = @((Feature $off $false)) },
    @{ id = 'undone-on'; label = 'Feature off, wanted on'; effects = @((Feature $off $true)) },
    @{ id = 'undone-off'; label = 'Feature on, wanted off'; effects = @((Feature $on $false)) },
    @{ id = 'unknown-on'; label = 'Unknown feature, wanted on'; effects = @((Feature 'Autounattend-MissingFeature' $true)) },
    @{ id = 'unknown-off'; label = 'Unknown feature, wanted off'; effects = @((Feature 'Autounattend-MissingFeature' $false)) },
    @{ id = 'left-component'; label = 'Component still installed'; effects = @(@{ kind = 'capability'; name = ($installed -split '~')[0] }) },
    @{ id = 'absent'; label = 'App and component absent'; effects = @(
            @{ kind = 'appx'; name = 'Autounattend.MissingApp' },
            @{ kind = 'capability'; name = 'Autounattend.MissingCapability' }
        )
    },
    @{ id = 'registry-only'; label = 'Not read again'; effects = @((Reg 'machine' 'SOFTWARE\AutounattendTest' 'Number' 'dword' 1)) }
)
$expected = @('undone-on', 'undone-off', 'unknown-on', 'left-component')
if ($given) {
    $checkRows += @{ id = 'left-app'; label = 'App still given to new accounts'; effects = @(@{ kind = 'appx'; name = $given }) }
    $expected += 'left-app'
}
$checkManifest = Join-Path $work 'check.json'
$checkLog = Join-Path $work 'check.log'
Write-Json @{ rows = $checkRows; systemScripts = @(); programs = @('Autounattend.Missing.Program'); firstLogonScripts = @() } $checkManifest
& powershell.exe -NoProfile -ExecutionPolicy Bypass -File $runner -Phase FirstLogon -Manifest $checkManifest -Log $checkLog `
    -ScriptDir $work -WingetTries 1
Check ($LASTEXITCODE -eq 0) 'first logon phase with settings to read again: code 0'
$checkJournal = @(Get-Content -LiteralPath $checkLog -Encoding UTF8)
$checkJournal | ForEach-Object { Write-Host "    | $_" }
$undone = @($checkJournal | Where-Object { $_ -match ' FAILED +(\S+) \[.*after the restart' } | ForEach-Object { $Matches[1] })
Check ((($undone | Sort-Object) -join ',') -eq (($expected | Sort-Object) -join ',')) "the log names what is not in place, and only that: $($undone -join ', ')"
$counted = $checkRows.Count - 1
Check (@($checkJournal | Where-Object { $_ -match "checked after the restart: $counted setting\(s\), $($expected.Count) not in place" }).Count -eq 1) "the log counts $counted settings read again, $($expected.Count) not in place"
# With winget on this Windows the unknown program fails; without it, winget is asked for once and not found.
Check (@($checkJournal | Where-Object { $_ -match ' FAILED +(program Autounattend\.Missing\.Program|winget not found)' }).Count -eq 1) 'the unknown program is logged as a failure'
Check ($checkJournal[-1] -match "end of phase FirstLogon : $($expected.Count + 1) failure") 'the last log line counts what is not in place and the program'

# One user value and one machine value undone by hand.
Title 'User values reset in the session'
$null = & reg.exe load 'HKU\AutounattendCheck' $hive
$null = & reg.exe add "HKLM\$machineKey" /v Number /t REG_DWORD /d 9 /f
$null = & reg.exe add 'HKU\AutounattendCheck\Software\AutounattendTest' /v Text /t REG_SZ /d other /f

# The User phase resets, in the session registry, the user values that moved.
& powershell.exe -NoProfile -ExecutionPolicy Bypass -File $runner -Phase User -Manifest $manifestPath -Log $log `
    -ScriptDir $work -SessionRoot 'HKEY_USERS\AutounattendCheck'
Check ($LASTEXITCODE -eq 0) 'User phase: code 0'
$again = [Microsoft.Win32.Registry]::GetValue('HKEY_USERS\AutounattendCheck\Software\AutounattendTest', 'Text', '')
Check ($again -eq 'profile') "User phase: the undone user value is reset ($again)"
$machineAgain = [Microsoft.Win32.Registry]::GetValue("HKEY_LOCAL_MACHINE\$machineKey", 'Number', 0)
Check ($machineAgain -eq 9) 'User phase: machine values are left alone'
$last = @(Get-Content -LiteralPath $log -Encoding UTF8)[-1]
Check ($last -match 'phase User .*: 1 value\(s\) reset, 0 failure') "User phase: the log counts what was reset: $last"
# Run again, it finds nothing left to reset.
& powershell.exe -NoProfile -ExecutionPolicy Bypass -File $runner -Phase User -Manifest $manifestPath -Log $log `
    -ScriptDir $work -SessionRoot 'HKEY_USERS\AutounattendCheck'
$last = @(Get-Content -LiteralPath $log -Encoding UTF8)[-1]
Check ($last -match 'phase User .*: 0 value\(s\) reset, 0 failure') "User phase: run again, it changes nothing: $last"
[GC]::Collect(); [GC]::WaitForPendingFinalizers()
$null = & reg.exe unload 'HKU\AutounattendCheck'

$null = & sc.exe delete AutounattendTestSvc
Unregister-ScheduledTask -TaskPath '\AutounattendTest\' -TaskName 'Disabled' -Confirm:$false -ErrorAction SilentlyContinue
$null = & reg.exe delete "HKLM\$machineKey" /f

# 3. The lists

Title 'Built-in lists'
$catalogue = Get-Content -LiteralPath $Export -Raw -Encoding UTF8 | ConvertFrom-Json
$zones = [TimeZoneInfo]::GetSystemTimeZones() | ForEach-Object { $_.Id }
$missing = @($catalogue.timeZones | Where-Object { $zones -notcontains $_.id } | ForEach-Object { $_.id })
Check ($missing.Count -eq 0) "the $(@($catalogue.timeZones).Count) time zones exist on this Windows. Missing: $($missing -join ', ')"

$missing = @()
foreach ($keyboard in $catalogue.keyboards) {
    $language, $layout = $keyboard.id -split ':'
    $known = Test-Path -LiteralPath "HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts\$layout"
    $culture = $null
    try { $culture = [Globalization.CultureInfo]::GetCultureInfo([Convert]::ToInt32($language, 16)) } catch { }
    if (-not $known -or -not $culture) { $missing += "$($keyboard.id) ($($keyboard.label.en))" }
}
Check ($missing.Count -eq 0) "the $(@($catalogue.keyboards).Count) keyboards exist on this Windows. Missing: $($missing -join ', ')"

$missing = @()
foreach ($language in $catalogue.languages) {
    try {
        $culture = [Globalization.CultureInfo]::GetCultureInfo($language.id)
        if ($culture.LCID -eq 4096) { $missing += $language.id }
    }
    catch { $missing += $language.id }
}
Check ($missing.Count -eq 0) "the $(@($catalogue.languages).Count) languages are known to this Windows. Unknown: $($missing -join ', ')"

# 4. Every registry value of the catalogue

Title 'Registry values of the catalogue'
$rows = @()
foreach ($row in $catalogue.rows) {
    foreach ($position in $row.positions) {
        $effects = @($position.effects | Where-Object { $_.kind -eq 'reg' })
        if ($effects.Count -gt 0) { $rows += @{ id = "$($row.id)=$($position.id)"; label = $row.id; effects = $effects } }
    }
}
$allHive = Join-Path $work 'profile-catalogue.dat'
New-TestHive $allHive
$allManifest = Join-Path $work 'catalogue.json'
$allLog = Join-Path $work 'catalogue.log'
Write-Json @{ rows = $rows; systemScripts = @(); programs = @(); firstLogonScripts = @() } $allManifest
$finished = Invoke-RunnerAsSystem $allManifest $allLog $allHive $work
Check $finished 'the runner, started as SYSTEM, runs to the end'
$allJournal = @(Get-Content -LiteralPath $allLog -Encoding UTF8)
$refused = @($allJournal | Where-Object { $_ -match ' FAILED ' })
# One line per row, plus the one that registers the reapply step in the default profile.
$written = @($allJournal | Where-Object { $_ -match ' OK ' -and $_ -notmatch 'per-user settings reapplied' })
Check (@($allJournal | Where-Object { $_ -match ' OK +per-user settings reapplied' }).Count -eq 1) 'as SYSTEM, the reapply step is registered in the default profile'
$refused | ForEach-Object { Write-Host "    | $_" }
Check ($refused.Count -eq 0 -and $written.Count -eq $rows.Count) "as SYSTEM, the $($rows.Count) positions with registry values are written without error ($($written.Count) written, $($refused.Count) failed)"

# 5. Microsoft policies (information only)

Title 'Official policies (information only)'
$known = New-Object 'System.Collections.Generic.HashSet[string]'
foreach ($file in Get-ChildItem 'C:\Windows\PolicyDefinitions\*.admx') {
    try { $admx = [xml](Get-Content -LiteralPath $file.FullName -Raw) } catch { continue }
    foreach ($policy in @($admx.policyDefinitions.policies.policy)) {
        if (-not $policy) { continue }
        $policyKey = [string]$policy.key
        if ($policy.valueName) { $null = $known.Add(("$policyKey|$($policy.valueName)").ToLower()) }
        if ($policy.elements) {
            foreach ($element in $policy.elements.ChildNodes) {
                if ($element.NodeType -ne 'Element' -or -not $element.valueName) { continue }
                $elementKey = if ($element.key) { [string]$element.key } else { $policyKey }
                $null = $known.Add(("$elementKey|$($element.valueName)").ToLower())
            }
        }
    }
}
Write-Host "  $($known.Count) policy values read from C:\Windows\PolicyDefinitions"
$found = 0
$absent = @()
foreach ($row in $catalogue.rows | Where-Object { $_.source -eq 'policy' }) {
    $values = @($row.positions | ForEach-Object { $_.effects } | Where-Object { $_.kind -eq 'reg' } | ForEach-Object { "$($_.key)|$($_.name)".ToLower() } | Sort-Object -Unique)
    foreach ($value in $values) {
        if ($known.Contains($value)) { $found++ } else { $absent += "$($row.id): $value" }
    }
}
Write-Host "  $found row values found in Microsoft policies, $($absent.Count) not found:"
$absent | ForEach-Object { Write-Host "    - $_" }

Title 'Catalogue services and tasks present on this Windows (information only)'
$services = @($catalogue.rows | ForEach-Object { $_.positions } | ForEach-Object { $_.effects } | Where-Object { $_.kind -eq 'service' } | ForEach-Object { $_.name } | Sort-Object -Unique)
foreach ($name in $services) {
    $there = Test-Path -LiteralPath "HKLM:\SYSTEM\CurrentControlSet\Services\$name"
    Write-Host ("  {0,-8} service {1}" -f $(if ($there) { 'present' } else { 'absent' }), $name)
}
$tasks = @($catalogue.rows | ForEach-Object { $_.positions } | ForEach-Object { $_.effects } | Where-Object { $_.kind -eq 'task' })
foreach ($task in $tasks) {
    $there = Get-ScheduledTask -TaskPath $task.path -TaskName $task.name -ErrorAction SilentlyContinue
    Write-Host ("  {0,-8} task {1}{2}" -f $(if ($there) { 'present' } else { 'absent' }), $task.path, $task.name)
}

# Summary

Write-Host ""
if ($script:Failed.Count -gt 0) {
    Write-Host "$($script:Failed.Count) check(s) failed:"
    $script:Failed | ForEach-Object { Write-Host "  - $_" }
    exit 1
}
Write-Host 'All checks pass.'
exit 0
