# The real thing: installs the published 2.1.0, uses it, and updates it with the new PlayIsland.exe. It changes the PC it runs on, so it runs on the test machines of GitHub only.
param([Parameter(Mandatory)][string]$New)
$ErrorActionPreference = 'Stop'; if ($env:GITHUB_ACTIONS -ne 'true') { throw 'This test installs, updates and removes PlayIsland. It runs on GitHub only.' }
$failed = 0; function Assert([bool]$ok, [string]$name) { if ($ok) { Write-Host "ok   $name" } else { Write-Host "FAIL $name"; $script:failed++ } }
function Wait-For([scriptblock]$what, [int]$s = 25) { $t = Get-Date; while (((Get-Date) - $t).TotalSeconds -lt $s) { if (& $what) { return $true }; Start-Sleep -Milliseconds 250 }; $false }
function Has-Name([string]$n) { $m = $null; if ([Threading.Mutex]::TryOpenExisting("Local\$n", [ref]$m)) { $m.Dispose(); $true } else { $false } }
function Count([string]$n) { @(Get-Process $n -EA 0).Count }
$o = "$env:LOCALAPPDATA\FakeLock"; $w = "$env:LOCALAPPDATA\PlayIsland"; $old = "$env:RUNNER_TEMP\old.exe"; $New = (Resolve-Path $New).Path
Invoke-WebRequest 'https://github.com/lamjs06/PlayIsland/releases/download/v2.1.0/PlayIsland.exe' -OutFile $old -UseBasicParsing
Assert ((Get-FileHash $old).Hash -eq 'ac505f553b1c9b8b7d6548fde39077977a1e1740511aa72f4e89babee2bb80b8') 'this is the published 2.1.0'

# ---- 2.1.0, in use ----
$p = Start-Process $old '/quiet' -PassThru; Assert ($p.WaitForExit(90000) -and $p.ExitCode -eq 0 -and (Test-Path "$o\FakeLockR.exe")) '2.1.0 is installed'
[IO.File]::WriteAllText("$o\style.json", "{`"tour`":true,`"news`":`"2.1`",`"glass`":false,`"islandHeight`":110,`"wallpaper`":`"$($o.Replace('\','\\'))\\mine.jpg`"}", [Text.UTF8Encoding]::new($true))
$r = New-Object Random 3; foreach ($f in 'face.dat', 'mine.jpg', 'avatar.jpg') { $x = New-Object byte[] 50000; $r.NextBytes($x); [IO.File]::WriteAllBytes("$o\$f", $x) }; Add-Type -AssemblyName System.Security
# notes as 2.1.0 writes them, encrypted for this Windows user: the new island must be able to open them, or it puts them aside
[IO.File]::WriteAllBytes("$o\notes.dat", [Security.Cryptography.ProtectedData]::Protect([Text.Encoding]::UTF8.GetBytes('my notes'), $null, 'CurrentUser')); Set-Content "$o\password.txt" ('BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD') -NoNewline
$was = @{}; foreach ($f in 'password.txt', 'face.dat', 'notes.dat', 'mine.jpg', 'avatar.jpg') { $was[$f] = (Get-FileHash "$o\$f").Hash }
schtasks /create /tn FakeLock /tr "`"$o\FakeLock.exe`" --logon" /sc onlogon /ru $env:USERNAME /it /f | Out-Host
Start-Process "$o\FakeLockR.exe" -WorkingDirectory $o; $ran = Wait-For { Has-Name 'FakeLockScreen' }; Assert $ran 'the island of 2.1.0 runs'
Start-Process "$o\FakeLock.exe" -WorkingDirectory $o; Start-Sleep 6; Write-Host "before: FakeLock $(Count FakeLock), FakeLockR $(Count FakeLockR)"
Copy-Item "$o\FakeLockR.exe" "$env:RUNNER_TEMP\FakeLockR.exe"

# ---- the update, started as Settings of 2.1.0 starts it: from its own folder ----
$t = Get-Date; $p = Start-Process $New '/quiet' -PassThru -WorkingDirectory $o; $done = $p.WaitForExit(120000); Write-Host "update: $([int]((Get-Date) - $t).TotalSeconds) s, code $($p.ExitCode)"
Get-Content "$w\log.txt" -EA 0 | Out-Host; Get-Content "$w\log-rust.txt" -EA 0 | select -Last 25 | Out-Host
Assert ($done -and $p.ExitCode -eq 0) 'the update ran through'; Assert (-not (Test-Path $o)) 'the old folder is gone'; Assert (-not (Get-ChildItem $w -Filter '*.bad*')) 'nothing was put aside as unreadable'
foreach ($f in $was.Keys) { Assert ((Test-Path "$w\$f") -and (Get-FileHash "$w\$f").Hash -eq $was[$f]) "kept: $f" }
$j = Get-Content "$w\style.json" -Raw | ConvertFrom-Json; Assert ($j.islandHeight -eq 110 -and $j.glass -eq $false -and $j.wallpaper -eq "$w\mine.jpg") 'kept: the settings, and the wallpaper is found'
Assert ((Count FakeLock) + (Count FakeLockR) -eq 0) 'nothing old runs'; Assert ((Wait-For { Has-Name 'PlayIslandScreen' }) -and (Count PlayIslandCore) -eq 1) "the new island runs once ($(Count PlayIslandCore))"
$x = Get-ScheduledTask PlayIsland -EA 0; Assert (-not (Get-ScheduledTask FakeLock -EA 0) -and $x -and $x.Actions[0].Execute -eq "$w\PlayIslandCore.exe" -and $x.Actions[0].Arguments -eq '--logon') 'one logon task, for the new island'
Assert (-not (Get-ChildItem ([Environment]::GetFolderPath('Startup')) -Filter '*Lock*.lnk')) 'nothing in the Startup folder'
$u = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'; Assert (-not (Test-Path "$u\FakeLock") -and (Get-ItemProperty "$u\PlayIsland").InstallLocation -eq $w) 'one entry in Installed apps'
$l = (New-Object -ComObject WScript.Shell).CreateShortcut("$([Environment]::GetFolderPath('Programs'))\PlayIsland.lnk"); Assert ($l.TargetPath -eq "$w\PlayIsland.exe") 'the Start menu opens the new Settings'
Assert (-not (Get-ChildItem $w -Recurse -Include *.ps1, *.vbs, *.cs, FakeLock*)) 'no script and no old program in the new folder'

# ---- never two ----
Start-Process "$w\PlayIslandCore.exe"; Start-Sleep 4; Assert ((Count PlayIslandCore) -eq 1) 'a second start changes nothing'
Start-Process "$env:RUNNER_TEMP\FakeLockR.exe"; Start-Sleep 5; Assert ((Count FakeLockR) -eq 0 -and (Count PlayIslandCore) -eq 1) 'an old island that is started later ends by itself'
$p = Start-Process $New '/quiet' -PassThru; Assert ($p.WaitForExit(60000) -and $p.ExitCode -eq 0 -and (Count PlayIslandCore) -eq 1) 'the same version again changes nothing'

# ---- an update while Settings is open: a running program cannot be overwritten ----
Start-Process "$w\PlayIsland.exe"; Start-Sleep 5; Set-Content "$w\version.txt" '2.1.0+1' -NoNewline; $open = Get-Process PlayIsland -EA 0; $p = Start-Process $New '/quiet' -PassThru; Assert ($open -and $p.WaitForExit(90000) -and $p.ExitCode -eq 0 -and (Get-Content "$w\version.txt") -ne '2.1.0+1' -and (Get-FileHash "$w\PlayIsland.exe").Hash -eq (Get-FileHash $New).Hash) 'an open Settings window does not stop an update'; Assert (Wait-For { (Count PlayIslandCore) -eq 1 }) 'and the island is back'

# ---- a PC that never had it ----
Get-Process PlayIslandCore, PlayIsland -EA 0 | Stop-Process -Force; Start-Sleep 1; Unregister-ScheduledTask PlayIsland -Confirm:$false; Remove-Item $w -Recurse -Force; Remove-Item "$u\PlayIsland" -Recurse
$p = Start-Process $New '/quiet' -PassThru; Assert ($p.WaitForExit(90000) -and $p.ExitCode -eq 0 -and (Test-Path "$w\PlayIslandCore.exe") -and (Count PlayIslandCore) -eq 0) 'a fresh install'
Start-Process "$w\PlayIslandCore.exe"; $up = Wait-For { (Test-Path "$w\log-rust.txt") -and (Select-String 'ready after' "$w\log-rust.txt") }; Start-Sleep 12; Get-Content "$w\log-rust.txt" | Out-Host; Assert ($up -and (Count PlayIslandCore) -eq 1 -and -not (Select-String '\[error\]' "$w\log-rust.txt")) 'the island runs on a PC without WacOS, ffmpeg, Bluetooth, camera or a graphics card'
Get-Process PlayIslandCore -EA 0 | Stop-Process -Force
if ($failed) { Write-Host "$failed failed"; exit 1 }; Write-Host 'all passed'; exit 0
