using System.IO;
using System.Windows;

namespace MonitorTelefonoTurbo;

public partial class App : System.Windows.Application
{
    protected override async void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);

        var (adbPath, scrcpyPath) = RuntimeTools.EnsureExtracted();
        if (string.IsNullOrEmpty(adbPath) || !File.Exists(adbPath))
        {
            System.Windows.MessageBox.Show(
                "No se encontró ni se pudo inicializar adb.exe.",
                "Error de inicio",
                MessageBoxButton.OK,
                MessageBoxImage.Error);
            Shutdown(1);
            return;
        }

        var engine = new AdbEngine(adbPath, scrcpyPath);
        var win = new MainWindow(engine);

        if (e.Args.Contains("--test-once", StringComparer.OrdinalIgnoreCase))
        {
            var devs = await engine.ListDevicesAsync();
            Console.WriteLine(
                $"TURBO_CSHARP_OK | devices={devs.Count} | adb={File.Exists(adbPath)} | scrcpy={(!string.IsNullOrEmpty(scrcpyPath) && File.Exists(scrcpyPath))}");
            engine.Dispose();
            win.Close();
            Shutdown(0);
            return;
        }

        MainWindow = win;
        win.Show();
    }
}
