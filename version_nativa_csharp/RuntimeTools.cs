using System.IO;
using System.IO.Compression;
using System.Reflection;

namespace MonitorTelefonoTurbo;

public static class RuntimeTools
{
    public static string AppBaseDir => AppContext.BaseDirectory;

    public static (string? AdbPath, string? ScrcpyPath) EnsureExtracted()
    {
        string cacheRoot = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "MonitorTelefonoTurbo",
            "runtime_v3");

        string cachedAdb = Path.Combine(cacheRoot, "adb", "adb.exe");
        string cachedScrcpy = Path.Combine(cacheRoot, "scrcpy", "scrcpy.exe");
        string cachedServer = Path.Combine(cacheRoot, "scrcpy", "scrcpy-server");

        if (!File.Exists(cachedAdb) || !File.Exists(cachedScrcpy) || !File.Exists(cachedServer))
        {
            try
            {
                using Stream? resStream = Assembly.GetExecutingAssembly().GetManifestResourceStream("runtime_tools.zip");
                if (resStream != null)
                {
                    Directory.CreateDirectory(cacheRoot);
                    using var archive = new ZipArchive(resStream, ZipArchiveMode.Read);
                    archive.ExtractToDirectory(cacheRoot, overwriteFiles: true);
                }
            }
            catch
            {
                // Si hay otra instancia extrayendo simultáneamente, continuamos con rutas de respaldo
            }
        }

        string? adb = File.Exists(cachedAdb) ? cachedAdb : FindSystemAdb();
        string? scrcpy = File.Exists(cachedScrcpy) ? cachedScrcpy : FindSystemScrcpy();
        return (adb, scrcpy);
    }

    private static string? FindSystemAdb()
    {
        string local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        string[] candidates =
        [
            Path.Combine(AppBaseDir, "adb", "adb.exe"),
            Path.Combine(local, "Android", "Sdk", "platform-tools", "adb.exe"),
            @"C:\platform-tools\adb.exe",
            @"C:\adb\adb.exe"
        ];
        foreach (string c in candidates)
        {
            if (File.Exists(c)) return c;
        }
        return null;
    }

    private static string? FindSystemScrcpy()
    {
        string local = Path.Combine(AppBaseDir, "scrcpy", "scrcpy.exe");
        return File.Exists(local) ? local : null;
    }
}
