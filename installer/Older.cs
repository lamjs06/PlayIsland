// The move from the names of before 2.1.1. This is the only place that still knows them:
//   %LOCALAPPDATA%\FakeLock         ->  %LOCALAPPDATA%\PlayIsland
//   FakeLock.exe, FakeLockR.exe     ->  PlayIsland.exe, PlayIslandCore.exe
//   logon task, Startup shortcut, Apps & features entry "FakeLock"  ->  "PlayIsland"
//   %USERPROFILE%\.fakelock         ->  %USERPROFILE%\.playisland
// Everything is copied and checked first. Until then the old version is not touched, so when something fails it still works.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using Microsoft.Win32;

class Older
{
    const string App = "FakeLock.exe", Core = "FakeLockR.exe", NewApp = "PlayIsland.exe", NewCore = "PlayIslandCore.exe", Moved = "moved-to-playisland.txt";
    // the tests give other places; these are the real ones
    public string Dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "FakeLock");
    public string New = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "PlayIsland");
    public string Home = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), Startup = Environment.GetFolderPath(Environment.SpecialFolder.Startup);
    public string[] Links = { Environment.GetFolderPath(Environment.SpecialFolder.Programs), Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory),
        Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), @"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar") };
    public string Task = "FakeLock", Key = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\FakeLock";
    public string Alone = @"Local\FakeLockScreen";   // held by the island while it runs
    public int Tries = 20;
    public Action<string, Exception> Log = delegate { };

    // files of the program itself, also of 1.x. They are not data and do not come along
    static readonly string[] Files = { App, App + ".old", Core, "FaceHelper.exe", "FaceCam.dll", "lock.ps1", "winl.cs", "facecam.cs", "launcher.vbs", "record-toggle.vbs", @"agents\agent-usage.ps1", "version.txt", "updated.txt", "request.txt", "restarts.txt", Moved };
    static bool IsProgram(string rel) { return Files.Contains(rel, StringComparer.OrdinalIgnoreCase) || rel.StartsWith(@"models\", StringComparison.OrdinalIgnoreCase); }
    // made again by itself: a file of these that is in use must not stop the move
    static bool IsLoose(string rel) { return new[] { @"cache\", @"lyrics\", @"widgets\", "log-rust", "log.txt", "log.old" }.Any(s => rel.StartsWith(s, StringComparison.OrdinalIgnoreCase)); }

    public bool Exists { get { return new[] { App, Core, "lock.ps1", "style.json", "password.txt", Moved }.Any(f => File.Exists(Path.Combine(Dir, f))); } }
    public bool IsMoved { get { return File.Exists(Path.Combine(Dir, Moved)); } }
    public string Version { get { try { return File.ReadAllText(Path.Combine(Dir, "version.txt")).Trim(); } catch (Exception) { return "1.0"; } } }

    // ---- the old programs ----
    [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr OpenProcess(int access, bool inherit, int pid);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern bool QueryFullProcessImageNameW(IntPtr h, int kind, StringBuilder s, ref int n);
    [DllImport("ntdll.dll")] static extern int NtQueryInformationProcess(IntPtr h, int what, IntPtr buf, int size, out int need);
    static T Ask<T>(int pid, Func<IntPtr, T> f) { IntPtr h = OpenProcess(0x1000, false, pid); if (h == IntPtr.Zero) return default(T); try { return f(h); } finally { CloseHandle(h); } }
    public static string PathOf(int pid) { return Ask(pid, h => { var s = new StringBuilder(1024); int n = s.Capacity; return QueryFullProcessImageNameW(h, 0, s, ref n) ? s.ToString() : ""; }) ?? ""; }
    static string CommandLine(int pid)
    {
        return Ask(pid, h => {
            int n; NtQueryInformationProcess(h, 60, IntPtr.Zero, 0, out n); if (n <= 0 || n > 1 << 20) return ""; IntPtr b = Marshal.AllocHGlobal(n);
            try { return NtQueryInformationProcess(h, 60, b, n, out n) == 0 ? Marshal.PtrToStringUni(Marshal.ReadIntPtr(b, IntPtr.Size), (ushort)Marshal.ReadInt16(b) / 2) : ""; } finally { Marshal.FreeHGlobal(b); } }) ?? "";
    }
    // ends what still runs from the old folder. True: the island was on. Throws when it may not, for example because it runs as administrator
    public bool Stop()
    {
        Mutex m; bool on; try { on = Mutex.TryOpenExisting(Alone, out m); if (on) m.Dispose(); } catch (UnauthorizedAccessException) { on = true; } string script = "-File \"" + Path.Combine(Dir, "lock.ps1") + "\"";
        foreach (var p in Process.GetProcesses()) using (p)
        {
            string exe = PathOf(p.Id); bool ours = exe.StartsWith(Dir + "\\", StringComparison.OrdinalIgnoreCase), core = ours && Path.GetFileName(exe).Equals(Core, StringComparison.OrdinalIgnoreCase);
            // 1.x ran as a script
            if (!ours && exe.StartsWith(Environment.GetFolderPath(Environment.SpecialFolder.System), StringComparison.OrdinalIgnoreCase) && CommandLine(p.Id).IndexOf(script, StringComparison.OrdinalIgnoreCase) >= 0) ours = core = true;
            if (!ours) continue;
            // Settings that started this update is closing by itself
            if (!core && p.WaitForExit(8000)) continue;
            try { p.Kill(); } catch (Exception) { if (PathOf(p.Id) != "") throw; } p.WaitForExit(5000);
        }
        return on;
    }
    public void Start() { try { string f = Path.Combine(Dir, Core); if (File.Exists(f)) Process.Start(new ProcessStartInfo(f) { WorkingDirectory = Dir, UseShellExecute = false }); } catch (Exception e) { Log("starting the old version again", e); } }

    // ---- the data ----
    static string Sum(string f) { using (var s = new FileStream(f, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete)) using (var h = SHA256.Create()) return Convert.ToBase64String(h.ComputeHash(s)); }
    static void Copy(string from, string to)
    {
        using (var i = new FileStream(from, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete)) using (var o = File.Create(to)) i.CopyTo(o);
        if (Sum(from) != Sum(to)) throw new IOException("The copy is not the same: " + Path.GetFileName(from)); File.SetLastWriteTimeUtc(to, File.GetLastWriteTimeUtc(from));
    }
    void Try(Action a) { for (int i = 0; ; i++) try { a(); return; } catch (Exception e) { if (!(e is IOException || e is UnauthorizedAccessException) || i >= Tries) throw; Thread.Sleep(250); } }
    // password, face, settings, pictures, notes, and every file that is not known. Afterwards the new folder has them all; the old one is as it was
    public void Bring()
    {
        string part = New + ".moving"; if (Directory.Exists(part)) Try(() => Directory.Delete(part, true)); Directory.CreateDirectory(part);
        foreach (string f in Directory.GetFiles(Dir, "*", SearchOption.AllDirectories))
        {
            string rel = f.Substring(Dir.Length + 1), to = Path.Combine(part, rel); if (IsProgram(rel)) continue; Directory.CreateDirectory(Path.GetDirectoryName(to));
            if (IsLoose(rel)) try { Copy(f, to); } catch (Exception) { try { File.Delete(to); } catch (Exception) { } } else Try(() => Copy(f, to));
        }
        Settings(Path.Combine(part, "style.json"));
        if (!Directory.Exists(New)) try { Directory.Move(part, New); return; } catch (IOException) { } catch (UnauthorizedAccessException) { }   // a virus scanner looks at it: file by file then
        foreach (string f in Directory.GetFiles(part, "*", SearchOption.AllDirectories)) { string to = Path.Combine(New, f.Substring(part.Length + 1)); Directory.CreateDirectory(Path.GetDirectoryName(to)); Try(() => { File.Copy(f, to, true); if (Sum(f) != Sum(to)) throw new IOException("The copy is not the same: " + Path.GetFileName(f)); }); }
        try { Directory.Delete(part, true); } catch (Exception e) { Log("deleting the helper folder", e); }
    }
    // a wallpaper that lies in the old folder is now in the new one
    void Settings(string f)
    {
        if (!File.Exists(f)) return;
        try
        {
            var json = new System.Web.Script.Serialization.JavaScriptSerializer(); var v = json.DeserializeObject(File.ReadAllText(f)); bool hit = false; Func<object, object> walk = null;
            walk = o => {
                var s = o as string; if (s != null) { if (!s.StartsWith(Dir, StringComparison.OrdinalIgnoreCase) || s.Length > Dir.Length && s[Dir.Length] != '\\' && s[Dir.Length] != '/') return s; hit = true; return New + s.Substring(Dir.Length); }
                var d = o as Dictionary<string, object>; if (d != null) { foreach (string k in d.Keys.ToArray()) d[k] = walk(d[k]); return d; }
                var a = o as object[]; if (a != null) for (int i = 0; i < a.Length; i++) a[i] = walk(a[i]); return o; };
            v = walk(v); if (hit) File.WriteAllText(f, json.Serialize(v), new UTF8Encoding(true));
        }
        catch (Exception e) { Log("the folders in style.json", e); }   // damaged settings: the app keeps them aside and starts with the defaults
    }

    // ---- what points at the old names ----
    // `boot` turns Start with Windows on for the new names and says whether it is on. The old one goes only then, so there are never two and never none
    public void Tidy(Func<bool> boot)
    {
        string lnk = Path.Combine(Startup, "FakeLock.lnk");
        if (File.Exists(lnk) || Tasks.Has(Task))
        {
            if (boot()) { Do("the old Startup shortcut", () => File.Delete(lnk)); if (!Tasks.Remove(Task)) Log("the old logon task", new Exception("it stays, but what it starts is gone")); }
            else Log("Start with Windows", new Exception("it could not be moved"));
        }
        foreach (string dir in Links) if (Directory.Exists(dir)) foreach (string f in Directory.GetFiles(dir, "*.lnk")) Do(f, () => {
            if (!Link.Target(f).Equals(Path.Combine(Dir, App), StringComparison.OrdinalIgnoreCase)) return; Link.Point(f, Path.Combine(New, NewApp), New);
            string name = Path.Combine(dir, "PlayIsland.lnk"); if (Path.GetFileName(f).Equals("FakeLock.lnk", StringComparison.OrdinalIgnoreCase) && !dir.EndsWith("TaskBar")) { if (File.Exists(name)) File.Delete(f); else File.Move(f, name); } });
        Do("the old Apps & features entry", () => Registry.CurrentUser.DeleteSubKeyTree(Key, false));
        string from = Path.Combine(Home, ".fakelock"), to = Path.Combine(Home, ".playisland"); Do("the agent folder", () => { if (Directory.Exists(from) && !Directory.Exists(to)) Directory.Move(from, to); });
        var set = new List<string> { Path.Combine(Home, @".claude\settings.json"), Path.Combine(Home, @".claude\settings.local.json") }; string more = Path.Combine(Home, @".copilot\hooks"); if (Directory.Exists(more)) set.AddRange(Directory.GetFiles(more, "*.json"));
        foreach (string f in set) if (File.Exists(f)) Do("the agent hooks in " + Path.GetFileName(f), () => Hooks(f));
    }
    void Do(string what, Action a) { try { a(); } catch (Exception e) { Log(what, e); } }
    // Claude Code and Copilot start the old program by its path. Only this path changes, and the file is kept as it was beside it
    static void Hooks(string f)
    {
        string old = File.ReadAllText(f), sep = @"(\\\\|\\|/)"; string now = Regex.Replace(old, "((?:AppData" + sep + "Local|%LOCALAPPDATA%|LOCALAPPDATA)" + sep + ")FakeLock" + sep + @"FakeLockR\.exe", m => m.Groups[1].Value + "PlayIsland" + m.Groups[4].Value + NewCore, RegexOptions.IgnoreCase);
        if (now == old) return; bool bom = File.ReadAllBytes(f).Take(3).SequenceEqual(new byte[] { 0xEF, 0xBB, 0xBF });
        File.Copy(f, f + ".before-playisland-" + DateTime.Now.ToString("yyyyMMddHHmmss"), true); string tmp = f + ".playisland-tmp"; File.WriteAllText(tmp, now, new UTF8Encoding(bom)); File.Replace(tmp, f, null);
    }

    // the data is in the new folder: this one is only a copy now
    public void Done() { Do("marking the old folder", () => File.WriteAllText(Path.Combine(Dir, Moved), "PlayIsland is now in " + New)); }
    // deletes the old folder, but only one whose data was moved. From another one, made by an old installer later, only the programs go
    public void Drop()
    {
        if (IsMoved) try { int n = Tries; Tries = Math.Min(n, 8); try { Try(() => Directory.Delete(Dir, true)); return; } finally { Tries = n; } } catch (Exception e) { Log("deleting the old folder", e); Done(); }
        foreach (string f in Files.Where(f => f != Moved)) try { File.Delete(Path.Combine(Dir, f)); } catch (Exception e) { Log("deleting the old " + f, e); }
    }
}
