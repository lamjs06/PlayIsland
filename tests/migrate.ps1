# The move from the names of before 2.1.1 (installer\Older.cs), in a folder of its own: it never touches a real install, a real logon task or a real program.
#   powershell -ExecutionPolicy Bypass -File .\tests\migrate.ps1
$ErrorActionPreference = 'Stop'; $root = Split-Path $PSScriptRoot -Parent; $fw = [Runtime.InteropServices.RuntimeEnvironment]::GetRuntimeDirectory(); $failed = 0; $id = [Guid]::NewGuid().ToString('N').Substring(0, 8)
$base = Join-Path ([IO.Path]::GetTempPath()) "playisland-move-$id"; New-Item -ItemType Directory $base | Out-Null
$src = 'Older.cs', 'Shell.cs' | % { [IO.File]::ReadAllText("$root\installer\$_") }
[IO.File]::WriteAllText("$base\t.cs", ("using System; public class T : IDisposable { Older o; public System.Collections.Generic.List<string> Said = new System.Collections.Generic.List<string>();
  public T(string b, string id) { o = new Older { Dir = b + @""\AppData\Local\FakeLock"", New = b + @""\AppData\Local\PlayIsland"", Home = b, Startup = b + @""\Startup"", Links = new[] { b + @""\Programs"", b + @""\Desktop"", b + @""\TaskBar"" }, Task = ""PlayIslandTestOld"" + id, Key = @""Software\PlayIslandTest"" + id, Alone = @""Local\PlayIslandTest"" + id, Tries = 3 }; o.Log = (w, e) => Said.Add(w + "": "" + e.Message); }
  public bool Exists { get { return o.Exists; } } public bool IsMoved { get { return o.IsMoved; } } public string Version { get { return o.Version; } } public bool Stop() { return o.Stop(); } public void Bring() { o.Bring(); } public void Tidy(Func<bool> b) { o.Tidy(b); } public void Done() { o.Done(); } public void Drop() { o.Drop(); } public void Dispose() { }
  public static bool Has(string n) { return Tasks.Has(n); } public static void Add(string n, string x) { Tasks.Add(n, x); } public static bool Remove(string n) { return Tasks.Remove(n); }
  public static void Link_(string l, string t, string a, string d) { Link.Make(l, t, a, d, ""test""); } public static string Target(string l) { return Link.Target(l); } }"))
$n = 0; $parts = @("$base\t.cs"); foreach ($s in $src) { $n++; [IO.File]::WriteAllText("$base\s$n.cs", $s, [Text.UTF8Encoding]::new($true)); $parts += "$base\s$n.cs" }
$out = & "$fw\csc.exe" /nologo /target:library "/out:$base\t.dll" /r:System.Web.Extensions.dll $parts; if ($LASTEXITCODE) { throw "csc: $out" }
[void][Reflection.Assembly]::Load([IO.File]::ReadAllBytes("$base\t.dll"))
function Assert([bool]$ok, [string]$name) { if ($ok) { Write-Host "ok   $name" } else { Write-Host "FAIL $name"; $script:failed++ } }
# an install of 2.1.0 with everything a person can have in it
function New-Old([string]$name) {
  $b = "$base\$name"; $d = "$b\AppData\Local\FakeLock"; 'agents', 'models', 'cache', 'walls', 'figure' | % { New-Item -ItemType Directory -Force "$d\$_" | Out-Null }; 'Startup', 'Programs', 'Desktop', 'TaskBar', '.claude', '.copilot\hooks', '.fakelock\agents' | % { New-Item -ItemType Directory -Force "$b\$_" | Out-Null }
  foreach ($f in 'FakeLock.exe', 'FakeLockR.exe', 'FaceHelper.exe', 'FaceCam.dll', 'lock.ps1', 'winl.cs', 'facecam.cs', 'launcher.vbs', 'record-toggle.vbs', 'agents\agent-usage.ps1', 'models\a.onnx') { Set-Content "$d\$f" "program $f" }
  Set-Content "$d\version.txt" '2.1.0+202612260000' -NoNewline; Set-Content "$d\password.txt" 'pbkdf2-sha256$600000$c2FsdHNhbHRzYWx0c2Fs$aGFzaA==' -NoNewline
  $r = New-Object Random 7; foreach ($f in 'face.dat', 'kept.dat', 'notes.dat', 'script.dat', 'bitchord.dat', 'discord-token.dat', 'avatar.jpg', 'walls\mine.mp4', 'figure\1.png') { $x = New-Object byte[] 70000; $r.NextBytes($x); [IO.File]::WriteAllBytes("$d\$f", $x) }
  Set-Content "$d\name.txt" 'Tester'; Set-Content "$d\calendar.txt" 'https://example.com/a.ics'; Set-Content "$d\cache\weather.json" '{}'; Set-Content "$d\log-rust.txt" 'log'; Set-Content "$d\tools.json" '{"to":"ms"}'
  $e = $d.Replace('\', '\\'); [IO.File]::WriteAllText("$d\style.json", "{`"glass`":true,`"islandHeight`":105,`"lat`":3.1412,`"wallpaper`":`"$e\\walls\\mine.mp4`",`"wallFolders`":[`"$e\\walls`",`"D:\\Pictures`",`"${e}Other\\x`"],`"city`":`"Kuala Lumpur`",`"home`":[`"player`",`"stats:1.25`"]}", [Text.UTF8Encoding]::new($true))
  $u = $b.Replace('\', '/'); [IO.File]::WriteAllText("$b\.claude\settings.json", "{`"hooks`":{`"Stop`":[{`"hooks`":[{`"type`":`"command`",`"command`":`"\`"$u/AppData/Local/FakeLock/FakeLockR.exe\`" --hook claude`"}]}]},`"other`":`"D:/FakeLock/notes`",`"statusLine`":{`"command`":`"$($b.Replace('\', '\\'))\\AppData\\Local\\FakeLock\\FakeLockR.exe --statusline`"}}")
  [IO.File]::WriteAllText("$b\.copilot\hooks\fakelock.json", "{`"powershell`":`"& \`"$u/AppData/Local/FakeLock/FakeLockR.exe\`" --hook copilot Stop`"}"); Set-Content "$b\.fakelock\agents\claude.json" '{}'
  $b
}
function Sums([string]$d) { $h = @{}; Get-ChildItem $d -Recurse -File | % { $h[$_.FullName.Substring($d.Length + 1)] = (Get-FileHash $_.FullName).Hash }; $h }
$mine = 'password.txt', 'face.dat', 'kept.dat', 'notes.dat', 'script.dat', 'bitchord.dat', 'discord-token.dat', 'avatar.jpg', 'walls\mine.mp4', 'figure\1.png', 'name.txt', 'calendar.txt', 'tools.json', 'cache\weather.json', 'log-rust.txt'
$task = { param($n) $me = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value; [T]::Add($n, "<?xml version=`"1.0`" encoding=`"UTF-16`"?><Task version=`"1.2`" xmlns=`"http://schemas.microsoft.com/windows/2004/02/mit/task`"><Principals><Principal id=`"Author`"><UserId>$me</UserId><LogonType>InteractiveToken</LogonType></Principal></Principals><Actions Context=`"Author`"><Exec><Command>$base\none.exe</Command></Exec></Actions></Task>") }
try {
  # ---- a normal update, Start with Windows on ----
  $b = New-Old 'normal'; $o = "$b\AppData\Local\FakeLock"; $w = "$b\AppData\Local\PlayIsland"; $t = [T]::new($b, $id); $was = Sums $o
  & $task "PlayIslandTestOld$id"; [T]::Link_("$b\Programs\Mine.lnk", "$o\FakeLock.exe", '', $o); [T]::Link_("$b\Desktop\FakeLock.lnk", "$o\FakeLock.exe", '', $o); [T]::Link_("$b\TaskBar\FakeLock.lnk", "$o\FakeLock.exe", '', $o); [T]::Link_("$b\Desktop\Other.lnk", "$env:windir\notepad.exe", '', $env:windir); [T]::Link_("$b\Startup\FakeLock.lnk", "$o\FakeLock.exe", '--logon', $o)
  [void](New-Item "HKCU:\Software\PlayIslandTest$id")
  Assert ($t.Exists -and $t.Version -eq '2.1.0+202612260000') 'the old install is found, with its version'
  Assert (-not $t.Stop()) 'nothing ran, nothing was stopped'
  $t.Bring(); $now = Sums $w; $same = Sums $o
  Assert (-not (Compare-Object ($was.Keys | sort) ($same.Keys | sort)) -and -not ($was.Keys | ? { $was[$_] -ne $same[$_] })) 'the old folder is untouched after the copy'
  foreach ($f in $mine) { Assert ($now[$f] -eq $was[$f]) "came along unchanged: $f" }
  Assert (-not ($now.Keys | ? { $_ -match '\.(exe|dll|ps1|vbs|cs|onnx)$|^version' })) 'no old program came along'
  $j = Get-Content "$w\style.json" -Raw | ConvertFrom-Json; Assert ($j.wallpaper -eq "$w\walls\mine.mp4" -and $j.wallFolders[0] -eq "$w\walls" -and $j.wallFolders[1] -eq 'D:\Pictures' -and $j.wallFolders[2] -eq "${o}Other\x") 'only the folders inside the old one have a new path'
  Assert ($j.glass -eq $true -and $j.islandHeight -eq 105 -and $j.lat -eq 3.1412 -and $j.city -eq 'Kuala Lumpur' -and $j.home[1] -eq 'stats:1.25') 'the other settings are the same'
  $boots = 0; $t.Tidy({ $script:boots++; & $task "PlayIslandTestNew$id"; [T]::Has("PlayIslandTestNew$id") })
  Assert ($boots -eq 1 -and [T]::Has("PlayIslandTestNew$id") -and -not [T]::Has("PlayIslandTestOld$id") -and -not (Test-Path "$b\Startup\FakeLock.lnk")) 'Start with Windows moved: exactly one is left'
  Assert ([T]::Target("$b\Programs\Mine.lnk") -eq "$w\PlayIsland.exe" -and [T]::Target("$b\Desktop\PlayIsland.lnk") -eq "$w\PlayIsland.exe" -and [T]::Target("$b\TaskBar\FakeLock.lnk") -eq "$w\PlayIsland.exe") 'shortcuts and the pin start the new program'
  Assert (-not (Test-Path "$b\Desktop\FakeLock.lnk") -and [T]::Target("$b\Desktop\Other.lnk") -like '*notepad.exe') 'other shortcuts stay as they are'
  Assert (-not (Test-Path "HKCU:\Software\PlayIslandTest$id")) 'the old Apps & features entry is gone'
  $h = Get-Content "$b\.claude\settings.json" -Raw; $c = $h | ConvertFrom-Json; Assert ($c.hooks.Stop[0].hooks[0].command -like '*/AppData/Local/PlayIsland/PlayIslandCore.exe" --hook claude' -and $c.statusLine.command -like '*\AppData\Local\PlayIsland\PlayIslandCore.exe --statusline' -and $c.other -eq 'D:/FakeLock/notes') 'the hooks of Claude start the new program, and nothing else in the file changed'
  Assert ((Get-Content "$b\.copilot\hooks\fakelock.json" -Raw | ConvertFrom-Json).powershell -like '*PlayIsland/PlayIslandCore.exe" --hook copilot Stop' -and @(Get-ChildItem "$b\.claude\settings.json.before-playisland-*").Count -eq 1) 'the hooks of Copilot too, and the old file is kept'
  Assert ((Test-Path "$b\.playisland\agents\claude.json") -and -not (Test-Path "$b\.fakelock")) 'the agent folder moved'
  $t.Done(); $t.Drop(); Assert (-not (Test-Path $o) -and -not $t.Exists) 'the old folder is gone at the end'; Assert (-not $t.Said.Count) "no trouble in the log $($t.Said -join '; ')"
  $t.Tidy({ throw 'must not be asked' }); Assert ($true) 'a second run finds nothing to do'

  # ---- Start with Windows was off ----
  $b = New-Old 'off'; $t = [T]::new($b, "${id}b"); $t.Bring(); $boots = 0; $t.Tidy({ $script:boots++; $true }); Assert ($boots -eq 0) 'Start with Windows stays off'

  # ---- the new one cannot be set up: the old one must stay ----
  $b = New-Old 'refused'; $t = [T]::new($b, "${id}c"); & $task "PlayIslandTestOld${id}c"; $t.Tidy({ $false }); Assert ([T]::Has("PlayIslandTestOld${id}c") -and $t.Said.Count -eq 1) 'without a new logon task the old one stays'; [void][T]::Remove("PlayIslandTestOld${id}c")

  # ---- a file that cannot be read: nothing changes ----
  $b = New-Old 'locked'; $o = "$b\AppData\Local\FakeLock"; $w = "$b\AppData\Local\PlayIsland"; $t = [T]::new($b, "${id}d"); $was = Sums $o; $f = [IO.File]::Open("$o\face.dat", 'Open', 'Read', 'None'); $threw = $false; try { $t.Bring() } catch { $threw = $true } finally { $f.Dispose() }
  $same = Sums $o; Assert ($threw -and -not (Test-Path $w) -and -not ($was.Keys | ? { $was[$_] -ne $same[$_] })) 'a locked face.dat stops the move, and the old install is whole'
  $t.Bring(); Assert ((Sums $w)['face.dat'] -eq $was['face.dat'] -and -not (Test-Path "$w.moving")) 'the next try works'
  # a log or a cache in use does not matter
  $b = New-Old 'loose'; $o = "$b\AppData\Local\FakeLock"; $t = [T]::new($b, "${id}e"); $f = [IO.File]::Open("$o\log-rust.txt", 'Open', 'Read', 'None'); try { $t.Bring() } finally { $f.Dispose() }; Assert (Test-Path "$b\AppData\Local\PlayIsland\password.txt") 'a log in use does not stop the move'

  # ---- the power went out after half of it ----
  $b = New-Old 'half'; $o = "$b\AppData\Local\FakeLock"; $w = "$b\AppData\Local\PlayIsland"; $t = [T]::new($b, "${id}f"); New-Item -ItemType Directory "$w.moving", $w | Out-Null; Set-Content "$w.moving\password.txt" 'half'; Set-Content "$w\password.txt" 'half'; $was = Sums $o; $t.Bring(); $now = Sums $w; Assert (-not ($mine | ? { $now[$_] -ne $was[$_] }) -and -not (Test-Path "$w.moving")) 'a move that was cut off is done again, whole'

  # ---- an old installer was run later: its data is not ours to delete ----
  $b = New-Old 'again'; $o = "$b\AppData\Local\FakeLock"; $t = [T]::new($b, "${id}g"); $t.Drop(); Assert ((Test-Path "$o\password.txt") -and (Test-Path "$o\face.dat") -and -not (Test-Path "$o\FakeLockR.exe") -and -not (Test-Path "$o\lock.ps1")) 'without a move only the old programs go, never the data'

  # ---- damaged settings come along as they are ----
  $b = New-Old 'broken'; Set-Content "$b\AppData\Local\FakeLock\style.json" '{"glass":tr' -NoNewline; $t = [T]::new($b, "${id}h"); $t.Bring(); Assert ((Get-Content "$b\AppData\Local\PlayIsland\style.json" -Raw) -eq '{"glass":tr') 'damaged settings do not stop the move'

  # ---- programs that still run ----
  $b = New-Old 'runs'; $o = "$b\AppData\Local\FakeLock"; $t = [T]::new($b, "${id}i"); Copy-Item "$env:windir\System32\ping.exe" "$o\FakeLockR.exe" -Force; $m = [Threading.Mutex]::new($true, "Local\PlayIslandTest${id}i"); $mine_ = Start-Process "$o\FakeLockR.exe" '-n 60 127.0.0.1' -PassThru -WindowStyle Hidden; $other = Start-Process "$env:windir\System32\ping.exe" '-n 60 127.0.0.1' -PassThru -WindowStyle Hidden
  Start-Sleep -Milliseconds 500; $ran = $t.Stop(); $m.Dispose(); Assert ($ran -and $mine_.HasExited -and -not $other.HasExited) 'the old island is ended, another program is not'; if (-not $other.HasExited) { $other.Kill() }
  # 1.x ran as a script: only the one from this folder
  Set-Content "$o\lock.ps1" 'Start-Sleep 60'; Set-Content "$base\lock.ps1" 'Start-Sleep 60'; $ps = "$env:windir\System32\WindowsPowerShell\v1.0\powershell.exe"; $x = Start-Process $ps "-NoProfile -File `"$o\lock.ps1`"" -PassThru -WindowStyle Hidden; $y = Start-Process $ps "-NoProfile -File `"$base\lock.ps1`"" -PassThru -WindowStyle Hidden; Start-Sleep 1; [void]$t.Stop(); Assert ($x.HasExited -and -not $y.HasExited) 'the script of 1.x is ended, another script is not'; if (-not $y.HasExited) { $y.Kill() }
} finally {
  "PlayIslandTestOld$id", "PlayIslandTestNew$id", "PlayIslandTestOld${id}c" | % { [void][T]::Remove($_) }; Remove-Item "HKCU:\Software\PlayIslandTest$id" -EA 0; Start-Sleep -Milliseconds 300; Remove-Item $base -Recurse -Force -EA 0
}
if ($failed) { Write-Host "$failed failed"; exit 1 }; Write-Host 'all passed'; exit 0
