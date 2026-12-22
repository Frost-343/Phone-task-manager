using System.ComponentModel;

namespace MonitorTelefonoTurbo;

public sealed record DeviceEntry(
    string Serial,
    string State,
    string Model,
    string Transport,
    string Label);

public sealed record ActionResult(
    bool Ok,
    string Message,
    string? ExtraPath = null);

public sealed class ProcessItem : INotifyPropertyChanged
{
    private bool _isSelected;

    public ProcessItem(
        int pid,
        string name,
        string package,
        bool stoppable,
        double cpuPct,
        double memPct)
    {
        Pid = pid;
        Name = name;
        Package = package;
        Stoppable = stoppable;
        CpuPct = cpuPct;
        MemPct = memPct;
    }

    public int Pid { get; }
    public string Name { get; }
    public string Package { get; }
    public bool Stoppable { get; }
    public double CpuPct { get; }
    public double MemPct { get; }

    public bool IsSelected
    {
        get => _isSelected;
        set
        {
            if (_isSelected == value) return;
            _isSelected = value;
            PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(nameof(IsSelected)));
        }
    }

    public string KindLabel => Stoppable ? "App detenible" : "Sistema";
    public string CpuDisplay => $"{CpuPct:0.0}%";
    public string MemDisplay => $"{MemPct:0.0}%";

    public event PropertyChangedEventHandler? PropertyChanged;
}

public sealed record RemoteFileItem(
    string Name,
    string FullPath,
    bool IsDir,
    long SizeBytes,
    string SizeDisplay,
    string ModifiedDisplay,
    string KindDisplay)
{
    public string DisplayName => IsDir ? $"📁  {Name}" : $"{GetIcon()}  {Name}";

    private string GetIcon()
    {
        string ext = System.IO.Path.GetExtension(Name).ToLowerInvariant();
        return ext switch
        {
            ".jpg" or ".jpeg" or ".png" or ".webp" or ".gif" or ".heic" => "🖼",
            ".mp4" or ".mkv" or ".mov" or ".avi" or ".webm" => "🎬",
            ".mp3" or ".wav" or ".flac" or ".ogg" or ".m4a" or ".opus" => "🎵",
            ".apk" => "📦",
            ".zip" or ".rar" or ".7z" or ".tar" or ".gz" => "🗜",
            _ => "📄"
        };
    }
}

public sealed record FolderUsageItem(
    string Label,
    long SizeKb,
    string SizeDisplay);

public sealed record HistorySample(
    double EpochSec,
    string TimeStr,
    double CpuPct,
    int RamUsedPct,
    int RamFreeMb,
    int? BatteryPct,
    double? TempC,
    double RxKbps,
    double TxKbps,
    long RxBytes,
    long TxBytes,
    int HealthScore);

public sealed record HistorySummary(
    int Count,
    string Duration,
    double CpuAvg,
    double CpuMax,
    double RamAvgPct,
    int RamMinFreeMb,
    double? TempAvg,
    double? TempMax,
    double? BatteryRatePerHour,
    double NetRxMb,
    double NetTxMb);

public sealed class PhoneStats
{
    public bool Connected { get; init; }
    public string Error { get; init; } = "";
    public string Timestamp { get; init; } = "";
    public string Serial { get; init; } = "";
    public string Transport { get; init; } = "USB";

    // Dispositivo
    public string Model { get; init; } = "Android";
    public string AndroidVersion { get; init; } = "";
    public string SdkVersion { get; init; } = "";
    public int? Cores { get; init; }
    public string Uptime { get; init; } = "--";

    // CPU
    public double CpuTotalPct { get; init; }
    public double CpuUserPct { get; init; }
    public double CpuSysPct { get; init; }

    // RAM
    public int RamTotalMb { get; init; }
    public int RamFreeMb { get; init; }
    public int RamLinuxFreeMb { get; init; }
    public int RamUsedPct { get; init; }
    public int SwapUsedMb { get; init; }

    // Batería
    public int? BatteryLevel { get; init; }
    public double? TempC { get; init; }
    public string BatteryStatus { get; init; } = "--";
    public string BatteryHealth { get; init; } = "Buena";
    public string PowerSource { get; init; } = "Batería";
    public double? VoltageV { get; init; }

    // Almacenamiento
    public long StorageSizeKb { get; init; }
    public long StorageUsedKb { get; init; }
    public long StorageAvailKb { get; init; }
    public string StorageSize { get; init; } = "-";
    public string StorageUsed { get; init; } = "-";
    public string StorageAvail { get; init; } = "-";
    public int StoragePct { get; init; }

    // Red
    public double NetRxKbps { get; init; }
    public double NetTxKbps { get; init; }
    public string NetRxStr { get; init; } = "0.0 KB/s";
    public string NetTxStr { get; init; } = "0.0 KB/s";

    // Salud y Procesos
    public int HealthScore { get; init; } = 100;
    public string HealthLabel { get; init; } = "Excelente";
    public IReadOnlyList<string> HealthTips { get; init; } = [];
    public IReadOnlyList<ProcessItem> Processes { get; init; } = [];
}
