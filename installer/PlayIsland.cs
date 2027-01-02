// PlayIsland.exe: one-file installer + launcher. Built by installer\build.ps1 with the .NET Framework csc
// (C# 5, no newer syntax). The app files ride along as an embedded zip ("app.zip").
//   First run / newer version: copies the app to %LOCALAPPDATA%\PlayIsland, adds a Start menu shortcut
//   and an Apps & features entry, then opens the Settings window (Settings.cs).
//   Later runs: just opens Settings.   /uninstall: Settings' uninstall flow.   /quiet: install or update only.
using System;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Reflection;
using System.Windows.Forms;
using Microsoft.Win32;

[assembly: AssemblyTitle("PlayIsland")]
[assembly: AssemblyProduct("PlayIsland")]
[assembly: AssemblyDescription("Dynamic Island and lock screen for Windows")]

static class Program
{
    static string Dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "PlayIsland");

    [STAThread]
    static int Main(string[] args)
    {
        try
        {
            Environment.CurrentDirectory = Path.GetTempPath();   // an update starts in the folder of the old version, and a folder somebody stands in cannot go
            string arg = args.Length > 0 ? args[0].TrimStart('/', '-').ToLowerInvariant() : "";
#if STORE
            // Store / MSIX: programs stay in the package. Nothing is unpacked. Data still lives in %LOCALAPPDATA%\PlayIsland
            string pkg = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location);
            Sys.Bin = pkg; Sys.Root = Dir; Directory.CreateDirectory(Dir); Lang.Load();
            if (arg == "home") { SettingsUi.RunHome(); return 0; }
            if (arg == "logon") { if (Sys.SettleGitHubCore()) Process.Start(Path.Combine(pkg, "PlayIslandCore.exe"), "--logon"); return 0; }
            if (arg == "uninstall") { Sys.Uninstall(); return 0; }
            try { File.WriteAllText(Path.Combine(Dir, "version.txt"), ReadResText("version.txt")); } catch (Exception e) { Sys.Log("writing version.txt", e); }
            if (!Sys.Off && Sys.SettleGitHubCore() && !Sys.Running()) Sys.StartLock();
            SettingsUi.Run(ReadResText("version.txt"), arg);
            return 0;
#else
            if (arg == "home") { Sys.Root = Dir; Sys.Bin = Dir; Lang.Load(); SettingsUi.RunHome(); return 0; }   // the Home editor, opened by the island
            if (arg == "logon") { Sys.Root = Dir; Sys.Bin = Dir; if (Sys.SettlePackagedCore()) Process.Start(Path.Combine(Dir, "PlayIslandCore.exe"), "--logon"); return 0; }
            bool uninstall = arg == "uninstall", quiet = arg == "quiet";   // quiet: install/update only, no prompt, no window
            Sys.Root = Dir; Sys.Bin = Dir; Lang.Load();
            string self = Assembly.GetExecutingAssembly().Location;
            string ver = ReadResText("version.txt");
            string verFile = Path.Combine(Dir, "version.txt");
            string installed = File.Exists(verFile) ? File.ReadAllText(verFile).Trim() : null;
            bool inDir = string.Equals(Path.GetDirectoryName(self).TrimEnd('\\'), Dir.TrimEnd('\\'), StringComparison.OrdinalIgnoreCase);

            string exeDir = Path.GetDirectoryName(self);
            // dev / portable: an exe in the source folder uses that folder, no install
            if (!inDir && !quiet && File.Exists(Path.Combine(exeDir, @"rust\Cargo.toml")))
            {
                Sys.Root = exeDir; Sys.Bin = exeDir;
                if (uninstall) Sys.Uninstall(); else SettingsUi.Run("dev");
                return 0;
            }
            // an install with the names of before 2.1.1
            var was = new Older { Log = (w, e) => Sys.Log("moving from the old names: " + w, e) }; bool older = was.Exists, bring = older && installed == null && !was.IsMoved; if (bring) installed = was.Version;
            if (!uninstall && (installed != ver || bring))
            {
                if (installed == null && !quiet && MessageBox.Show(
                        string.Format(Lang.T("Install PlayIsland for this user?\n\nIt goes to {0} and needs no admin rights.\n\nPlayIsland is a cosmetic lock screen, not real security."), Dir),
                        "PlayIsland", MessageBoxButtons.OKCancel, MessageBoxIcon.Information) != DialogResult.OK)
                    return 1;
                bool wasRunning = StopLock();
                if (older)
                    try { wasRunning |= was.Stop(); if (bring) was.Bring(); }
                    catch (Exception e)
                    {
                        // nothing was changed: the old version goes on
                        Sys.Root = was.Dir; Sys.Log("moving from the old names", e); if (wasRunning) was.Start(); if (quiet) return 2;
                        MessageBox.Show(Lang.T("PlayIsland could not move your settings, so the old version stays. Restart the PC and try again.") + "\n\n" + e.Message, "PlayIsland", MessageBoxButtons.OK, MessageBoxIcon.Warning); return 2;
                    }
                string exe = Path.Combine(Dir, "PlayIsland.exe");
                try
                {
                    Directory.CreateDirectory(Dir);
                    if (installed != null) File.WriteAllText(Path.Combine(Dir, "updated.txt"), installed);   // Settings then shows what is new, not the whole tour
                    Extract();
                    if (!inDir) CopyRetry(self, exe);
                    File.WriteAllText(verFile, ver);
                }
                catch (Exception) { if (bring && wasRunning) was.Start(); throw; }   // a full disk, for example: the old version is still whole, and the next try begins again
                Sys.Shortcut(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), "PlayIsland.lnk"), exe, "", Dir, "PlayIsland settings");
                Register(exe, ver);
                if (older) was.Tidy(() => { Sys.SetStartup(true); return Sys.StartsWithWindows(); });
                if (wasRunning) Sys.StartLock();   // update: bring the lock back on the new files
                if (older)
                {
                    // the old folder goes only when the new island is there
                    if (bring) was.Done(); bool up = !wasRunning; for (int i = 0; i < 60 && !up; i++) { System.Threading.Thread.Sleep(250); up = Sys.Running(); }
                    if (up) was.Drop(); else Sys.Log("the new island did not start", new Exception("the old folder stays until the next update"));
                }
            }
            if (quiet) return 0;
            // ran from Downloads / temp: open the installed copy, so the taskbar, pins and later updates use it
            if (!inDir && !uninstall) { Process.Start(Path.Combine(Dir, "PlayIsland.exe")); return 0; }
            if (uninstall) { Sys.Root = Dir; Sys.Uninstall(); return 0; }
            Sys.Root = Dir; Sys.Bin = Dir;
            try { Sys.MoveStartupToTask(); } catch (Exception e) { Sys.Log("moving Start with Windows to a logon task", e); }
            Sys.SettlePackagedCore();
            SettingsUi.Run(ver, arg);
            return 0;
#endif
        }
        catch (Exception e)
        {
            MessageBox.Show(Lang.T("PlayIsland could not start") + ":\n\n" + e.Message, "PlayIsland", MessageBoxButtons.OK, MessageBoxIcon.Error);
            return 2;
        }
    }

    // an update started from Settings: the old PlayIsland.exe is still closing, so retry for a few seconds
    static void CopyRetry(string from, string to)
    {
        Replace(to, () => File.Copy(from, to, true));
    }
    // A program that runs cannot be overwritten, but it can be moved away: an open Settings window, or a hook of Claude, must not stop an update. It goes on with the old file until it is closed
    static void Replace(string file, Action write)
    {
        for (int i = 0; ; i++)
        {
            try { write(); return; }
            catch (Exception e)
            {
                if (!(e is IOException || e is UnauthorizedAccessException) || i >= 40) throw;
                if (i == 12) try { File.Move(file, Path.Combine(Path.GetTempPath(), "PlayIsland-removed-" + Guid.NewGuid().ToString("N") + ".exe")); } catch (Exception me) { Sys.Log("moving " + Path.GetFileName(file) + " away", me); }
                System.Threading.Thread.Sleep(250);
            }
        }
    }

    static string ReadResText(string name)
    {
        using (var s = Assembly.GetExecutingAssembly().GetManifestResourceStream(name))
        using (var r = new StreamReader(s)) return r.ReadToEnd().Trim();
    }

    // app files only; user data (password.txt, face.dat, style.json, pictures) is never in the zip, so it survives updates
    static void Extract()
    {
        using (var s = Assembly.GetExecutingAssembly().GetManifestResourceStream("app.zip"))
        using (var z = new ZipArchive(s, ZipArchiveMode.Read))
        {
            string root = Path.GetFullPath(Dir) + "\\";
            foreach (var e in z.Entries)
            {
                if (string.IsNullOrEmpty(e.Name)) continue;
                string dest = Path.GetFullPath(Path.Combine(Dir, e.FullName.Replace('/', '\\')));
                if (!dest.StartsWith(root, StringComparison.OrdinalIgnoreCase)) continue;   // no ..\ escapes
                Directory.CreateDirectory(Path.GetDirectoryName(dest));
                if (e.FullName == "version.txt") continue;   // written last, when all of it is there: an install that stopped halfway must begin again
                Replace(dest, () => { using (var i = e.Open()) using (var o = File.Create(dest)) i.CopyTo(o); });
            }
        }
    }

    // a running program cannot be replaced
    static bool StopLock()
    {
        bool any = Sys.Running(); Sys.StopLock();
        foreach (var p in Process.GetProcessesByName("FaceHelper")) using (p) try { if (Older.PathOf(p.Id).StartsWith(Dir + "\\", StringComparison.OrdinalIgnoreCase)) { p.Kill(); p.WaitForExit(3000); } } catch (Exception e) { Sys.Log("stopping FaceHelper before the update", e); }
        return any;
    }

    static void Register(string exe, string ver)
    {
        using (var k = Registry.CurrentUser.CreateSubKey(@"Software\Microsoft\Windows\CurrentVersion\Uninstall\PlayIsland"))
        {
            k.SetValue("DisplayName", "PlayIsland");
            k.SetValue("DisplayVersion", ver);
            k.SetValue("Publisher", "lamjs06 (PlayIsland)");
            k.SetValue("DisplayIcon", exe);
            k.SetValue("InstallLocation", Dir);
            k.SetValue("UninstallString", "\"" + exe + "\" /uninstall");
            k.SetValue("NoModify", 1, RegistryValueKind.DWord);
            k.SetValue("NoRepair", 1, RegistryValueKind.DWord);
        }
    }
}
