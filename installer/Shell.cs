// Shortcuts and the logon task, straight from Windows: no script host and no other program is started for them.
using System;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.ComTypes;
using System.Text;

static class Link
{
    [ComImport, Guid("00021401-0000-0000-C000-000000000046")] class ShellLink { }
    [ComImport, InterfaceType(ComInterfaceType.InterfaceIsIUnknown), Guid("000214F9-0000-0000-C000-000000000046")]
    interface IShellLinkW
    {
        void GetPath([Out, MarshalAs(UnmanagedType.LPWStr)] StringBuilder s, int n, IntPtr find, uint how); void GetIDList(out IntPtr p); void SetIDList(IntPtr p);
        void GetDescription([Out, MarshalAs(UnmanagedType.LPWStr)] StringBuilder s, int n); void SetDescription([MarshalAs(UnmanagedType.LPWStr)] string s);
        void GetWorkingDirectory([Out, MarshalAs(UnmanagedType.LPWStr)] StringBuilder s, int n); void SetWorkingDirectory([MarshalAs(UnmanagedType.LPWStr)] string s);
        void GetArguments([Out, MarshalAs(UnmanagedType.LPWStr)] StringBuilder s, int n); void SetArguments([MarshalAs(UnmanagedType.LPWStr)] string s);
        void GetHotkey(out short k); void SetHotkey(short k); void GetShowCmd(out int c); void SetShowCmd(int c);
        void GetIconLocation([Out, MarshalAs(UnmanagedType.LPWStr)] StringBuilder s, int n, out int i); void SetIconLocation([MarshalAs(UnmanagedType.LPWStr)] string s, int i);
        void SetRelativePath([MarshalAs(UnmanagedType.LPWStr)] string s, uint r); void Resolve(IntPtr h, uint how); void SetPath([MarshalAs(UnmanagedType.LPWStr)] string s);
    }
    public static void Make(string lnk, string target, string arguments, string workDir, string description)
    {
        var l = (IShellLinkW)new ShellLink(); l.SetPath(target); l.SetArguments(arguments ?? ""); l.SetWorkingDirectory(workDir); if (description != null) l.SetDescription(description);
        ((IPersistFile)l).Save(lnk, true);
    }
    // what a shortcut starts; "" when it cannot be read
    public static string Target(string lnk)
    {
        try { var l = (IShellLinkW)new ShellLink(); ((IPersistFile)l).Load(lnk, 0); var s = new StringBuilder(1024); l.GetPath(s, s.Capacity, IntPtr.Zero, 4); return s.ToString(); }
        catch (Exception) { return ""; }
    }
    // the same shortcut, for a program that has moved
    public static void Point(string lnk, string target, string workDir)
    {
        var l = (IShellLinkW)new ShellLink(); ((IPersistFile)l).Load(lnk, 2); l.SetPath(target); l.SetWorkingDirectory(workDir); l.SetIconLocation(target, 0); ((IPersistFile)l).Save(lnk, true);
    }
}

static class Tasks
{
    static dynamic Root() { dynamic s = Activator.CreateInstance(Type.GetTypeFromProgID("Schedule.Service")); s.Connect(); return s.GetFolder("\\"); }
    public static bool Has(string name) { try { return Root().GetTask(name) != null; } catch (Exception) { return false; } }
    public static string Command(string name)
    {
        try { dynamic t = Root().GetTask(name); return (string)t.Definition.Actions[1].Path; } catch (Exception) { return ""; }
    }
    // 6: make it or replace it; 3: runs only while this user is signed in, so no password is asked for
    public static void Add(string name, string xml) { Root().RegisterTask(name, xml, 6, null, null, 3, null); }
    public static bool Remove(string name) { if (!Has(name)) return true; try { Root().DeleteTask(name, 0); } catch (Exception) { } return !Has(name); }
}
