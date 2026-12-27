# Makes dist\upload: the only files that go on a GitHub release. It never uploads anything itself.
#   powershell -ExecutionPolicy Bypass -File .\installer\release.ps1 [-Tag v2.1.1]
# It stops if a private file is in git, or if PlayIsland.exe holds a file that is not in git.
param([string]$Tag)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent; $dist = Join-Path $repo 'dist'; $up = Join-Path $dist 'upload'
Add-Type -AssemblyName System.IO.Compression

$version = [regex]::Match([IO.File]::ReadAllText("$repo\rust\Cargo.toml"), '(?m)^version = "([^"]+)"').Groups[1].Value
if ($Tag -and $Tag -ne "v$version") { throw "The tag is $Tag, but rust\Cargo.toml says $version" }
$private = @(git -C $repo ls-files -ci --exclude-standard); if ($LASTEXITCODE) { throw 'git ls-files failed' }
if ($private) { throw "Private files are in git: $($private -join ', ')" }

& "$PSScriptRoot\build.ps1" -Version $version

# ---- what is really inside, read back from the finished file ----
$made = 'PlayIslandCore.exe', 'FaceHelper.exe', 'FaceCam.dll', 'icon.png', 'icon.ico', 'version.txt', 'app.zip', 'lens.ps'   # by build.ps1 itself
$tracked = @(git -C $repo ls-files); if ($LASTEXITCODE) { throw 'git ls-files failed' }
$asm = [Reflection.Assembly]::Load([IO.File]::ReadAllBytes("$dist\PlayIsland.exe"))
$inside = @(foreach ($n in $asm.GetManifestResourceNames()) {
  if ($n -in $made) { continue }
  if ($n -match '^font-(.+)') { "rust/fonts/$($Matches[1])" } elseif ($n -match '^icon-(.+)') { "rust/icons/$($Matches[1])" } elseif ($n -like '*.xaml') { "installer/$n" } else { "installer/tour/$n" }
})
$zip = New-Object IO.Compression.ZipArchive $asm.GetManifestResourceStream('app.zip')
$inside += @($zip.Entries | % FullName | ? { $_ -notin $made })
$stray = @($inside | ? { $_ -notin $tracked })
if ($stray) { throw "PlayIsland.exe holds files that are not in git: $($stray -join ', ')" }
foreach ($f in "$repo\rust\target\release\playisland.exe", "$PSScriptRoot\obj\face\FaceHelper.exe", "$PSScriptRoot\obj\face\FaceCam.dll", "$dist\PlayIsland.exe") {
  $bytes = [IO.File]::ReadAllBytes($f)
  foreach ($e in [Text.Encoding]::GetEncoding(28591), [Text.Encoding]::Unicode) { if ($e.GetString($bytes).IndexOf($env:USERPROFILE, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "$f holds the path of your user folder" } }
}

# ---- no script comes along and none is started: virus scanners take a program with hidden scripts for a trojan ----
$scripts = @($zip.Entries | % FullName | ? { $_ -match '\.(ps1|psm1|vbs|js|bat|cmd|cs)$' }); if ($scripts) { throw "PlayIsland.exe holds scripts: $($scripts -join ', ')" }
foreach ($f in "$repo\rust\target\release\playisland.exe", "$PSScriptRoot\obj\face\FaceHelper.exe", "$PSScriptRoot\obj\face\FaceCam.dll", "$dist\PlayIsland.exe") {
  $bytes = [IO.File]::ReadAllBytes($f); $texts = [Text.Encoding]::GetEncoding(28591).GetString($bytes), [Text.Encoding]::Unicode.GetString($bytes), [Text.Encoding]::Unicode.GetString($bytes, 1, $bytes.Length - 1)
  foreach ($w in 'powershell.exe', 'ExecutionPolicy', 'wscript', 'cscript', 'cmd.exe', 'schtasks') { if ($w -eq 'cmd.exe' -and $f -like '*\playisland.exe' -and $f -notlike '*\dist\*') { continue }   # the standard library of Rust has it for .bat files, which we never start
    if ($texts | ? { $_.IndexOf($w, [StringComparison]::OrdinalIgnoreCase) -ge 0 }) { throw "$f names $w" } }
  $i = (Get-Item $f).VersionInfo; if ($i.ProductName -ne 'PlayIsland' -or -not $i.CompanyName -or -not $i.FileDescription -or -not $i.FileVersion.StartsWith($version)) { throw "$f does not say who made it: $($i.ProductName) | $($i.CompanyName) | $($i.FileDescription) | $($i.FileVersion)" }
}

# ---- the upload folder is made new each time, from names and not from what lies around ----
Remove-Item $up -Recurse -Force -ErrorAction SilentlyContinue; New-Item -ItemType Directory $up | Out-Null
Copy-Item "$dist\PlayIsland.exe" $up
$sums = "$((Get-FileHash "$up\PlayIsland.exe" -Algorithm SHA256).Hash.ToLower())  PlayIsland.exe"
[IO.File]::WriteAllText("$up\SHA256SUMS.txt", $sums + "`n")
"Release $version is in $up, with $($inside.Count) files from git inside"
$sums
