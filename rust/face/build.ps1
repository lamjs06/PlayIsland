# Builds FaceCam.dll and FaceHelper.exe into -Out with the compiler that ships with Windows.
param([Parameter(Mandatory)][string]$Out, [string]$Info)
$ErrorActionPreference = 'Stop'; $fw = [Runtime.InteropServices.RuntimeEnvironment]::GetRuntimeDirectory(); $wm = "$env:windir\System32\WinMetadata"
$refs = @("/r:$fw\System.Runtime.dll", "/r:$fw\System.Runtime.WindowsRuntime.dll") + ('Foundation', 'Graphics', 'Media', 'Storage', 'Security', 'AI' | % { "/r:$wm\Windows.$_.winmd" })
New-Item -ItemType Directory -Force $Out | Out-Null
# the name and the version that Windows shows; facecam.cs itself stays as it is
function New-Info($name, $text) { $f = "$Out\$name.info.cs"; Set-Content $f "[assembly: System.Reflection.AssemblyTitle(`"$text`")]`n[assembly: System.Reflection.AssemblyProduct(`"PlayIsland`")]`n[assembly: System.Reflection.AssemblyDescription(`"$text`")]" -Encoding ASCII; @($f) + @($Info | ? { $_ }) }
& "$fw\csc.exe" /nologo /target:library "/out:$Out\FaceCam.dll" $refs "$PSScriptRoot\..\..\facecam.cs" (New-Info 'FaceCam' 'PlayIsland face unlock camera'); if ($LASTEXITCODE) { throw 'FaceCam.dll' }
& "$fw\csc.exe" /nologo /target:winexe /optimize "/out:$Out\FaceHelper.exe" "/r:$Out\FaceCam.dll" $refs /r:System.Windows.Forms.dll /r:System.Drawing.dll "$PSScriptRoot\FaceHelper.cs" (New-Info 'FaceHelper' 'PlayIsland face unlock'); if ($LASTEXITCODE) { throw 'FaceHelper.exe' }
