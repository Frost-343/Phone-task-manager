using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Text;
using System.Text.RegularExpressions;

namespace MonitorTelefonoTurbo;

public sealed class AdbEngine : IDisposable
{
    private const int MaxHistorySamples = 2400; // ~1 hora continua a 1.5 s por lectura

    private static readonly HashSet<string> ProtectedPackages = new(StringComparer.OrdinalIgnoreCase)
    {
        "android", "system", "system_server", "com.android.systemui", "com.android.phone",
        "com.android.settings", "com.android.shell", "com.android.nfc", "com.android.bluetooth",
        "com.android.se", "com.android.networkstack", "com.google.android.networkstack",
        "com.google.android.gms", "com.google.android.gsf", "com.google.android.ims",
        "com.monitortelefono.companion"
    };

    private static readonly string[] ProtectedPrefixes =
    [
        "com.android.providers.", "com.android.server.", "com.android.inputmethod",
        "com.google.android.inputmethod", "com.samsung.android.honeyboard",
        "com.samsung.android.incallui", "com.sec.android.app.launcher",
        "com.miui.home", "com.huawei.android.launcher", "com.oppo.launcher",
        "com.android.launcher", "com.google.android.apps.nexuslauncher"
    ];

    private static readonly Regex ValidPkgRegex = new(
        @"^[a-zA-Z][a-zA-Z0-9_]*(\.[a-zA-Z0-9_]+)+$",
        RegexOptions.Compiled);

    private readonly string _adbPath;
    private readonly string? _scrcpyPath;
    private readonly object _sync = new();
    private readonly List<HistorySample> _history = new(MaxHistorySamples);

    private string? _serial;
    private bool _historyPaused;
    private PhoneStats _latest = new()
    {
        Connected = false,
        Error = "Iniciando motor nativo Turbo...",
        Timestamp = DateTime.Now.ToString("HH:mm:ss")
    };

    private CancellationTokenSource? _loopCts;
    private CancellationTokenSource? _streamSwitchCts;
    private Process? _activeStreamProc;

    // Estado incremental para deltas instantáneos de CPU y Red
    private (string Serial, long Total, long User, long Sys, long Idle)? _prevCpu;
    private (string Serial, long TickMs, long RxBytes, long TxBytes)? _prevNet;

    public event Action<PhoneStats>? StatsUpdated;

    public AdbEngine(string adbPath, string? scrcpyPath)
    {
        _adbPath = adbPath;
        _scrcpyPath = scrcpyPath;
    }

    public string? GetSerial()
    {
        lock (_sync) return _serial;
    }

    public void SetSerial(string? serial)
    {
        lock (_sync)
        {
            if (_serial == serial) return;
            _serial = serial;
            _prevCpu = null;
            _prevNet = null;
            _history.Clear();
        }
        try { _streamSwitchCts?.Cancel(); } catch { }
    }

    public PhoneStats GetLatest()
    {
        lock (_sync) return _latest;
    }

    public void StartStreaming()
    {
        if (_loopCts != null) return;
        _loopCts = new CancellationTokenSource();
        _ = Task.Run(() => SupervisorLoopAsync(_loopCts.Token));
    }

    public void Dispose()
    {
        try { _loopCts?.Cancel(); } catch { }
        try { _streamSwitchCts?.Cancel(); } catch { }
        KillActiveStreamProcess();
    }

    private void KillActiveStreamProcess()
    {
        Process? p;
        lock (_sync)
        {
            p = _activeStreamProc;
            _activeStreamProc = null;
        }
        if (p != null)
        {
            try { if (!p.HasExited) p.Kill(entireProcessTree: true); } catch { }
            try { p.Dispose(); } catch { }
        }
    }

    // ==================== STREAMING PERSISTENTE ULTRARRÁPIDO ====================
    private async Task SupervisorLoopAsync(CancellationToken outerCt)
    {
        while (!outerCt.IsCancellationRequested)
        {
            try
            {
                string? serial = GetSerial();
                if (string.IsNullOrEmpty(serial))
                {
                    var devs = await ListDevicesAsync();
                    var ready = devs.FirstOrDefault(d => d.State == "device");
                    if (ready != null)
                    {
                        SetSerial(ready.Serial);
                        serial = ready.Serial;
                    }
                    else
                    {
                        PublishDisconnected("Ningún teléfono conectado por USB o Wi-Fi (activa Depuración USB / inalámbrica).");
                        await Task.Delay(1800, outerCt);
                        continue;
                    }
                }

                using var switchCts = CancellationTokenSource.CreateLinkedTokenSource(outerCt);
                _streamSwitchCts = switchCts;
                await RunPersistentShellStreamAsync(serial, switchCts.Token);
            }
            catch (OperationCanceledException) when (outerCt.IsCancellationRequested)
            {
                break;
            }
            catch (Exception ex)
            {
                PublishDisconnected($"Reconectando canal ADB ({ex.Message})...");
            }

            if (!outerCt.IsCancellationRequested)
            {
                await Task.Delay(1200, outerCt);
            }
        }
    }

    private async Task RunPersistentShellStreamAsync(string serial, CancellationToken ct)
    {
        string transport = serial.Contains(':') ? "Wi-Fi" : "USB";
        string pcName = Environment.MachineName;

        // Un único proceso `adb shell` persistente elimina crear 30 procesos por minuto en Windows
        string streamScript =
            "brand=$(getprop ro.product.manufacturer); " +
            "model=$(getprop ro.product.model); " +
            "rel=$(getprop ro.build.version.release); " +
            "sdk=$(getprop ro.build.version.sdk); " +
            "cores=$(nproc 2>/dev/null || grep -c '^processor' /proc/cpuinfo 2>/dev/null); " +
            "n=0; " +
            "while true; do " +
            "echo '=== TICK ==='; " +
            "echo '=== DEVICE ==='; echo \"$brand\"; echo \"$model\"; echo \"$rel\"; echo \"$sdk\"; echo \"$cores\"; " +
            "echo '=== UPTIME ==='; cat /proc/uptime 2>/dev/null; " +
            "echo '=== CPUSTAT ==='; head -n 1 /proc/stat 2>/dev/null; " +
            "echo '=== BATTERY ==='; dumpsys battery | grep -E 'level|temperature|status|health|voltage|powered'; " +
            "echo '=== PROCMEM ==='; grep -E '^(MemTotal|MemAvailable|MemFree|SwapTotal|SwapFree):' /proc/meminfo; " +
            "echo '=== STORAGE ==='; df -k /data; " +
            "echo '=== NET ==='; cat /proc/net/dev 2>/dev/null; " +
            "echo '=== TOP ==='; top -n 1 -b -m 15; " +
            "echo '=== END_TICK ==='; " +
            "n=$((n + 1)); " +
            "if [ $((n % 2)) -eq 0 ]; then " +
            $"am broadcast -a com.monitortelefono.companion.PC_HEARTBEAT -p com.monitortelefono.companion --es pc '{pcName}' --es transport '{transport}' >/dev/null 2>&1 & " +
            "fi; " +
            "sleep 1.4; " +
            "done";

        var psi = new ProcessStartInfo(_adbPath)
        {
            UseShellExecute = false,
            CreateNoWindow = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            StandardOutputEncoding = Encoding.UTF8
        };
        psi.ArgumentList.Add("-s");
        psi.ArgumentList.Add(serial);
        psi.ArgumentList.Add("shell");
        psi.ArgumentList.Add(streamScript);

        var proc = new Process { StartInfo = psi };
        proc.Start();
        lock (_sync) _activeStreamProc = proc;

        using var reg = ct.Register(KillActiveStreamProcess);
        var tickBuf = new StringBuilder(8192);
        bool inTick = false;

        try
        {
            while (!ct.IsCancellationRequested)
            {
                string? line = await proc.StandardOutput.ReadLineAsync(ct);
                if (line == null) break;

                if (line == "=== TICK ===")
                {
                    tickBuf.Clear();
                    inTick = true;
                    continue;
                }

                if (line == "=== END_TICK ===" && inTick)
                {
                    inTick = false;
                    ProcessRawTick(serial, transport, tickBuf.ToString());
                    continue;
                }

                if (inTick)
                {
                    tickBuf.AppendLine(line);
                }
            }
        }
        finally
        {
            KillActiveStreamProcess();
        }

        if (!ct.IsCancellationRequested && GetSerial() == serial)
        {
            PublishDisconnected($"Se perdió la conexión con {serial}. Esperando reconexión...");
            SetSerial(null);
        }
    }

    private void PublishDisconnected(string reason)
    {
        var st = new PhoneStats
        {
            Connected = false,
            Error = reason,
            Timestamp = DateTime.Now.ToString("HH:mm:ss")
        };
        lock (_sync) _latest = st;
        StatsUpdated?.Invoke(st);
    }

    private void ProcessRawTick(string serial, string transport, string raw)
    {
        var sections = new Dictionary<string, string>(StringComparer.Ordinal);
        string? curKey = null;
        var sb = new StringBuilder();

        foreach (string rawLine in raw.Split('\n'))
        {
            string line = rawLine.TrimEnd('\r');
            if (line.StartsWith("=== ", StringComparison.Ordinal) && line.EndsWith(" ===", StringComparison.Ordinal))
            {
                if (curKey != null) sections[curKey] = sb.ToString();
                curKey = line[4..^4].Trim();
                sb.Clear();
            }
            else
            {
                sb.AppendLine(line);
            }
        }
        if (curKey != null) sections[curKey] = sb.ToString();

        if (!sections.ContainsKey("BATTERY")) return;

        // Dispositivo
        var devLines = (sections.GetValueOrDefault("DEVICE") ?? "")
            .Split('\n', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
        string brand = devLines.Length > 0 ? devLines[0] : "";
        string model = devLines.Length > 1 ? devLines[1] : "Android";
        string androidVer = devLines.Length > 2 ? devLines[2] : "";
        string sdkVer = devLines.Length > 3 ? devLines[3] : "";
        int? cores = devLines.Length > 4 && int.TryParse(devLines[4], out int cVal) ? cVal : null;
        string fullModel = !string.IsNullOrEmpty(brand) && !model.Contains(brand, StringComparison.OrdinalIgnoreCase)
            ? $"{char.ToUpper(brand[0])}{brand[1..]} {model}".Trim()
            : model;

        // Uptime
        double? uptimeSec = null;
        string upRaw = (sections.GetValueOrDefault("UPTIME") ?? "").Trim();
        if (!string.IsNullOrEmpty(upRaw))
        {
            string firstTok = upRaw.Split(' ', StringSplitOptions.RemoveEmptyEntries)[0];
            if (double.TryParse(firstTok, NumberStyles.Float, CultureInfo.InvariantCulture, out double upV))
                uptimeSec = upV;
        }

        // Batería
        string batText = sections.GetValueOrDefault("BATTERY") ?? "";
        int? batLevel = ExtractInt(batText, @"^\s*level:\s*(\d+)");
        int? tempTenths = ExtractInt(batText, @"^\s*temperature:\s*(\d+)");
        int? statusCode = ExtractInt(batText, @"^\s*status:\s*(\d+)");
        int? healthCode = ExtractInt(batText, @"^\s*health:\s*(\d+)");
        int? voltageRaw = ExtractInt(batText, @"^\s*voltage:\s*(\d+)");
        bool acPow = ExtractBool(batText, @"^\s*AC powered:\s*(true|false)");
        bool usbPow = ExtractBool(batText, @"^\s*USB powered:\s*(true|false)");
        bool wlPow = ExtractBool(batText, @"^\s*Wireless powered:\s*(true|false)");

        double? tempC = tempTenths.HasValue ? Math.Round(tempTenths.Value / 10.0, 1) : null;
        double? voltageV = voltageRaw.HasValue && voltageRaw.Value > 0
            ? Math.Round(voltageRaw.Value / (voltageRaw.Value > 100_000 ? 1_000_000.0 : 1000.0), 2)
            : null;

        string batStatus = statusCode switch
        {
            2 => "Cargando",
            3 => "En uso",
            4 => "Sin carga",
            5 => "Completa",
            _ => "Desconocido"
        };
        string batHealth = healthCode switch
        {
            2 => "Buena",
            3 => "Sobrecalentada",
            4 => "Degradada",
            5 => "Sobretensión",
            7 => "Fría",
            _ => "Buena"
        };
        string powerSource = acPow ? "Corriente CA" : wlPow ? "Inalámbrica" : usbPow ? "Puerto USB" : "Batería";

        // RAM desde /proc/meminfo (lectura directa < 1 ms)
        string procMem = sections.GetValueOrDefault("PROCMEM") ?? "";
        long memTotalKb = ExtractKb(procMem, @"MemTotal:\s*(\d+)\s*kB");
        long memAvailKb = ExtractKb(procMem, @"MemAvailable:\s*(\d+)\s*kB");
        long memFreeKb = ExtractKb(procMem, @"MemFree:\s*(\d+)\s*kB");
        long swapTotalKb = ExtractKb(procMem, @"SwapTotal:\s*(\d+)\s*kB");
        long swapFreeKb = ExtractKb(procMem, @"SwapFree:\s*(\d+)\s*kB");

        int totalMb = (int)Math.Round(memTotalKb / 1024.0);
        int freeMb = (int)Math.Round((memAvailKb > 0 ? memAvailKb : memFreeKb) / 1024.0);
        int linuxFreeMb = (int)Math.Round(memFreeKb / 1024.0);
        int swapUsedMb = (int)Math.Round(Math.Max(0, swapTotalKb - swapFreeKb) / 1024.0);
        int ramUsedPct = totalMb > 0 ? Math.Clamp((int)Math.Round(((totalMb - freeMb) * 100.0) / totalMb), 0, 100) : 0;

        // Almacenamiento (/data)
        var (stoSizeKb, stoUsedKb, stoAvailKb, stoPct) = ParseDfKb(sections.GetValueOrDefault("STORAGE") ?? "");

        // CPU y Procesos
        string topText = sections.GetValueOrDefault("TOP") ?? "";
        double cpuTotal = 0, cpuUser = 0, cpuSys = 0;

        var topCpuMatch = Regex.Match(topText, @"(\d+)%cpu\s+(\d+)%user\s+\d+%nice\s+(\d+)%sys\s+(\d+)%idle");
        if (topCpuMatch.Success)
        {
            double cap = Math.Max(100, int.Parse(topCpuMatch.Groups[1].Value, CultureInfo.InvariantCulture));
            double u = int.Parse(topCpuMatch.Groups[2].Value, CultureInfo.InvariantCulture);
            double s = int.Parse(topCpuMatch.Groups[3].Value, CultureInfo.InvariantCulture);
            double idl = int.Parse(topCpuMatch.Groups[4].Value, CultureInfo.InvariantCulture);
            cpuUser = Math.Round((u / cap) * 100.0, 1);
            cpuSys = Math.Round((s / cap) * 100.0, 1);
            cpuTotal = Math.Round(Math.Clamp(((cap - idl) / cap) * 100.0, 0, 100), 1);
        }

        // Procesos activos
        var processes = new List<ProcessItem>(16);
        bool inTable = false;
        var procRegex = new Regex(@"^\s*(\d+)\s+\S+\s+\S+\s+\S+\s+\S+\s+\S+\s+\S+\s+\S+\s+([\d.]+)\s+([\d.]+)\s+\S+\s+(.+)$");
        foreach (string ln in topText.Split('\n'))
        {
            if (ln.Contains("PID") && (ln.Contains("ARGS") || ln.Contains("NAME") || ln.Contains("CMD")))
            {
                inTable = true;
                continue;
            }
            if (!inTable || string.IsNullOrWhiteSpace(ln)) continue;
            var m = procRegex.Match(ln);
            if (!m.Success) continue;

            string cmd = m.Groups[4].Value.Trim();
            if (cmd.StartsWith("top -n 1", StringComparison.Ordinal) || cmd == "top") continue;
            int pid = int.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture);
            double.TryParse(m.Groups[2].Value, NumberStyles.Float, CultureInfo.InvariantCulture, out double pCpu);
            double.TryParse(m.Groups[3].Value, NumberStyles.Float, CultureInfo.InvariantCulture, out double pMem);
            string pkgCand = cmd.Split(':')[0].Trim();
            bool stoppable = IsStoppablePackage(pkgCand);
            processes.Add(new ProcessItem(
                pid,
                cmd.Length > 75 ? cmd[..75] : cmd,
                stoppable ? pkgCand : "",
                stoppable,
                pCpu,
                pMem));
            if (processes.Count >= 15) break;
        }

        // Tráfico de red
        long rxBytes = 0, txBytes = 0;
        foreach (string ln in (sections.GetValueOrDefault("NET") ?? "").Split('\n'))
        {
            int idx = ln.IndexOf(':');
            if (idx <= 0) continue;
            string iface = ln[..idx].Trim();
            if (iface == "lo" || iface.StartsWith("dummy") || iface.StartsWith("tun")) continue;
            if (iface.StartsWith("wlan") || iface.StartsWith("rmnet") || iface.StartsWith("ccmni") || iface.StartsWith("eth") || iface.StartsWith("rndis"))
            {
                string[] cols = ln[(idx + 1)..].Split(' ', StringSplitOptions.RemoveEmptyEntries);
                if (cols.Length >= 9 && long.TryParse(cols[0], out long rxb) && long.TryParse(cols[8], out long txb))
                {
                    rxBytes += rxb;
                    txBytes += txb;
                }
            }
        }

        // Deltas exactos de CPU (/proc/stat) y Red bajo candado
        long nowTickMs = Environment.TickCount64;
        double nowEpoch = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds() / 1000.0;
        string nowTimeStr = DateTime.Now.ToString("HH:mm:ss");
        double rxKbps = 0, txKbps = 0;

        string cpuStatLine = (sections.GetValueOrDefault("CPUSTAT") ?? "").Trim();
        var cpuStatMatch = Regex.Match(cpuStatLine, @"^cpu\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)");

        lock (_sync)
        {
            if (cpuStatMatch.Success)
            {
                long u = long.Parse(cpuStatMatch.Groups[1].Value);
                long ni = long.Parse(cpuStatMatch.Groups[2].Value);
                long sy = long.Parse(cpuStatMatch.Groups[3].Value);
                long idl = long.Parse(cpuStatMatch.Groups[4].Value);
                long iow = long.Parse(cpuStatMatch.Groups[5].Value);
                long irq = long.Parse(cpuStatMatch.Groups[6].Value);
                long sirq = long.Parse(cpuStatMatch.Groups[7].Value);

                long usrJ = u + ni;
                long sysJ = sy + irq + sirq;
                long idleJ = idl + iow;
                long totJ = usrJ + sysJ + idleJ;

                if (_prevCpu.HasValue && _prevCpu.Value.Serial == serial)
                {
                    long dTot = totJ - _prevCpu.Value.Total;
                    long dUsr = usrJ - _prevCpu.Value.User;
                    long dSys = sysJ - _prevCpu.Value.Sys;
                    long dIdl = idleJ - _prevCpu.Value.Idle;
                    if (dTot > 0)
                    {
                        cpuTotal = Math.Round(Math.Clamp(((dTot - dIdl) * 100.0) / dTot, 0, 100), 1);
                        cpuUser = Math.Round(Math.Max(0, (dUsr * 100.0) / dTot), 1);
                        cpuSys = Math.Round(Math.Max(0, (dSys * 100.0) / dTot), 1);
                    }
                }
                _prevCpu = (serial, totJ, usrJ, sysJ, idleJ);
            }
            else if (cpuTotal == 0 && processes.Count > 0)
            {
                int div = cores is > 0 ? cores.Value : 4;
                cpuTotal = Math.Round(Math.Min(100.0, processes.Sum(p => p.CpuPct) / div), 1);
            }

            if (_prevNet.HasValue && _prevNet.Value.Serial == serial)
            {
                double dtSec = Math.Max(0.2, (nowTickMs - _prevNet.Value.TickMs) / 1000.0);
                rxKbps = Math.Round(Math.Max(0, (rxBytes - _prevNet.Value.RxBytes) / 1024.0 / dtSec), 1);
                txKbps = Math.Round(Math.Max(0, (txBytes - _prevNet.Value.TxBytes) / 1024.0 / dtSec), 1);
            }
            _prevNet = (serial, nowTickMs, rxBytes, txBytes);
        }

        var (hScore, hLabel, hTips) = ComputeHealth(cpuTotal, ramUsedPct, tempC, stoPct, uptimeSec);

        var stats = new PhoneStats
        {
            Connected = true,
            Timestamp = nowTimeStr,
            Serial = serial,
            Transport = transport,
            Model = fullModel,
            AndroidVersion = androidVer,
            SdkVersion = sdkVer,
            Cores = cores,
            Uptime = FormatUptime(uptimeSec),
            CpuTotalPct = cpuTotal,
            CpuUserPct = cpuUser,
            CpuSysPct = cpuSys,
            RamTotalMb = totalMb,
            RamFreeMb = freeMb,
            RamLinuxFreeMb = linuxFreeMb,
            RamUsedPct = ramUsedPct,
            SwapUsedMb = swapUsedMb,
            BatteryLevel = batLevel,
            TempC = tempC,
            BatteryStatus = batStatus,
            BatteryHealth = batHealth,
            PowerSource = powerSource,
            VoltageV = voltageV,
            StorageSizeKb = stoSizeKb,
            StorageUsedKb = stoUsedKb,
            StorageAvailKb = stoAvailKb,
            StorageSize = FormatKb(stoSizeKb),
            StorageUsed = FormatKb(stoUsedKb),
            StorageAvail = FormatKb(stoAvailKb),
            StoragePct = stoPct,
            NetRxKbps = rxKbps,
            NetTxKbps = txKbps,
            NetRxStr = FormatRateKbps(rxKbps),
            NetTxStr = FormatRateKbps(txKbps),
            HealthScore = hScore,
            HealthLabel = hLabel,
            HealthTips = hTips,
            Processes = processes
        };

        lock (_sync)
        {
            _latest = stats;
            if (!_historyPaused)
            {
                if (_history.Count >= MaxHistorySamples) _history.RemoveAt(0);
                _history.Add(new HistorySample(
                    nowEpoch,
                    nowTimeStr,
                    cpuTotal,
                    ramUsedPct,
                    freeMb,
                    batLevel,
                    tempC,
                    rxKbps,
                    txKbps,
                    rxBytes,
                    txBytes,
                    hScore));
            }
        }

        StatsUpdated?.Invoke(stats);
    }

    // ==================== HISTORIAL DE RENDIMIENTO ====================
    public bool IsHistoryPaused
    {
        get { lock (_sync) return _historyPaused; }
    }

    public ActionResult ToggleHistoryPause()
    {
        bool paused;
        lock (_sync)
        {
            _historyPaused = !_historyPaused;
            paused = _historyPaused;
        }
        return new ActionResult(true, paused ? "Grabación de historial en pausa." : "Grabación de historial reanudada.");
    }

    public ActionResult ClearHistory()
    {
        lock (_sync) _history.Clear();
        return new ActionResult(true, "Historial de rendimiento reiniciado.");
    }

    public (IReadOnlyList<HistorySample> Samples, HistorySummary Summary) GetHistorySnapshot(int windowSeconds)
    {
        List<HistorySample> snapshot;
        lock (_sync) snapshot = [.. _history];

        if (windowSeconds > 0 && snapshot.Count > 0)
        {
            double cutoff = snapshot[^1].EpochSec - windowSeconds;
            snapshot = snapshot.Where(s => s.EpochSec >= cutoff).ToList();
        }

        if (snapshot.Count == 0)
        {
            return (snapshot, new HistorySummary(0, "0 s", 0, 0, 0, 0, null, null, null, 0, 0));
        }

        int n = snapshot.Count;
        double elapsed = Math.Max(0, snapshot[^1].EpochSec - snapshot[0].EpochSec);
        string durStr = elapsed >= 60 ? FormatUptime(elapsed) : $"{(int)elapsed} s";

        double cpuAvg = Math.Round(snapshot.Average(s => s.CpuPct), 1);
        double cpuMax = Math.Round(snapshot.Max(s => s.CpuPct), 1);
        double ramAvg = Math.Round(snapshot.Average(s => s.RamUsedPct), 1);
        int ramMinFree = snapshot.Min(s => s.RamFreeMb);

        var temps = snapshot.Where(s => s.TempC.HasValue).Select(s => s.TempC!.Value).ToList();
        double? tempAvg = temps.Count > 0 ? Math.Round(temps.Average(), 1) : null;
        double? tempMax = temps.Count > 0 ? Math.Round(temps.Max(), 1) : null;

        var bats = snapshot.Where(s => s.BatteryPct.HasValue).ToList();
        double? batRatePh = null;
        if (bats.Count >= 4 && (bats[^1].EpochSec - bats[0].EpochSec) >= 30.0)
        {
            double dh = (bats[^1].EpochSec - bats[0].EpochSec) / 3600.0;
            batRatePh = Math.Round((bats[^1].BatteryPct!.Value - bats[0].BatteryPct!.Value) / dh, 1);
        }

        double rxMb = Math.Round(Math.Max(0, (snapshot[^1].RxBytes - snapshot[0].RxBytes) / (1024.0 * 1024.0)), 2);
        double txMb = Math.Round(Math.Max(0, (snapshot[^1].TxBytes - snapshot[0].TxBytes) / (1024.0 * 1024.0)), 2);

        return (snapshot, new HistorySummary(n, durStr, cpuAvg, cpuMax, ramAvg, ramMinFree, tempAvg, tempMax, batRatePh, rxMb, txMb));
    }

    public string BuildHistoryCsv()
    {
        List<HistorySample> snapshot;
        lock (_sync) snapshot = [.. _history];

        var sb = new StringBuilder();
        sb.AppendLine("Hora,CPU_Pct,RAM_Usada_Pct,RAM_Libre_MB,Bateria_Pct,Temperatura_C,Descarga_KBs,Subida_KBs,Salud_Score");
        foreach (var s in snapshot)
        {
            sb.AppendLine(string.Create(CultureInfo.InvariantCulture,
                $"{s.TimeStr},{s.CpuPct},{s.RamUsedPct},{s.RamFreeMb},{s.BatteryPct?.ToString(CultureInfo.InvariantCulture) ?? ""},{s.TempC?.ToString("0.0", CultureInfo.InvariantCulture) ?? ""},{s.RxKbps},{s.TxKbps},{s.HealthScore}"));
        }
        return sb.ToString();
    }

    // ==================== COMANDOS ADB Y OPTIMIZACIÓN SEGURA ====================
    public async Task<(int ExitCode, string Output)> RunAdbAsync(
        IReadOnlyList<string> args,
        string? serial = null,
        int timeoutMs = 8000)
    {
        var psi = new ProcessStartInfo(_adbPath)
        {
            UseShellExecute = false,
            CreateNoWindow = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            StandardOutputEncoding = Encoding.UTF8,
            StandardErrorEncoding = Encoding.UTF8
        };
        if (!string.IsNullOrEmpty(serial))
        {
            psi.ArgumentList.Add("-s");
            psi.ArgumentList.Add(serial);
        }
        foreach (string a in args) psi.ArgumentList.Add(a);

        using var proc = new Process { StartInfo = psi };
        proc.Start();

        using var cts = new CancellationTokenSource(timeoutMs);
        try
        {
            Task<string> outTask = proc.StandardOutput.ReadToEndAsync(cts.Token);
            Task<string> errTask = proc.StandardError.ReadToEndAsync(cts.Token);
            await proc.WaitForExitAsync(cts.Token);
            return (proc.ExitCode, (await outTask) + (await errTask));
        }
        catch (OperationCanceledException)
        {
            try { proc.Kill(entireProcessTree: true); } catch { }
            return (-1, "Tiempo de espera agotado al comunicar con ADB.");
        }
    }

    public async Task<(int ExitCode, byte[] Bytes, string Error)> RunAdbBytesAsync(
        IReadOnlyList<string> args,
        string? serial = null,
        int timeoutMs = 10000)
    {
        var psi = new ProcessStartInfo(_adbPath)
        {
            UseShellExecute = false,
            CreateNoWindow = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true
        };
        if (!string.IsNullOrEmpty(serial))
        {
            psi.ArgumentList.Add("-s");
            psi.ArgumentList.Add(serial);
        }
        foreach (string a in args) psi.ArgumentList.Add(a);

        using var proc = new Process { StartInfo = psi };
        proc.Start();

        using var cts = new CancellationTokenSource(timeoutMs);
        try
        {
            using var ms = new MemoryStream();
            Task copyTask = proc.StandardOutput.BaseStream.CopyToAsync(ms, cts.Token);
            Task<string> errTask = proc.StandardError.ReadToEndAsync(cts.Token);
            await proc.WaitForExitAsync(cts.Token);
            await copyTask;
            return (proc.ExitCode, ms.ToArray(), await errTask);
        }
        catch (OperationCanceledException)
        {
            try { proc.Kill(entireProcessTree: true); } catch { }
            return (-1, [], "Tiempo agotado.");
        }
    }

    public async Task<List<DeviceEntry>> ListDevicesAsync()
    {
        var (code, output) = await RunAdbAsync(["devices", "-l"], null, 5000);
        var list = new List<DeviceEntry>();
        if (code != 0) return list;

        foreach (string rawLine in output.Split('\n'))
        {
            string line = rawLine.Trim();
            if (string.IsNullOrEmpty(line) || line.StartsWith("List of devices") || line.StartsWith('*'))
                continue;
            string[] parts = line.Split(' ', StringSplitOptions.RemoveEmptyEntries);
            if (parts.Length < 2) continue;

            string serial = parts[0];
            string state = parts[1];
            var modelMatch = Regex.Match(line, @"model:(\S+)");
            string model = modelMatch.Success ? modelMatch.Groups[1].Value.Replace('_', ' ') : serial;
            string transport = serial.Contains(':') ? "Wi-Fi" : "USB";
            string stateEs = state switch
            {
                "device" => "Conectado",
                "unauthorized" => "Autorizar en pantalla",
                "offline" => "Sin conexión",
                _ => state
            };
            string label = state == "device"
                ? $"{model} [{transport}] ({serial})"
                : $"{serial} [{stateEs}]";

            list.Add(new DeviceEntry(serial, state, model, transport, label));
        }
        return list;
    }

    private async Task<string?> EnsureSerialAsync()
    {
        string? cur = GetSerial();
        if (!string.IsNullOrEmpty(cur)) return cur;
        var devs = await ListDevicesAsync();
        var ready = devs.FirstOrDefault(d => d.State == "device");
        if (ready != null)
        {
            SetSerial(ready.Serial);
            return ready.Serial;
        }
        return null;
    }

    private async Task<long?> ReadFreeStorageKbAsync(string serial)
    {
        var (code, outTxt) = await RunAdbAsync(["shell", "df -k /data"], serial, 6000);
        if (code != 0) return null;
        var (sizeKb, _, availKb, _) = ParseDfKb(outTxt);
        return sizeKb > 0 ? availKb : null;
    }

    private async Task<int?> ReadFreeRamMbAsync(string serial)
    {
        var (code, outTxt) = await RunAdbAsync(["shell", "grep -E '^(MemAvailable|MemFree):' /proc/meminfo"], serial, 5000);
        if (code != 0) return null;
        long availKb = ExtractKb(outTxt, @"MemAvailable:\s*(\d+)\s*kB");
        if (availKb <= 0) availKb = ExtractKb(outTxt, @"MemFree:\s*(\d+)\s*kB");
        return availKb > 0 ? (int)Math.Round(availKb / 1024.0) : null;
    }

    public async Task<ActionResult> FreeRamAsync()
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return new ActionResult(false, "Conecta un teléfono antes de liberar memoria RAM.");

        int? beforeMb = await ReadFreeRamMbAsync(serial);
        var (code, outTxt) = await RunAdbAsync(["shell", "am kill-all"], serial, 8000);
        await Task.Delay(350);
        int? afterMb = await ReadFreeRamMbAsync(serial);

        if (code != 0) return new ActionResult(false, outTxt.Trim());
        if (beforeMb.HasValue && afterMb.HasValue && afterMb.Value > beforeMb.Value)
        {
            int gained = afterMb.Value - beforeMb.Value;
            return new ActionResult(true, $"RAM optimizada: +{gained} MB liberados (Disponible ahora: {afterMb.Value} MB).");
        }
        return new ActionResult(true, "Procesos inactivos en segundo plano liberados correctamente.");
    }

    /// <summary>
    /// Libera espacio de forma 100% SEGURA sin borrar jamás datos importantes ni archivos personales.
    /// Solo limpia cachés desechables (`pm trim-caches`), subcarpetas `cache`/`code_cache` de apps, `/data/local/tmp` y `logcat`.
    /// </summary>
    public async Task<ActionResult> FreeStorageSafeAsync()
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return new ActionResult(false, "Conecta un teléfono antes de liberar espacio.");

        long? beforeKb = await ReadFreeStorageKbAsync(serial);

        const string safeCleanCmd =
            "pm trim-caches 999G >/dev/null 2>&1 || cmd package trim-caches 999999999999 >/dev/null 2>&1; " +
            "for d in /sdcard/Android/data/*/cache /sdcard/Android/data/*/code_cache " +
            "/storage/emulated/0/Android/data/*/cache /storage/emulated/0/Android/data/*/code_cache; do " +
            "[ -d \"$d\" ] && rm -rf \"$d\"/* \"$d\"/.[!.]* 2>/dev/null; " +
            "done; " +
            "[ -d /data/local/tmp ] && rm -rf /data/local/tmp/* 2>/dev/null; " +
            "logcat -c >/dev/null 2>&1; " +
            "cmd stats clear-puller-cache >/dev/null 2>&1; " +
            "sync; sleep 0.4";

        var (code, outTxt) = await RunAdbAsync(["shell", safeCleanCmd], serial, 20000);
        long? afterKb = await ReadFreeStorageKbAsync(serial);

        if (code != 0 && !afterKb.HasValue)
            return new ActionResult(false, string.IsNullOrWhiteSpace(outTxt) ? "Error al limpiar caché temporal." : outTxt.Trim());

        long freedKb = (beforeKb.HasValue && afterKb.HasValue) ? Math.Max(0, afterKb.Value - beforeKb.Value) : 0;
        string availNow = afterKb.HasValue ? FormatKb(afterKb.Value) : GetLatest().StorageAvail;

        if (freedKb >= 512)
        {
            return new ActionResult(true,
                $"¡Espacio liberado: +{FormatKb(freedKb)}! Disponible ahora: {availNow} (solo cachés temporales; tus fotos, archivos y cuentas están intactos).");
        }
        return new ActionResult(true,
            $"Limpieza segura finalizada · Disponible: {availNow}. Las cachés temporales ya estaban limpias (tus archivos personales no fueron tocados).");
    }

    public async Task<ActionResult> QuickOptimizeAsync()
    {
        var ram = await FreeRamAsync();
        if (!ram.Ok) return ram;
        var sto = await FreeStorageSafeAsync();
        return new ActionResult(true, $"Optimización rápida completada · {sto.Message}");
    }

    public async Task<ActionResult> StopAppSafeAsync(string package)
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return new ActionResult(false, "No hay ningún teléfono conectado.");

        string pkg = (package ?? "").Split(':')[0].Trim();
        if (!IsStoppablePackage(pkg))
        {
            return new ActionResult(false, $"Por seguridad, '{package}' es un proceso protegido del sistema y no se detendrá.");
        }

        var (code, outTxt) = await RunAdbAsync(["shell", $"am force-stop {pkg}"], serial, 6000);
        return code == 0
            ? new ActionResult(true, $"Aplicación '{pkg}' detenida de forma segura.")
            : new ActionResult(false, outTxt.Trim());
    }

    public async Task<ActionResult> SetAnimationScaleAsync(string scale)
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return new ActionResult(false, "No hay ningún teléfono conectado.");

        string val = scale is "0.0" or "0.5" or "1.0" ? scale : "1.0";
        string cmd =
            $"settings put global window_animation_scale {val} && " +
            $"settings put global transition_animation_scale {val} && " +
            $"settings put global animator_duration_scale {val}";

        var (code, outTxt) = await RunAdbAsync(["shell", cmd], serial, 6000);
        string desc = val switch
        {
            "0.0" => "Ultra rápido (sin animaciones)",
            "0.5" => "Fluido (0.5x recomendado)",
            _ => "Estándar (1.0x)"
        };
        return code == 0
            ? new ActionResult(true, $"Fluidez visual ajustada a {desc}.")
            : new ActionResult(false, outTxt.Trim());
    }

    public async Task<ActionResult> OptimizeAppsDexAsync()
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return new ActionResult(false, "No hay ningún teléfono conectado.");

        var (code, outTxt) = await RunAdbAsync(["shell", "cmd package bg-dexopt-job"], serial, 45000);
        return (code == 0 || outTxt.Contains("Success", StringComparison.OrdinalIgnoreCase))
            ? new ActionResult(true, "Optimización profunda de aplicaciones (ART/DEX) completada con éxito.")
            : new ActionResult(false, string.IsNullOrWhiteSpace(outTxt) ? "Optimización pospuesta por el sistema." : outTxt.Trim());
    }

    public async Task<(bool Ok, List<FolderUsageItem> Folders, string Message)> AnalyzeFoldersReadOnlyAsync()
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return (false, [], "No hay ningún teléfono conectado.");

        const string cmd =
            "for p in " +
            "'DCIM:Fotos y Cámara (/sdcard/DCIM)' " +
            "'Pictures:Imágenes y Capturas (/sdcard/Pictures)' " +
            "'Movies:Videos y Películas (/sdcard/Movies)' " +
            "'Download:Descargas (/sdcard/Download)' " +
            "'Music:Música y Audio (/sdcard/Music)' " +
            "'Documents:Documentos (/sdcard/Documents)' " +
            "'Android/media:Multimedia de Apps (WhatsApp, etc.)' " +
            "'Android/data:Datos y Caché de Apps'; do " +
            "dir=${p%%:*}; lbl=${p#*:}; " +
            "if [ -d \"/sdcard/$dir\" ]; then " +
            "kb=$(du -sk \"/sdcard/$dir\" 2>/dev/null | awk '{print $1}'); " +
            "echo \"$kb|$lbl\"; " +
            "fi; done";

        var (code, outTxt) = await RunAdbAsync(["shell", cmd], serial, 20000);
        var list = new List<FolderUsageItem>();
        foreach (string ln in outTxt.Split('\n'))
        {
            string[] parts = ln.Trim().Split('|', 2);
            if (parts.Length == 2 && long.TryParse(parts[0], out long kb))
            {
                list.Add(new FolderUsageItem(parts[1], kb, FormatKb(kb)));
            }
        }
        list.Sort((a, b) => b.SizeKb.CompareTo(a.SizeKb));
        return (code == 0 || list.Count > 0, list, "Análisis de solo lectura completado (ningún archivo fue modificado).");
    }

    // ==================== PANTALLA COMPARTIDA Y CONTROL ====================
    public ActionResult LaunchScrcpy(
        string preset,
        bool turnScreenOff,
        bool alwaysOnTop,
        bool viewOnly,
        bool muteAudio)
    {
        string? serial = GetSerial();
        if (string.IsNullOrEmpty(serial))
            return new ActionResult(false, "Conecta un teléfono antes de abrir la pantalla compartida.");
        if (string.IsNullOrEmpty(_scrcpyPath) || !File.Exists(_scrcpyPath))
            return new ActionResult(false, "No se encontró scrcpy.exe; usa el visor DirectX integrado a la derecha.");

        string model = GetLatest().Model;
        var psi = new ProcessStartInfo(_scrcpyPath)
        {
            UseShellExecute = false,
            CreateNoWindow = true,
            WorkingDirectory = Path.GetDirectoryName(_scrcpyPath)!
        };
        psi.Environment["ADB"] = _adbPath;
        psi.ArgumentList.Add("-s");
        psi.ArgumentList.Add(serial);
        psi.ArgumentList.Add($"--window-title=Pantalla Turbo 60 FPS · {model}");
        psi.ArgumentList.Add("--hwdec=auto");

        if (preset == "wifi")
        {
            psi.ArgumentList.Add("--max-size=1280");
            psi.ArgumentList.Add("--video-bit-rate=4M");
            psi.ArgumentList.Add("--max-fps=60");
        }
        else if (preset == "eco")
        {
            psi.ArgumentList.Add("--max-size=800");
            psi.ArgumentList.Add("--video-bit-rate=2M");
            psi.ArgumentList.Add("--max-fps=30");
        }
        else
        {
            psi.ArgumentList.Add("--max-size=1920");
            psi.ArgumentList.Add("--video-bit-rate=8M");
            psi.ArgumentList.Add("--max-fps=60");
        }

        if (viewOnly)
        {
            psi.ArgumentList.Add("--no-control");
        }
        else
        {
            if (turnScreenOff)
            {
                psi.ArgumentList.Add("--turn-screen-off");
                psi.ArgumentList.Add("--keep-active");
            }
            if (preset == "wifi" || preset == "eco")
            {
                psi.ArgumentList.Add("--no-mouse-hover");
            }
        }

        if (alwaysOnTop) psi.ArgumentList.Add("--always-on-top");
        if (muteAudio)
        {
            psi.ArgumentList.Add("--no-audio");
        }
        else if (preset == "eco")
        {
            psi.ArgumentList.Add("--audio-bit-rate=64K");
        }

        try
        {
            Process.Start(psi);
            return new ActionResult(true, $"Pantalla compartida 60 FPS iniciada ({model}). Usa ratón, teclado o arrastra archivos a esa ventana.");
        }
        catch (Exception ex)
        {
            return new ActionResult(false, $"No se pudo iniciar scrcpy: {ex.Message}");
        }
    }

    public async Task<byte[]?> CaptureScreenPngAsync()
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return null;
        var (code, bytes, _) = await RunAdbBytesAsync(["exec-out", "screencap", "-p"], serial, 7500);
        if (code == 0 && bytes.Length > 8 && bytes[0] == 0x89 && bytes[1] == 0x50 && bytes[2] == 0x4E && bytes[3] == 0x47)
            return bytes;
        return null;
    }

    public async Task<ActionResult> SaveScreenshotToPcAsync(string targetFolder)
    {
        byte[]? png = await CaptureScreenPngAsync();
        if (png == null) return new ActionResult(false, "No se pudo capturar la pantalla (verifica conexión o pantalla protegida).");

        Directory.CreateDirectory(targetFolder);
        string fullPath = Path.Combine(targetFolder, $"captura_{DateTime.Now:yyyyMMdd_HHmmss}.png");
        await File.WriteAllBytesAsync(fullPath, png);
        return new ActionResult(true, $"Captura guardada en: {fullPath}", fullPath);
    }

    public Task<(int, string)> SendTapAsync(int x, int y) =>
        RunAdbAsync(["shell", $"input tap {Math.Max(0, x)} {Math.Max(0, y)}"], GetSerial(), 4000);

    public Task<(int, string)> SendSwipeAsync(int x1, int y1, int x2, int y2, int durMs = 260) =>
        RunAdbAsync(["shell", $"input swipe {x1} {y1} {x2} {y2} {Math.Clamp(durMs, 60, 2000)}"], GetSerial(), 5000);

    public Task<(int, string)> SendKeyAsync(int keycode) =>
        RunAdbAsync(["shell", $"input keyevent {keycode}"], GetSerial(), 4000);

    public async Task<ActionResult> SendTextAsync(string text)
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return new ActionResult(false, "Teléfono desconectado.");
        string clean = Regex.Replace(text ?? "", @"[^\w\s@._:/,+=-]", "");
        if (string.IsNullOrEmpty(clean)) return new ActionResult(false, "Usa caracteres estándar ASCII.");
        string encoded = clean.Replace(" ", "%s");
        var (code, outTxt) = await RunAdbAsync(["shell", $"input text {ShellQuote(encoded)}"], serial, 5000);
        return code == 0 ? new ActionResult(true, "Texto enviado al teléfono.") : new ActionResult(false, outTxt.Trim());
    }

    // ==================== TRANSFERENCIA DE ARCHIVOS PC <-> TELÉFONO ====================
    public async Task<(bool Ok, string Path, List<RemoteFileItem> Items, string Message)> ListRemoteFilesAsync(string remoteDir)
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return (false, remoteDir, [], "No hay teléfono conectado.");

        string normDir = NormalizeRemotePath(remoteDir);
        string script =
            $"cd {ShellQuote(normDir)} 2>/dev/null || exit 2; " +
            "echo '=== ENTRIES ==='; " +
            "for f in * .[!.]*; do " +
            "[ -e \"$f\" ] || continue; " +
            "stat -L -c '%F|%s|%Y|%n' \"$f\" 2>/dev/null || " +
            "( [ -d \"$f\" ] && echo \"directory|0|0|$f\" || echo \"regular file|0|0|$f\" ); " +
            "done";

        var (code, outTxt) = await RunAdbAsync(["shell", script], serial, 12000);
        if (code != 0 || !outTxt.Contains("=== ENTRIES ===", StringComparison.Ordinal))
            return (false, normDir, [], $"No se pudo abrir '{normDir}'.");

        string entriesPart = outTxt.Split("=== ENTRIES ===", 2)[1];
        var items = new List<RemoteFileItem>();
        foreach (string rawLine in entriesPart.Split('\n'))
        {
            string line = rawLine.Trim();
            if (string.IsNullOrEmpty(line) || !line.Contains('|')) continue;
            string[] parts = line.Split('|', 4);
            if (parts.Length != 4) continue;
            string ftype = parts[0];
            string name = parts[3];
            if (name is "." or ".." or "") continue;

            bool isDir = ftype.Contains("directory", StringComparison.OrdinalIgnoreCase);
            long.TryParse(parts[1], out long sizeB);
            long.TryParse(parts[2], out long mtimeEpoch);
            string mtimeStr = mtimeEpoch > 0
                ? DateTimeOffset.FromUnixTimeSeconds(mtimeEpoch).ToLocalTime().ToString("yyyy-MM-dd HH:mm")
                : "--";
            string fullRemote = normDir == "/" ? $"/{name}" : $"{normDir.TrimEnd('/')}/{name}";
            string kind = isDir ? "Carpeta" : GetFileKind(name);
            items.Add(new RemoteFileItem(
                name,
                fullRemote,
                isDir,
                isDir ? 0 : sizeB,
                isDir ? "Carpeta" : FormatBytes(sizeB),
                mtimeStr,
                kind));
        }

        items.Sort((a, b) =>
        {
            if (a.IsDir != b.IsDir) return a.IsDir ? -1 : 1;
            return string.Compare(a.Name, b.Name, StringComparison.OrdinalIgnoreCase);
        });
        return (true, normDir, items, $"{items.Count} elementos en {normDir}");
    }

    public async Task<ActionResult> CreateRemoteFolderAsync(string parentDir, string folderName)
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return new ActionResult(false, "No hay teléfono conectado.");
        string clean = (folderName ?? "").Trim().Trim('/', '\\');
        if (string.IsNullOrEmpty(clean) || clean.Contains("..") || clean.Contains('/') || clean.Contains('\\'))
            return new ActionResult(false, "Nombre de carpeta no válido.");

        string target = $"{NormalizeRemotePath(parentDir).TrimEnd('/')}/{clean}";
        var (code, outTxt) = await RunAdbAsync(["shell", $"mkdir -p {ShellQuote(target)}"], serial, 6000);
        return code == 0 ? new ActionResult(true, $"Carpeta creada: {target}") : new ActionResult(false, outTxt.Trim());
    }

    public async Task<ActionResult> PushToPhoneAsync(IReadOnlyList<string> localPaths, string remoteDir)
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return new ActionResult(false, "No hay teléfono conectado.");
        string normDest = NormalizeRemotePath(remoteDir);
        string destArg = normDest.TrimEnd('/') + "/";
        int sent = 0;

        foreach (string lp in localPaths)
        {
            if (!File.Exists(lp) && !Directory.Exists(lp)) continue;
            var (code, _) = await RunAdbAsync(["push", lp, destArg], serial, 300_000);
            if (code == 0)
            {
                sent++;
                if (File.Exists(lp))
                {
                    string remoteFile = $"{normDest.TrimEnd('/')}/{Path.GetFileName(lp)}";
                    await RunAdbAsync(
                        ["shell", $"am broadcast -a android.intent.action.MEDIA_SCANNER_SCAN_FILE -d {ShellQuote("file://" + remoteFile)} >/dev/null 2>&1"],
                        serial, 4000);
                }
            }
        }
        return sent > 0
            ? new ActionResult(true, $"Se enviaron {sent} elemento(s) correctamente a {normDest}.")
            : new ActionResult(false, "No se pudieron enviar los archivos seleccionados.");
    }

    public async Task<ActionResult> PullFromPhoneAsync(IReadOnlyList<string> remotePaths, string localDestDir)
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return new ActionResult(false, "No hay teléfono conectado.");
        Directory.CreateDirectory(localDestDir);

        int pulled = 0;
        string? lastSaved = null;
        foreach (string rp in remotePaths)
        {
            string normRp = NormalizeRemotePath(rp);
            string baseName = normRp.TrimEnd('/').Split('/')[^1];
            string targetLocal = Path.Combine(localDestDir, baseName);
            var (code, _) = await RunAdbAsync(["pull", "-a", normRp, targetLocal], serial, 300_000);
            if (code != 0)
                (code, _) = await RunAdbAsync(["pull", normRp, targetLocal], serial, 300_000);
            if (code == 0)
            {
                pulled++;
                lastSaved = targetLocal;
            }
        }
        return pulled > 0
            ? new ActionResult(true, $"Se guardaron {pulled} elemento(s) en {localDestDir}.", lastSaved ?? localDestDir)
            : new ActionResult(false, "No se pudieron descargar los elementos seleccionados.");
    }

    public async Task<ActionResult> InstallApkAsync(string apkPath)
    {
        string? serial = await EnsureSerialAsync();
        if (serial == null) return new ActionResult(false, "No hay teléfono conectado.");
        var (code, outTxt) = await RunAdbAsync(["install", "-r", apkPath], serial, 120_000);
        bool ok = code == 0 && outTxt.Contains("Success", StringComparison.OrdinalIgnoreCase);
        return ok
            ? new ActionResult(true, $"APK '{Path.GetFileName(apkPath)}' instalado correctamente.")
            : new ActionResult(false, outTxt.Trim());
    }

    // ==================== CONEXIÓN WI-FI ====================
    public async Task<ActionResult> EnableWifiFromUsbAsync(string usbSerial)
    {
        var (code, ipOut) = await RunAdbAsync(["shell", "ip -f inet addr show wlan0 | grep 'inet '"], usbSerial, 6000);
        var m = Regex.Match(ipOut, @"inet\s+(\d+\.\d+\.\d+\.\d+)");
        if (code != 0 || !m.Success)
        {
            var (_, routeOut) = await RunAdbAsync(["shell", "ip route"], usbSerial, 6000);
            m = Regex.Match(routeOut, @"src\s+(\d+\.\d+\.\d+\.\d+)");
        }
        if (!m.Success) return new ActionResult(false, "No se pudo detectar la IP Wi-Fi del teléfono.");

        string ip = m.Groups[1].Value;
        var (tcpCode, tcpOut) = await RunAdbAsync(["tcpip", "5555"], usbSerial, 8000);
        if (tcpCode != 0) return new ActionResult(false, tcpOut.Trim());

        await Task.Delay(1400);
        string target = $"{ip}:5555";
        var (cCode, cOut) = await RunAdbAsync(["connect", target], null, 8000);
        bool ok = cCode == 0 && cOut.Contains("connected", StringComparison.OrdinalIgnoreCase);
        if (ok) SetSerial(target);
        return new ActionResult(ok, ok
            ? $"Conectado por Wi-Fi a {target}. Ya puedes desconectar el cable USB."
            : cOut.Trim());
    }

    public async Task<ActionResult> ConnectWirelessAsync(string target, string? pairTarget, string? pairCode)
    {
        if (!string.IsNullOrWhiteSpace(pairTarget) && !string.IsNullOrWhiteSpace(pairCode))
        {
            var (pCode, pOut) = await RunAdbAsync(["pair", pairTarget.Trim(), pairCode.Trim()], null, 10000);
            if (pCode != 0 && !pOut.Contains("successfully paired", StringComparison.OrdinalIgnoreCase))
                return new ActionResult(false, $"Error al emparejar: {pOut.Trim()}");
        }

        string addr = target.Trim();
        if (!addr.Contains(':')) addr += ":5555";
        var (cCode, cOut) = await RunAdbAsync(["connect", addr], null, 8000);
        bool ok = cCode == 0 && cOut.Contains("connected", StringComparison.OrdinalIgnoreCase);
        if (ok) SetSerial(addr);
        return new ActionResult(ok, string.IsNullOrWhiteSpace(cOut) ? $"Conectado a {addr}" : cOut.Trim());
    }

    // ==================== UTILIDADES INTERNAS ====================
    public static bool IsStoppablePackage(string pkg)
    {
        if (string.IsNullOrEmpty(pkg) || ProtectedPackages.Contains(pkg)) return false;
        foreach (string p in ProtectedPrefixes)
        {
            if (pkg.StartsWith(p, StringComparison.OrdinalIgnoreCase)) return false;
        }
        return ValidPkgRegex.IsMatch(pkg);
    }

    private static string ShellQuote(string s) => "'" + s.Replace("'", "'\\''") + "'";

    public static string NormalizeRemotePath(string? path)
    {
        string raw = string.IsNullOrWhiteSpace(path) ? "/sdcard/Download" : path.Trim().Replace('\\', '/');
        if (!raw.StartsWith('/')) raw = "/" + raw;
        var parts = new Stack<string>();
        foreach (string seg in raw.Split('/', StringSplitOptions.RemoveEmptyEntries))
        {
            if (seg == ".") continue;
            if (seg == "..") { if (parts.Count > 0) parts.Pop(); }
            else parts.Push(seg);
        }
        return "/" + string.Join('/', parts.Reverse());
    }

    private static string GetFileKind(string name)
    {
        string ext = Path.GetExtension(name).ToLowerInvariant();
        return ext switch
        {
            ".jpg" or ".jpeg" or ".png" or ".webp" or ".gif" or ".heic" => "Imagen",
            ".mp4" or ".mkv" or ".mov" or ".avi" or ".webm" => "Video",
            ".mp3" or ".wav" or ".flac" or ".ogg" or ".m4a" or ".opus" => "Audio",
            ".apk" => "App APK",
            ".pdf" or ".doc" or ".docx" or ".xls" or ".xlsx" or ".txt" => "Documento",
            ".zip" or ".rar" or ".7z" or ".tar" or ".gz" => "Comprimido",
            _ => string.IsNullOrEmpty(ext) ? "Archivo" : $"Archivo {ext}"
        };
    }

    private static (long SizeKb, long UsedKb, long AvailKb, int Pct) ParseDfKb(string dfText)
    {
        var lines = dfText.Split('\n', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries)
            .Where(l => !l.StartsWith("Filesystem", StringComparison.OrdinalIgnoreCase) && !l.StartsWith("Sistema", StringComparison.OrdinalIgnoreCase))
            .ToList();

        var merged = new List<string>();
        for (int i = 0; i < lines.Count; i++)
        {
            if (!lines[i].Contains(' ') && i + 1 < lines.Count)
            {
                merged.Add(lines[i] + " " + lines[i + 1]);
                i++;
            }
            else
            {
                merged.Add(lines[i]);
            }
        }

        foreach (string row in merged)
        {
            var m = Regex.Match(row, @"(\d+)\s+(\d+)\s+(\d+)\s+(\d+)%");
            if (m.Success)
            {
                long sz = long.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture);
                long us = long.Parse(m.Groups[2].Value, CultureInfo.InvariantCulture);
                long av = long.Parse(m.Groups[3].Value, CultureInfo.InvariantCulture);
                int pct = int.Parse(m.Groups[4].Value, CultureInfo.InvariantCulture);
                return (sz, us, av, Math.Clamp(pct, 0, 100));
            }
        }
        return (0, 0, 0, 0);
    }

    private static (int Score, string Label, List<string> Tips) ComputeHealth(
        double cpu, int ramPct, double? tempC, int stoPct, double? uptimeSec)
    {
        int score = 100;
        var tips = new List<string>();

        if (stoPct >= 92)
        {
            score -= 26;
            tips.Add("Almacenamiento crítico (>92%): pulsa 'Liberar espacio' junto a Almacenamiento Disponible para limpiar cachés sin borrar tus archivos.");
        }
        else if (stoPct >= 82)
        {
            score -= 12;
            tips.Add("Espacio libre reducido: usa 'Liberar espacio' para limpiar cachés temporales.");
        }

        if (ramPct >= 90)
        {
            score -= 22;
            tips.Add("Memoria RAM muy saturada: usa 'Liberar RAM' o detén apps pesadas en segundo plano.");
        }
        else if (ramPct >= 80)
        {
            score -= 10;
            tips.Add("Uso de RAM elevado: cerrar aplicaciones inactivas mejorará la multitarea.");
        }

        if (tempC.HasValue)
        {
            if (tempC.Value >= 43) { score -= 28; tips.Add($"Temperatura alta ({tempC.Value:0.0} °C): evita juegos exigentes mientras carga."); }
            else if (tempC.Value >= 39) { score -= 12; tips.Add($"Temperatura tibia ({tempC.Value:0.0} °C): vigila aplicaciones en segundo plano."); }
        }

        if (cpu >= 85) { score -= 18; tips.Add("Carga de CPU intensa (>85%): revisa Procesos Activos para ver qué app consume batería."); }
        else if (cpu >= 65) score -= 8;

        if (uptimeSec is >= 7 * 86400)
        {
            score -= 5;
            tips.Add("Más de 7 días encendido sin reiniciar: un reinicio periódico mejora la fluidez.");
        }

        score = Math.Clamp(score, 0, 100);
        string label = score >= 85 ? "Excelente" : score >= 65 ? "Bueno" : score >= 45 ? "Moderado" : "Atención";
        if (tips.Count == 0)
            tips.Add("Motor nativo Turbo activo: el teléfono funciona en parámetros óptimos de temperatura, memoria y espacio.");

        return (score, label, tips);
    }

    private static int? ExtractInt(string text, string pattern)
    {
        var m = Regex.Match(text, pattern, RegexOptions.Multiline);
        return m.Success && int.TryParse(m.Groups[1].Value, out int v) ? v : null;
    }

    private static bool ExtractBool(string text, string pattern)
    {
        var m = Regex.Match(text, pattern, RegexOptions.Multiline | RegexOptions.IgnoreCase);
        return m.Success && m.Groups[1].Value.Equals("true", StringComparison.OrdinalIgnoreCase);
    }

    private static long ExtractKb(string text, string pattern)
    {
        var m = Regex.Match(text, pattern);
        return m.Success && long.TryParse(m.Groups[1].Value.Replace(",", ""), out long v) ? v : 0;
    }

    public static string FormatKb(double kb)
    {
        double v = Math.Max(0, kb);
        if (v >= 1024.0 * 1024.0) return $"{v / (1024.0 * 1024.0):0.00} GB";
        if (v >= 1024.0) return $"{v / 1024.0:0.0} MB";
        return $"{(long)v} KB";
    }

    public static string FormatBytes(double b)
    {
        double v = Math.Max(0, b);
        if (v >= 1024.0 * 1024.0 * 1024.0) return $"{v / (1024.0 * 1024.0 * 1024.0):0.00} GB";
        if (v >= 1024.0 * 1024.0) return $"{v / (1024.0 * 1024.0):0.0} MB";
        if (v >= 1024.0) return $"{v / 1024.0:0.0} KB";
        return $"{(long)v} B";
    }

    public static string FormatRateKbps(double kbps) =>
        kbps >= 1024.0 ? $"{kbps / 1024.0:0.00} MB/s" : $"{Math.Max(0, kbps):0.0} KB/s";

    public static string FormatUptime(double? sec)
    {
        if (!sec.HasValue || sec.Value <= 0) return "--";
        long totalMins = (long)(sec.Value / 60.0);
        long days = totalMins / 1440;
        long rem = totalMins % 1440;
        long hours = rem / 60;
        long mins = rem % 60;
        if (days > 0) return $"{days}d {hours}h {mins}m";
        if (hours > 0) return $"{hours}h {mins}m";
        return $"{mins} min";
    }
}
