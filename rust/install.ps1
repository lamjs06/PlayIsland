# Installs what installer\build.ps1 made, the way everybody else gets it: the same exe, so an old install is moved to the new names too.
#   powershell -ExecutionPolicy Bypass -File .\installer\build.ps1
#   powershell -ExecutionPolicy Bypass -File .\rust\install.ps1
$ErrorActionPreference = 'Stop'; $new = "$PSScriptRoot\..\dist\PlayIsland.exe"; $d = "$env:LOCALAPPDATA\PlayIsland"; if (-not (Test-Path $new)) { throw 'Run installer\build.ps1 first' }
if (Get-CimInstance Win32_Process -Filter "Name='ffmpeg.exe'" | ? CommandLine -match 'ddagrab') { throw 'A screen recording is running. Stop it first.' }
Add-Type -Namespace PlayIsland -Name Win -MemberDefinition '[DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string n); [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);'
foreach ($n in 'PlayIsland', 'FakeLock') { if ([PlayIsland.Win]::IsWindowVisible([PlayIsland.Win]::FindWindow("${n}Window", $n))) { throw 'The screen is locked. Unlock it first.' } }
$p = Start-Process $new '/quiet' -PassThru; $null = $p.Handle; $p.WaitForExit(); <# -Wait would also wait for the island that it starts #> if ($p.ExitCode) { throw "The installer ended with $($p.ExitCode). Look in log.txt of the PlayIsland or the old FakeLock folder; the old version still works" }
if (-not (Test-Path "$d\owner.txt")) { Set-Content "$d\owner.txt" 'PlayIsland is made on this PC: Welcome tour in Settings, General, asks which one to show' }
if (-not (Get-Process PlayIslandCore -EA 0)) { explorer.exe "$d\PlayIslandCore.exe" }   # through Explorer: from an admin terminal the island would get admin rights, and Windows then blocks drops on it
"PlayIsland $(Get-Content "$d\version.txt") is installed in $d"
