// Which PlayIslandCore.exe belongs to this Settings. The GitHub install keeps it in
// %LOCALAPPDATA%\PlayIsland. The Store package keeps it in the package folder.
// C# 5, no newer syntax.
using System;
using System.IO;

public static class CoreOwn
{
    public static string Norm(string path)
    {
        if (string.IsNullOrEmpty(path)) return "";
        try { return Path.GetFullPath(path).TrimEnd('\\'); }
        catch (Exception) { return path.TrimEnd('\\'); }
    }

    public static bool Same(string a, string b)
    {
        return string.Equals(Norm(a), Norm(b), StringComparison.OrdinalIgnoreCase);
    }

    public static bool Under(string folder, string path)
    {
        string f = Norm(folder), p = Norm(path);
        if (f.Length == 0 || p.Length == 0) return false;
        return p.StartsWith(f + "\\", StringComparison.OrdinalIgnoreCase) || Same(p, f);
    }

    public static bool IsPackagedPath(string path)
    {
        string p = Norm(path);
        return p.IndexOf("\\WindowsApps\\", StringComparison.OrdinalIgnoreCase) >= 0;
    }

    public static string GitHubDir()
    {
        return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "PlayIsland");
    }

    public static string GitHubCore()
    {
        return Path.Combine(GitHubDir(), "PlayIslandCore.exe");
    }

    public static bool IsGitHubCorePath(string path)
    {
        return Same(path, GitHubCore()) || (Under(GitHubDir(), path) && string.Equals(Path.GetFileName(path), "PlayIslandCore.exe", StringComparison.OrdinalIgnoreCase));
    }

    // this Settings may start or stop only a core in its own program folder
    public static bool Ours(string bin, string processPath)
    {
        return Under(bin, processPath) && string.Equals(Path.GetFileName(processPath ?? ""), "PlayIslandCore.exe", StringComparison.OrdinalIgnoreCase);
    }
}
