# Builds dist\PlayIsland.msix from the Store binaries and signs it with a local test certificate.
#   powershell -ExecutionPolicy Bypass -File .\installer\msix\build.ps1 [-Flexible] [-SkipBuild]
# -Flexible: declare only HKCU\...\Policies\System as unvirtualized (needs the restricted capability unvirtualizedResources).
# The Microsoft Store re-signs the package. The test certificate is only for sideloading on this PC.
param([switch]$Flexible, [switch]$SkipBuild, [string]$Version)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$here = $PSScriptRoot; $installer = Split-Path $here -Parent; $repo = Split-Path $installer -Parent
$dist = Join-Path $repo 'dist'; $stage = Join-Path $here 'stage'; $assets = Join-Path $stage 'Assets'
if (-not $Version) { $Version = [regex]::Match([IO.File]::ReadAllText("$repo\rust\Cargo.toml"), '(?m)^version = "([^"]+)"').Groups[1].Value }
$pkgVer = (($Version -replace '[+-].*$') + '.0.0.0').Split('.')[0..3] -join '.'

if (-not $SkipBuild) {
  & "$installer\build.ps1" -Version $Version -Store
  if ($LASTEXITCODE) { throw 'Store build failed' }
}

# ---- tools: Windows SDK, or the NuGet package Microsoft.Windows.SDK.BuildTools ----
function Find-SdkTool([string]$name) {
  $hit = Get-Command $name -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Source
  if ($hit) { return $hit }
  $roots = @(
    "${env:ProgramFiles(x86)}\Windows Kits\10\bin",
    "$env:ProgramFiles\Windows Kits\10\bin",
    'C:\agent\tools\sdk-buildtools\bin'
  )
  foreach ($r in $roots) {
    if (-not (Test-Path $r)) { continue }
    $f = Get-ChildItem $r -Recurse -Filter $name -ErrorAction SilentlyContinue | Where-Object { $_.FullName -match '\\x64\\' } | Select-Object -First 1
    if ($f) { return $f.FullName }
  }
  throw "$name was not found. Install the Windows SDK or unpack Microsoft.Windows.SDK.BuildTools."
}
$makeappx = Find-SdkTool 'makeappx.exe'
$signtool = Find-SdkTool 'signtool.exe'

# ---- logos from the same drawing as installer\build.ps1 ----
function New-IconPng([int]$s) {
  $big = New-Object Drawing.Bitmap 1024, 1024; $g = [Drawing.Graphics]::FromImage($big); $g.SmoothingMode = 'AntiAlias'; $g.PixelOffsetMode = 'HighQuality'
  $c = { param($a, $h) [Drawing.Color]::FromArgb($a, [Drawing.ColorTranslator]::FromHtml($h)) }
  $fade = { param($a, $b) $q = New-Object Drawing.Drawing2D.LinearGradientBrush (New-Object Drawing.Point 0, 0), (New-Object Drawing.Point 0, 1024), $a, $b; $q.WrapMode = 'TileFlipXY'; $q }
  $pill = { param($x, $y, $w, $h, $brush) $q = New-Object Drawing.Drawing2D.GraphicsPath; $d = [Math]::Min($w, $h); $q.AddArc($x, $y, $d, $d, 180, 90); $q.AddArc($x + $w - $d, $y, $d, $d, 270, 90); $q.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90); $q.AddArc($x, $y + $h - $d, $d, $d, 90, 90); $q.CloseFigure(); $g.FillPath($brush, $q) }
  $p = New-Object Drawing.Drawing2D.GraphicsPath
  $p.AddBezier(512, 4, 150, 4, 4, 150, 4, 512); $p.AddBezier(4, 512, 4, 874, 150, 1020, 512, 1020); $p.AddBezier(512, 1020, 874, 1020, 1020, 874, 1020, 512); $p.AddBezier(1020, 512, 1020, 150, 874, 4, 512, 4); $p.CloseFigure()
  $g.FillPath((& $fade (& $c 255 '#FFFFFF') (& $c 255 '#E4E5E8')), $p); $g.SetClip($p)
  $black = New-Object Drawing.SolidBrush (& $c 255 '#0A0A0B'); $white = [Drawing.Brushes]::White
  if ($s -ge 48) {
    foreach ($k in 1..24) { & $pill (172 - 2 * $k) (412 - 2 * $k) (680 + 4 * $k) (268 + 4 * $k) (New-Object Drawing.SolidBrush (& $c 3 '#000000')) }
    & $pill 172 378 680 268 $black; & $pill 404 474 36 76 $white; & $pill 464 438 36 148 $white; & $pill 524 456 36 112 $white; & $pill 584 482 36 60 $white
  } else {
    & $pill 104 328 816 368 $black; & $pill 352 448 80 128 $white; & $pill 472 400 80 224 $white; & $pill 592 448 80 128 $white
  }
  $g.ResetClip(); $g.DrawPath((New-Object Drawing.Pen (& $c 46 '#000000'), 8), $p); $g.Dispose()
  $bmp = New-Object Drawing.Bitmap $s, $s; $g = [Drawing.Graphics]::FromImage($bmp); $g.InterpolationMode = 'HighQualityBicubic'; $g.PixelOffsetMode = 'HighQuality'; $g.DrawImage($big, 0, 0, $s, $s); $g.Dispose(); $big.Dispose()
  $ms = New-Object IO.MemoryStream; $bmp.Save($ms, [Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose(); , $ms.ToArray()
}
function Save-Png([string]$path, [int]$w, [int]$h) {
  $src = [Drawing.Image]::FromStream((New-Object IO.MemoryStream (, (New-IconPng ([Math]::Max($w, $h))))))
  $bmp = New-Object Drawing.Bitmap $w, $h; $g = [Drawing.Graphics]::FromImage($bmp); $g.Clear([Drawing.Color]::FromArgb(255, 10, 10, 11))
  $g.InterpolationMode = 'HighQualityBicubic'; $side = [Math]::Min($w, $h); $g.DrawImage($src, [int](($w - $side) / 2), [int](($h - $side) / 2), $side, $side)
  $g.Dispose(); $src.Dispose(); $bmp.Save($path, [Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
}

# ---- stage: programs and shipped files only; never the old scripts ----
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force $stage, $assets, (Join-Path $stage 'agents'), (Join-Path $stage 'models'), (Join-Path $stage 'rust\fonts') | Out-Null
$store = Join-Path $dist 'store'
if (-not (Test-Path "$store\PlayIsland.exe")) { throw "Build the Store copy first: installer\build.ps1 -Store" }
$ship = @(
  'PlayIsland.exe', 'PlayIslandCore.exe', 'FaceHelper.exe', 'FaceCam.dll',
  'buds.png', 'LICENSE', 'tick.wav', 'icon.png', 'icon.ico', 'version.txt',
  'agents\chime.wav', 'agents\timer-alert.wav',
  'models\face_detection_yunet_2023mar.onnx', 'models\face_recognition_sface_2021dec.onnx', 'models\README.md',
  'rust\fonts\LICENSES.txt'
)
foreach ($f in $ship) {
  $from = Join-Path $store $f
  if (-not (Test-Path $from)) { throw "missing $from" }
  $to = Join-Path $stage $f; New-Item -ItemType Directory -Force (Split-Path $to) | Out-Null
  Copy-Item $from $to -Force
}
$blocked = Get-ChildItem $stage -Recurse -File | Where-Object { $_.Name -match '\.(ps1|psm1|vbs|js|bat|cmd)$' -or $_.Name -in 'lock.ps1', 'fix.ps1', 'autologon.ps1', 'launcher.vbs', 'record-toggle.vbs' }
if ($blocked) { throw "Store package must not ship scripts: $($blocked.Name -join ', ')" }

Save-Png "$assets\StoreLogo.png" 50 50
Save-Png "$assets\Square44x44Logo.png" 44 44
Save-Png "$assets\Square44x44Logo.targetsize-44_altform-unplated.png" 44 44
Save-Png "$assets\Square71x71Logo.png" 71 71
Save-Png "$assets\Square150x150Logo.png" 150 150
Save-Png "$assets\Wide310x150Logo.png" 310 150
Save-Png "$assets\Square310x310Logo.png" 310 310

# ---- manifest ----
$xml = [IO.File]::ReadAllText("$here\AppxManifest.xml")
$xml = [regex]::Replace($xml, 'Version="[0-9.]+"', "Version=`"$pkgVer`"")
if ($Flexible) {
  $xml = $xml.Replace('<!-- FLEX_VIRTUALIZATION -->', @'
<virtualization:RegistryWriteVirtualization>
      <virtualization:ExcludedKeys>
        <virtualization:ExcludedKey>HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Policies\System</virtualization:ExcludedKey>
      </virtualization:ExcludedKeys>
    </virtualization:RegistryWriteVirtualization>
'@)
  $xml = $xml.Replace('<rescap:Capability Name="runFullTrust" />', "<rescap:Capability Name=`"runFullTrust`" />`r`n    <rescap:Capability Name=`"unvirtualizedResources`" />")
}
[IO.File]::WriteAllText("$stage\AppxManifest.xml", $xml)

New-Item -ItemType Directory -Force $dist | Out-Null
$msix = Join-Path $dist $(if ($Flexible) { 'PlayIsland-flexible.msix' } else { 'PlayIsland.msix' })
if (Test-Path $msix) { Remove-Item $msix -Force }
& $makeappx pack /d $stage /p $msix /o
if ($LASTEXITCODE) { throw "makeappx failed: $LASTEXITCODE" }

# ---- test certificate: subject must match Package/Identity/Publisher exactly ----
$publisher = 'CN=7FC923EE-85A7-4405-8744-6AD191CC927A'
$cert = Get-ChildItem Cert:\CurrentUser\My | Where-Object { $_.Subject -eq $publisher -and $_.FriendlyName -eq 'PlayIsland MSIX test' } | Select-Object -First 1
if (-not $cert) {
  $cert = New-SelfSignedCertificate -Type Custom -Subject $publisher -KeyUsage DigitalSignature -FriendlyName 'PlayIsland MSIX test' -CertStoreLocation 'Cert:\CurrentUser\My' -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}') -NotAfter (Get-Date).AddYears(2)
}
$cer = Join-Path $dist 'PlayIsland-test.cer'
Export-Certificate -Cert $cert -FilePath $cer | Out-Null
& $signtool sign /fd SHA256 /sha1 $cert.Thumbprint /td SHA256 $msix
if ($LASTEXITCODE) { throw "signtool failed: $LASTEXITCODE" }

"Built $msix"
"Test certificate: $cer"
"Trust it once (admin): Import-Certificate -FilePath `"$cer`" -CertStoreLocation Cert:\LocalMachine\TrustedPeople"
"Sideload: Add-AppxPackage `"$msix`""
"The Microsoft Store re-signs the package; do not upload the test-signed file as the Store submission if Partner Center asks for an unsigned package."
