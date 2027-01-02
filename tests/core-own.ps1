# Store Settings may own only the packaged core. GitHub Settings may own only the core in LocalAppData.
#   powershell -ExecutionPolicy Bypass -File .\tests\core-own.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$failed = 0
function Assert([bool]$ok, [string]$name) { if ($ok) { Write-Host "ok   $name" } else { Write-Host "FAIL $name"; $script:failed++ } }

$src = [IO.File]::ReadAllText((Join-Path $root 'installer\CoreOwn.cs'))
Add-Type -TypeDefinition $src -Language CSharp

$github = [CoreOwn]::GitHubCore()
$githubDir = [CoreOwn]::GitHubDir()
$packaged = 'C:\Program Files\WindowsApps\Jison.PlayIsland_2.1.1.0_x64__ndha305zb309a\PlayIslandCore.exe'
$other = 'C:\Temp\PlayIslandCore.exe'

Assert ([CoreOwn]::IsGitHubCorePath($github)) 'the GitHub core path is the LocalAppData install'
Assert (-not [CoreOwn]::IsGitHubCorePath($packaged)) 'a WindowsApps core is not the GitHub core'
Assert ([CoreOwn]::IsPackagedPath($packaged)) 'a WindowsApps core is packaged'
Assert (-not [CoreOwn]::IsPackagedPath($github)) 'the GitHub core is not packaged'
Assert ([CoreOwn]::Ours($githubDir, $github)) 'GitHub Settings owns the LocalAppData core'
Assert (-not [CoreOwn]::Ours($githubDir, $packaged)) 'GitHub Settings does not own the packaged core'
Assert ([CoreOwn]::Ours((Split-Path $packaged), $packaged)) 'Store Settings owns the packaged core'
Assert (-not [CoreOwn]::Ours((Split-Path $packaged), $github)) 'Store Settings does not own the GitHub core'
Assert (-not [CoreOwn]::Ours($githubDir, $other)) 'a core in another folder is not ours'
Assert ([CoreOwn]::Under($githubDir, (Join-Path $githubDir 'FaceHelper.exe'))) 'FaceHelper in the GitHub folder is under that folder'

if ($failed) { throw "$failed check(s) failed" }
Write-Host 'all core-own checks passed'
