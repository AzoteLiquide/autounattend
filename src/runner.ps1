# Applies Autounattend.json: the script never changes, only the list does.
# -Phase System (specialize pass), User (first logon of every account), FirstLogon.
# ASCII only: PowerShell 5.1 reads a script without a BOM as ANSI.

param(
    [Parameter(Mandatory = $true)]
    [ValidateSet('System', 'User', 'FirstLogon')]
    [string]$Phase,
    [string]$Manifest = '',
    [string]$Log = '',
    [string]$ScriptDir = '',
    [string]$DefaultHive = (Join-Path $env:SystemDrive 'Users\Default\NTUSER.DAT'),
    [string]$UserRoot = 'AutounattendDefault',
    [string]$SessionRoot = 'HKEY_CURRENT_USER'
)

$ErrorActionPreference = 'Stop'

# the script folder is not known yet inside param() on PS 5.1, so read it here
$self = $MyInvocation.MyCommand.Path
$here = Split-Path -Parent $self
if (-not $ScriptDir) { $ScriptDir = $here }
if (-not $Manifest) { $Manifest = Join-Path $here 'Autounattend.json' }
if (-not $Log) { $Log = Join-Path $here 'Autounattend.log' }

$script:Failures = 0
$script:ProvisionedApps = $null
$script:Capabilities = $null
$script:FeatureSource = $null
$ProgressPreference = 'SilentlyContinue'

# a non-admin account cannot write the log, too bad
function Write-Log([string]$Text) {
    $line = '{0} {1}' -f (Get-Date -Format 's'), $Text
    try { Add-Content -LiteralPath $Log -Value $line -Encoding UTF8 } catch { }
}

function Invoke-Step([string]$Name, [scriptblock]$Action) {
    try {
        $note = & $Action
        if ($note) { Write-Log "OK      $Name ($note)" } else { Write-Log "OK      $Name" }
    }
    catch {
        $script:Failures++
        Write-Log "FAILED  $Name : $($_.Exception.Message)"
    }
}

function ConvertTo-Argument([string]$Value) {
    if ($Value -ne '' -and $Value -notmatch '[\s"]') { return $Value }
    $escaped = $Value -replace '(\\*)"', '$1$1\"' -replace '(\\+)$', '$1$1'
    return '"' + $escaped + '"'
}

# Only the exit code counts: reg.exe writes its success message to stderr.
function Invoke-Native([string]$File, [string[]]$Arguments) {
    $start = New-Object System.Diagnostics.ProcessStartInfo
    $start.FileName = $File
    $start.Arguments = (@($Arguments | ForEach-Object { ConvertTo-Argument $_ }) -join ' ')
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $process = [System.Diagnostics.Process]::Start($start)
    $process.WaitForExit()
    return $process.ExitCode
}

function Invoke-Checked([string]$File, [string[]]$Arguments) {
    $code = Invoke-Native $File $Arguments
    if ($code -ne 0) { throw "$File exited with code $code" }
}

# Effects

function Open-RegKey([string]$Path) {
    $root, $rest = $Path -split '\\', 2
    switch ($root) {
        'HKEY_LOCAL_MACHINE' { $base = [Microsoft.Win32.Registry]::LocalMachine }
        'HKEY_USERS' { $base = [Microsoft.Win32.Registry]::Users }
        'HKEY_CURRENT_USER' { $base = [Microsoft.Win32.Registry]::CurrentUser }
        default { throw "unknown registry root: $root" }
    }
    return $base.OpenSubKey($rest, $true)
}

function Set-RegEffect($Effect, [string]$UserPrefix = "HKEY_USERS\$UserRoot") {
    if ($Effect.hive -eq 'user') { $prefix = $UserPrefix } else { $prefix = 'HKEY_LOCAL_MACHINE' }
    $path = "$prefix\$($Effect.key)"
    switch ($Effect.value.type) {
        'absent' {
            $key = Open-RegKey $path
            if ($key) {
                try { $key.DeleteValue($Effect.name, $false) } finally { $key.Close() }
            }
        }
        'dword' {
            # unsigned dword -> int32
            $bytes = [BitConverter]::GetBytes([uint32]$Effect.value.data)
            $signed = [BitConverter]::ToInt32($bytes, 0)
            [Microsoft.Win32.Registry]::SetValue($path, $Effect.name, $signed, [Microsoft.Win32.RegistryValueKind]::DWord)
        }
        'sz' {
            [Microsoft.Win32.Registry]::SetValue($path, $Effect.name, [string]$Effect.value.data, [Microsoft.Win32.RegistryValueKind]::String)
        }
        'binary' {
            [Microsoft.Win32.Registry]::SetValue($path, $Effect.name, [byte[]]$Effect.value.data, [Microsoft.Win32.RegistryValueKind]::Binary)
        }
        default { throw "unknown value type: $($Effect.value.type)" }
    }
}

function Set-ServiceEffect($Effect) {
    $codes = @{ automatic = 2; manual = 3; disabled = 4 }
    if (-not $codes.ContainsKey($Effect.start)) { throw "unknown start mode: $($Effect.start)" }
    $key = "SYSTEM\CurrentControlSet\Services\$($Effect.name)"
    if (-not (Test-Path -LiteralPath "HKLM:\$key")) { throw "service $($Effect.name) does not exist" }
    # takes effect at the next boot, right after the specialize pass
    [Microsoft.Win32.Registry]::SetValue("HKEY_LOCAL_MACHINE\$key", 'Start', [int]$codes[$Effect.start], [Microsoft.Win32.RegistryValueKind]::DWord)
}

function Set-TaskEffect($Effect) {
    $task = Get-ScheduledTask -TaskPath $Effect.path -TaskName $Effect.name -ErrorAction SilentlyContinue
    if (-not $task) { return }
    if ($Effect.state -eq 'absent') {
        Unregister-ScheduledTask -TaskPath $Effect.path -TaskName $Effect.name -Confirm:$false
    }
    else {
        $null = Disable-ScheduledTask -TaskPath $Effect.path -TaskName $Effect.name
    }
}

function Set-AppxEffect($Effect) {
    if ($null -eq $script:ProvisionedApps) { $script:ProvisionedApps = @(Get-AppxProvisionedPackage -Online) }
    $found = @($script:ProvisionedApps | Where-Object { $_.DisplayName -eq $Effect.name })
    foreach ($package in $found) {
        $null = Remove-AppxProvisionedPackage -Online -AllUsers -PackageName $package.PackageName
        # two rows may target the same app
        $script:ProvisionedApps = @($script:ProvisionedApps | Where-Object { $_.PackageName -ne $package.PackageName })
    }
}

function Set-CapabilityEffect($Effect) {
    if ($null -eq $script:Capabilities) { $script:Capabilities = @(Get-WindowsCapability -Online) }
    $found = @($script:Capabilities | Where-Object { $_.Name -like "$($Effect.name)*" -and $_.State -eq 'Installed' })
    foreach ($capability in $found) {
        $null = Remove-WindowsCapability -Online -Name $capability.Name
    }
}

# sources\sxs on the install media (for .NET 3.5), or '' if not found
function Find-FeatureSource {
    foreach ($drive in [IO.DriveInfo]::GetDrives()) {
        if (-not $drive.IsReady) { continue }
        $candidate = Join-Path $drive.RootDirectory.FullName 'sources\sxs'
        if (Test-Path -LiteralPath $candidate) { return $candidate }
    }
    return ''
}

function Set-FeatureEffect($Effect) {
    if (-not $Effect.enabled) {
        $null = Disable-WindowsOptionalFeature -Online -FeatureName $Effect.name -NoRestart -WarningAction SilentlyContinue
        return
    }
    # -LimitAccess, otherwise it waits forever for Windows Update during setup
    if ($null -eq $script:FeatureSource) { $script:FeatureSource = [string](Find-FeatureSource) }
    if ($script:FeatureSource) {
        $null = Enable-WindowsOptionalFeature -Online -FeatureName $Effect.name -All -NoRestart -LimitAccess -Source $script:FeatureSource -WarningAction SilentlyContinue
    }
    else {
        $null = Enable-WindowsOptionalFeature -Online -FeatureName $Effect.name -All -NoRestart -LimitAccess -WarningAction SilentlyContinue
    }
}

function Invoke-RunEffect($Effect) {
    Invoke-Checked $Effect.file @($Effect.args)
}

function Invoke-Effect($Effect) {
    switch ($Effect.kind) {
        'reg' { Set-RegEffect $Effect }
        'service' { Set-ServiceEffect $Effect }
        'task' { Set-TaskEffect $Effect }
        'appx' { Set-AppxEffect $Effect }
        'capability' { Set-CapabilityEffect $Effect }
        'feature' { Set-FeatureEffect $Effect }
        'run' { Invoke-RunEffect $Effect }
        default { throw "unknown effect: $($Effect.kind)" }
    }
}

function Invoke-Row($Row) {
    $errors = @()
    foreach ($effect in @($Row.effects)) {
        try { Invoke-Effect $effect } catch { $errors += "$($effect.kind) : $($_.Exception.Message)" }
    }
    if ($errors.Count -gt 0) { throw ($errors -join ' ; ') }
}

# User scripts

function Invoke-UserScript($Script) {
    $file = Join-Path $ScriptDir ('{0}.{1}' -f $Script.name, $Script.kind)
    # the XML only keeps LF
    $text = ([string]$Script.content) -replace "`r?`n", "`r`n"
    switch ($Script.kind) {
        'ps1' {
            # BOM so non-ASCII text survives
            [IO.File]::WriteAllText($file, $text, (New-Object Text.UTF8Encoding($true)))
            Invoke-Checked 'powershell.exe' @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $file)
        }
        'cmd' {
            # cmd.exe reads batch files in the OEM code page
            $encoding = [Text.Encoding]::Default
            try {
                $page = (Get-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Control\Nls\CodePage').OEMCP
                $encoding = [Text.Encoding]::GetEncoding([int]$page)
            }
            catch { }
            [IO.File]::WriteAllText($file, $text, $encoding)
            Invoke-Checked 'cmd.exe' @('/c', $file)
        }
        'reg' {
            if ($text -notmatch '^\s*Windows Registry Editor') { $text = "Windows Registry Editor Version 5.00`r`n`r`n$text" }
            [IO.File]::WriteAllText($file, $text, [Text.Encoding]::Unicode)
            Invoke-Checked 'reg.exe' @('import', $file)
        }
        default { throw "unknown script kind: $($Script.kind)" }
    }
}

# Programs

function Wait-Winget {
    # on the very first logon winget can take a few minutes to get registered
    for ($try = 0; $try -lt 60; $try++) {
        if (Get-Command winget.exe -ErrorAction SilentlyContinue) { return $true }
        Start-Sleep -Seconds 5
    }
    return $false
}

function Install-Program([string]$Id) {
    Invoke-Checked 'winget.exe' @('install', '--id', $Id, '--exact', '--silent', '--disable-interactivity', '--accept-source-agreements', '--accept-package-agreements')
}

# Per-user values of the session

function Test-SessionValue($Effect) {
    $marker = 'Autounattend-missing-value-7f3a91'
    $found = [Microsoft.Win32.Registry]::GetValue("$SessionRoot\$($Effect.key)", $Effect.name, $marker)
    $missing = ($null -eq $found) -or (($found -is [string]) -and ($found -ceq $marker))
    if ($Effect.value.type -eq 'absent') { return $missing }
    if ($missing) { return $false }
    switch ($Effect.value.type) {
        'dword' {
            $bytes = [BitConverter]::GetBytes([uint32]$Effect.value.data)
            return ($found -is [int]) -and ($found -eq [BitConverter]::ToInt32($bytes, 0))
        }
        'sz' { return ($found -is [string]) -and ($found -ceq [string]$Effect.value.data) }
        'binary' { return (@($found) -join ',') -eq (@($Effect.value.data) -join ',') }
        default { throw "unknown value type: $($Effect.value.type)" }
    }
}

# Main

if ($Phase -eq 'User') {
    # Windows overwrites some values when it creates the account (theme, search box): set them again.
    try { $list = Get-Content -LiteralPath $Manifest -Raw -Encoding UTF8 | ConvertFrom-Json } catch { exit 0 }
    # runs twice on the first logon (FirstLogonCommands + RunOnce), hence the mutex
    $turn = New-Object Threading.Mutex($false, 'Local\AutounattendUser')
    try { $null = $turn.WaitOne(120000) } catch { }
    $set = 0
    $failed = 0
    foreach ($effect in @($list.rows | ForEach-Object { $_.effects } | Where-Object { $_.kind -eq 'reg' -and $_.hive -eq 'user' })) {
        try {
            if (-not (Test-SessionValue $effect)) {
                Set-RegEffect $effect $SessionRoot
                $set++
            }
        }
        catch { $failed++ }
    }
    Write-Log "=== Autounattend, phase User ($([Environment]::UserName)): $set value(s) reset, $failed failure(s) ==="
    # explorer only reads these values when it starts
    if (($set -gt 0) -and ($SessionRoot -eq 'HKEY_CURRENT_USER')) {
        $session = (Get-Process -Id $PID).SessionId
        $shells = @(Get-Process -Name explorer -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq $session })
        if ($shells.Count -gt 0) {
            $shells | Stop-Process -Force -ErrorAction SilentlyContinue
            # Windows normally restarts it by itself
            Start-Sleep -Seconds 5
            $back = @(Get-Process -Name explorer -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq $session })
            if ($back.Count -eq 0) { Start-Process -FilePath (Join-Path $env:SystemRoot 'explorer.exe') }
        }
    }
    exit 0
}

Write-Log "=== Autounattend, phase $Phase ==="
try {
    $list = Get-Content -LiteralPath $Manifest -Raw -Encoding UTF8 | ConvertFrom-Json
}
catch {
    Write-Log "FAILED  reading the list: $($_.Exception.Message)"
    exit 0
}

if ($Phase -eq 'System') {
    $rows = @($list.rows)
    $needsUserHive = @($rows | ForEach-Object { $_.effects } | Where-Object { $_.kind -eq 'reg' -and $_.hive -eq 'user' }).Count -gt 0
    $hiveLoaded = $false
    if ($needsUserHive) {
        if ((Invoke-Native 'reg.exe' @('load', "HKU\$UserRoot", $DefaultHive)) -eq 0) { $hiveLoaded = $true }
        else { Write-Log "FAILED  loading the default profile ($DefaultHive): per-user settings will fail" }
    }
    try {
        foreach ($row in $rows) {
            $current = $row
            Invoke-Step "$($row.id) [$($row.label)]" { Invoke-Row $current }
        }
        if ($hiveLoaded) {
            Invoke-Step 'per-user settings reapplied at the first logon of every account' {
                $command = 'powershell.exe -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "{0}" -Phase User' -f $self
                [Microsoft.Win32.Registry]::SetValue("HKEY_USERS\$UserRoot\Software\Microsoft\Windows\CurrentVersion\RunOnce", 'Autounattend', $command, [Microsoft.Win32.RegistryValueKind]::String)
            }
        }
    }
    finally {
        if ($hiveLoaded) {
            # otherwise reg unload fails
            [GC]::Collect()
            [GC]::WaitForPendingFinalizers()
            if ((Invoke-Native 'reg.exe' @('unload', "HKU\$UserRoot")) -ne 0) { Write-Log "FAILED  unloading the default profile" }
        }
    }
    foreach ($userScript in @($list.systemScripts)) {
        $current = $userScript
        Invoke-Step "script $($userScript.name).$($userScript.kind)" { Invoke-UserScript $current }
    }
}
else {
    $programs = @($list.programs)
    if ($programs.Count -gt 0) {
        if (Wait-Winget) {
            foreach ($program in $programs) {
                $current = $program
                Invoke-Step "program $program" { Install-Program $current }
            }
        }
        else {
            $script:Failures += $programs.Count
            Write-Log "FAILED  winget not found: no program installed ($($programs -join ', '))"
        }
    }
    foreach ($userScript in @($list.firstLogonScripts)) {
        $current = $userScript
        Invoke-Step "script $($userScript.name).$($userScript.kind)" { Invoke-UserScript $current }
    }
}

Write-Log "=== end of phase $Phase : $($script:Failures) failure(s) ==="
exit 0
