using System.Collections.ObjectModel;
using System.Diagnostics;
using System.IO;
using System.Text.Json;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Shapes;
using System.Windows.Threading;

namespace MonitorTelefonoTurbo;

public partial class MainWindow : Window
{
    private static readonly SolidColorBrush BrushGreen = Freeze(new SolidColorBrush(Color.FromRgb(0x2E, 0xE5, 0x9D)));
    private static readonly SolidColorBrush BrushAmber = Freeze(new SolidColorBrush(Color.FromRgb(0xFF, 0xB8, 0x4D)));
    private static readonly SolidColorBrush BrushRed = Freeze(new SolidColorBrush(Color.FromRgb(0xFF, 0x5C, 0x7C)));
    private static readonly SolidColorBrush BrushAccent = Freeze(new SolidColorBrush(Color.FromRgb(0x4F, 0x8C, 0xFF)));
    private static readonly SolidColorBrush BrushPurple = Freeze(new SolidColorBrush(Color.FromRgb(0xA7, 0x8B, 0xFA)));
    private static readonly SolidColorBrush BrushMuted = Freeze(new SolidColorBrush(Color.FromRgb(0x8D, 0x9C, 0xC4)));
    private static readonly SolidColorBrush BrushGridLine = Freeze(new SolidColorBrush(Color.FromRgb(0x1B, 0x28, 0x48)));

    private readonly AdbEngine _engine;
    private readonly List<double> _cpuSpark = new(40);
    private readonly List<double> _ramSpark = new(40);
    private readonly ObservableCollection<ProcessItem> _processesView = [];
    private readonly HashSet<string> _checkedProcPackages = new(StringComparer.OrdinalIgnoreCase);
    private readonly ObservableCollection<RemoteFileItem> _filesView = [];
    private readonly ObservableCollection<FolderUsageItem> _foldersView = [];

    private List<DeviceEntry> _devices = [];
    private IReadOnlyList<ProcessItem> _latestProcs = [];
    private bool _suppressComboEvent;
    private bool _toastLocked;
    private DispatcherTimer? _toastTimer;

    // Vista previa integrada DirectX
    private bool _previewActive;
    private bool _previewBusy;
    private int _previewRealW;
    private int _previewRealH;
    private Point? _dragStart;
    private bool _filesLoadedOnce;

    public MainWindow(AdbEngine engine)
    {
        InitializeComponent();
        _engine = engine;

        GridProcesses.ItemsSource = _processesView;
        GridFiles.ItemsSource = _filesView;
        GridFolders.ItemsSource = _foldersView;

        _engine.StatsUpdated += OnEngineStatsUpdated;
        Loaded += async (_, _) =>
        {
            await RefreshDevicesAsync();
            _engine.StartStreaming();
        };
        Closed += (_, _) =>
        {
            _previewActive = false;
            _engine.StatsUpdated -= OnEngineStatsUpdated;
            _engine.Dispose();
        };
    }

    private static SolidColorBrush Freeze(SolidColorBrush b)
    {
        b.Freeze();
        return b;
    }

    // ==================== NOTIFICACIONES ====================
    private void ShowToast(string message, SolidColorBrush brush, int durationMs = 5500)
    {
        _toastTimer?.Stop();
        _toastLocked = true;
        TxtToast.Text = message;
        TxtToast.Foreground = brush;

        if (durationMs > 0)
        {
            _toastTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(durationMs) };
            _toastTimer.Tick += (_, _) =>
            {
                _toastTimer.Stop();
                _toastLocked = false;
                var st = _engine.GetLatest();
                TxtToast.Foreground = BrushMuted;
                TxtToast.Text = st.Connected && st.HealthTips.Count > 0
                    ? $"💡 {st.HealthTips[0]}"
                    : "💡 Conecta tu teléfono por USB o usa 'Wi-Fi desde USB' / 'Conectar IP / Wi-Fi'.";
            };
            _toastTimer.Start();
        }
    }

    // ==================== ACTUALIZACIÓN EN TIEMPO REAL ====================
    private void OnEngineStatsUpdated(PhoneStats st)
    {
        Dispatcher.BeginInvoke(() => RenderStats(st), DispatcherPriority.Render);
    }

    private void RenderStats(PhoneStats st)
    {
        if (!st.Connected)
        {
            TxtStatus.Text = "● Desconectado";
            TxtStatus.Foreground = BrushRed;
            TxtHealth.Text = "Salud: --/100";
            TxtHealth.Foreground = BrushMuted;
            TxtDeviceSub.Text = string.IsNullOrEmpty(st.Error)
                ? "Conecta un teléfono con Depuración USB o inalámbrica."
                : st.Error;
            return;
        }

        TxtStatus.Text = $"● En vivo · {st.Transport} ({st.Timestamp})";
        TxtStatus.Foreground = BrushGreen;

        string sdkPart = string.IsNullOrEmpty(st.SdkVersion) ? "" : $" (SDK {st.SdkVersion})";
        TxtDeviceSub.Text = $"{st.Model} · Android {st.AndroidVersion}{sdkPart} · Activo: {st.Uptime} · {st.Serial}";
        TxtNetRate.Text = $"Red: ↓ {st.NetRxStr} · ↑ {st.NetTxStr}";

        // Salud
        var hBrush = st.HealthScore >= 80 ? BrushGreen : st.HealthScore >= 50 ? BrushAmber : BrushRed;
        TxtHealth.Text = $"Salud: {st.HealthScore}/100 · {st.HealthLabel}";
        TxtHealth.Foreground = hBrush;
        if (st.HealthTips.Count > 0)
        {
            TxtHealthTips.Text = string.Join("\n", st.HealthTips.Select(t => $"• {t}"));
            if (!_toastLocked)
            {
                TxtToast.Text = $"💡 {st.HealthTips[0]}";
                TxtToast.Foreground = BrushMuted;
            }
        }

        // CPU
        TxtCpuCores.Text = st.Cores.HasValue ? $"{st.Cores.Value} núcleos" : "CPU";
        TxtCpuVal.Text = $"{st.CpuTotalPct:0.0}%";
        TxtCpuMeta.Text = $"Usuario: {st.CpuUserPct:0.0}% · Sistema: {st.CpuSysPct:0.0}%";
        PushSpark(_cpuSpark, st.CpuTotalPct);
        DrawSparkline(CanvasCpu, _cpuSpark, 100.0, BrushAccent, Color.FromArgb(65, 0x4F, 0x8C, 0xFF));

        // RAM
        var ramBrush = st.RamUsedPct >= 88 ? BrushRed : st.RamUsedPct >= 78 ? BrushAmber : BrushGreen;
        TxtRamPct.Text = $"Uso: {st.RamUsedPct}%";
        TxtRamPct.Foreground = ramBrush;
        TxtRamVal.Text = $"{st.RamFreeMb} MB";
        TxtRamMeta.Text = $"Total: {st.RamTotalMb} MB · Linux: {st.RamLinuxFreeMb} MB · Swap: {st.SwapUsedMb} MB";
        PushSpark(_ramSpark, st.RamUsedPct);
        DrawSparkline(CanvasRam, _ramSpark, 100.0, ramBrush, Color.FromArgb(60, 0x2E, 0xE5, 0x9D));

        // Batería y Temperatura
        var tempBrush = st.TempC is >= 41 ? BrushRed : st.TempC is >= 37 ? BrushAmber : BrushGreen;
        var batBrush = st.BatteryLevel is <= 15 ? BrushRed : st.BatteryLevel is <= 30 ? BrushAmber : BrushGreen;
        string lvlStr = st.BatteryLevel?.ToString() ?? "--";
        string tmpStr = st.TempC?.ToString("0.0") ?? "--";
        string vStr = st.VoltageV?.ToString("0.00") ?? "--";

        TxtBatHealth.Text = $"Salud: {st.BatteryHealth}";
        TxtBatVal.Text = $"{lvlStr}% · {tmpStr} °C";
        TxtBatVal.Foreground = tempBrush;
        TxtBatMeta.Text = $"{st.BatteryStatus} ({st.PowerSource}) · {vStr} V";
        TxtBatBarLbl.Text = $"Carga: {lvlStr}%";
        TxtTempBarLbl.Text = $"Temperatura: {tmpStr} °C";

        double trackW = Math.Max(0, ((FrameworkElement)BarBatFill.Parent).ActualWidth);
        BarBatFill.Background = batBrush;
        BarBatFill.Width = trackW * Math.Clamp((st.BatteryLevel ?? 0) / 100.0, 0, 1);
        BarTempFill.Background = tempBrush;
        BarTempFill.Width = trackW * Math.Clamp((st.TempC ?? 0) / 50.0, 0, 1);

        // Almacenamiento Disponible
        var stoBrush = st.StoragePct >= 90 ? BrushRed : st.StoragePct >= 80 ? BrushAmber : BrushGreen;
        var stoBarBrush = st.StoragePct >= 90 ? BrushRed : st.StoragePct >= 80 ? BrushAmber : BrushAccent;
        TxtStoAvail.Text = st.StorageAvail;
        TxtStoAvail.Foreground = stoBrush;
        TxtStoMeta.Text = $"Usado: {st.StorageUsed} de {st.StorageSize} ({st.StoragePct}%)";
        BarStoFill.Background = stoBarBrush;
        BarStoFill.Width = Math.Max(0, BarStoTrack.ActualWidth * Math.Clamp(st.StoragePct / 100.0, 0, 1));

        // Actualizar únicamente la pestaña visible (máximo rendimiento de GPU/UI)
        _latestProcs = st.Processes;
        if (MainTabs.SelectedIndex == 0) RenderHistoryChart();
        else if (MainTabs.SelectedIndex == 1) RefreshProcessesGrid();
    }

    private static void PushSpark(List<double> list, double val)
    {
        if (list.Count >= 40) list.RemoveAt(0);
        list.Add(val);
    }

    private void SparkCanvas_SizeChanged(object sender, SizeChangedEventArgs e)
    {
        if (ReferenceEquals(sender, CanvasCpu))
            DrawSparkline(CanvasCpu, _cpuSpark, 100.0, BrushAccent, Color.FromArgb(65, 0x4F, 0x8C, 0xFF));
        else if (ReferenceEquals(sender, CanvasRam))
            DrawSparkline(CanvasRam, _ramSpark, 100.0, BrushGreen, Color.FromArgb(60, 0x2E, 0xE5, 0x9D));
    }

    private static void DrawSparkline(Canvas canvas, List<double> data, double maxVal, Brush stroke, Color fillColor)
    {
        canvas.Children.Clear();
        double w = canvas.ActualWidth;
        double h = canvas.ActualHeight;
        if (w < 20 || h < 16 || data.Count < 2) return;

        int maxPts = 40;
        int offset = maxPts - data.Count;
        var pts = new PointCollection(data.Count);
        for (int i = 0; i < data.Count; i++)
        {
            double x = ((offset + i) / (double)(maxPts - 1)) * (w - 4) + 2;
            double norm = Math.Clamp(data[i] / maxVal, 0, 1);
            double y = h - 3 - norm * (h - 6);
            pts.Add(new Point(x, y));
        }

        var polyPts = new PointCollection(data.Count + 2) { new Point(pts[0].X, h - 1) };
        foreach (var p in pts) polyPts.Add(p);
        polyPts.Add(new Point(pts[^1].X, h - 1));

        var fillBrush = new LinearGradientBrush(fillColor, Color.FromArgb(4, fillColor.R, fillColor.G, fillColor.B), 90);
        fillBrush.Freeze();

        canvas.Children.Add(new Polygon { Points = polyPts, Fill = fillBrush });
        canvas.Children.Add(new Polyline { Points = pts, Stroke = stroke, StrokeThickness = 2, StrokeLineJoin = PenLineJoin.Round });
    }

    // ==================== HISTORIAL DE RENDIMIENTO ====================
    private int GetSelectedHistoryWindowSeconds()
    {
        if (CmbHistWindow?.SelectedItem is ComboBoxItem item && int.TryParse(item.Tag?.ToString(), out int sec))
            return sec;
        return 300;
    }

    private void HistOption_Changed(object sender, RoutedEventArgs e)
    {
        if (IsLoaded) RenderHistoryChart();
    }

    private void CanvasHistory_SizeChanged(object sender, SizeChangedEventArgs e) => RenderHistoryChart();

    private void RenderHistoryChart()
    {
        if (CanvasHistory == null) return;
        var (samples, s) = _engine.GetHistorySnapshot(GetSelectedHistoryWindowSeconds());

        string batRate = s.BatteryRatePerHour.HasValue ? $"{s.BatteryRatePerHour.Value:+0.0;-0.0;0.0}%/h" : "calculando...";
        string tAvg = s.TempAvg.HasValue ? $"{s.TempAvg.Value:0.0} °C" : "--";
        string tMax = s.TempMax.HasValue ? $"{s.TempMax.Value:0.0} °C" : "--";

        TxtHistSummary.Text =
            $"Muestras: {s.Count} ({s.Duration})   |   " +
            $"CPU Prom/Máx: {s.CpuAvg:0.0}% / {s.CpuMax:0.0}%   |   " +
            $"RAM Prom: {s.RamAvgPct:0.0}% (Mín libre: {s.RamMinFreeMb} MB)   |   " +
            $"Temp Prom/Pico: {tAvg} / {tMax}   |   " +
            $"Batería: {batRate}   |   " +
            $"Red sesión: ↓ {s.NetRxMb:0.00} MB · ↑ {s.NetTxMb:0.00} MB";

        CanvasHistory.Children.Clear();
        double w = CanvasHistory.ActualWidth;
        double h = CanvasHistory.ActualHeight;
        if (w < 120 || h < 80) return;

        double padL = 44, padR = 16, padT = 14, padB = 26;
        double pw = Math.Max(40, w - padL - padR);
        double ph = Math.Max(40, h - padT - padB);

        foreach (int pct in new[] { 0, 25, 50, 75, 100 })
        {
            double y = padT + ph - (pct / 100.0) * ph;
            CanvasHistory.Children.Add(new Line
            {
                X1 = padL, Y1 = y, X2 = padL + pw, Y2 = y,
                Stroke = BrushGridLine, StrokeThickness = 1,
                StrokeDashArray = [3, 4]
            });
            var lbl = new TextBlock { Text = $"{pct}%", Foreground = BrushMuted, FontSize = 10 };
            Canvas.SetLeft(lbl, 6);
            Canvas.SetTop(lbl, y - 7);
            CanvasHistory.Children.Add(lbl);
        }

        if (samples.Count < 2)
        {
            var empty = new TextBlock
            {
                Text = "Recopilando muestras en tiempo real (cada 1.4 s por canal persistente)...",
                Foreground = BrushMuted,
                FontSize = 12.5
            };
            Canvas.SetLeft(empty, padL + 24);
            Canvas.SetTop(empty, padT + ph / 2 - 10);
            CanvasHistory.Children.Add(empty);
            return;
        }

        int n = samples.Count;
        void DrawSeries(bool enabled, Func<HistorySample, double?> selector, double maxV, Brush brush)
        {
            if (!enabled) return;
            var pts = new PointCollection(n);
            for (int i = 0; i < n; i++)
            {
                double? v = selector(samples[i]);
                if (!v.HasValue) continue;
                double x = padL + (i / (double)(n - 1)) * pw;
                double y = padT + ph - Math.Clamp(v.Value / maxV, 0, 1) * ph;
                pts.Add(new Point(x, y));
            }
            if (pts.Count >= 2)
            {
                CanvasHistory.Children.Add(new Polyline
                {
                    Points = pts,
                    Stroke = brush,
                    StrokeThickness = 2.2,
                    StrokeLineJoin = PenLineJoin.Round
                });
            }
        }

        DrawSeries(ChkHistCpu.IsChecked == true, x => x.CpuPct, 100.0, BrushAccent);
        DrawSeries(ChkHistRam.IsChecked == true, x => x.RamUsedPct, 100.0, BrushGreen);
        DrawSeries(ChkHistBat.IsChecked == true, x => x.BatteryPct, 100.0, BrushPurple);
        DrawSeries(ChkHistTemp.IsChecked == true, x => x.TempC, 50.0, BrushAmber);

        foreach (double frac in new[] { 0.0, 0.5, 1.0 })
        {
            int idx = Math.Min(n - 1, (int)Math.Round(frac * (n - 1)));
            var tLbl = new TextBlock { Text = samples[idx].TimeStr, Foreground = BrushMuted, FontSize = 10 };
            Canvas.SetLeft(tLbl, padL + frac * pw - (frac == 1.0 ? 44 : frac == 0.5 ? 22 : 0));
            Canvas.SetTop(tLbl, padT + ph + 6);
            CanvasHistory.Children.Add(tLbl);
        }
    }

    private void BtnPauseHistory_Click(object sender, RoutedEventArgs e)
    {
        var res = _engine.ToggleHistoryPause();
        BtnPauseHistory.Content = _engine.IsHistoryPaused ? "▶ Reanudar" : "⏸ Pausar";
        ShowToast(res.Message, _engine.IsHistoryPaused ? BrushAmber : BrushGreen, 4000);
    }

    private void BtnClearHistory_Click(object sender, RoutedEventArgs e)
    {
        var res = _engine.ClearHistory();
        RenderHistoryChart();
        ShowToast(res.Message, BrushGreen, 4000);
    }

    private async void BtnExportHistoryCsv_Click(object sender, RoutedEventArgs e)
    {
        string csv = _engine.BuildHistoryCsv();
        if (csv.Split('\n').Length <= 2)
        {
            ShowToast("Aún no hay muestras grabadas en el historial.", BrushAmber, 4000);
            return;
        }
        var dlg = new Microsoft.Win32.SaveFileDialog
        {
            Title = "Exportar historial de rendimiento a CSV",
            FileName = $"historial_rendimiento_{DateTime.Now:yyyyMMdd_HHmmss}.csv",
            Filter = "Archivo CSV (*.csv)|*.csv|Todos los archivos (*.*)|*.*"
        };
        if (dlg.ShowDialog(this) == true)
        {
            await File.WriteAllTextAsync(dlg.FileName, csv, new System.Text.UTF8Encoding(true));
            ShowToast($"💾 Historial exportado en: {dlg.FileName}", BrushGreen, 5500);
        }
    }

    // ==================== PROCESOS ACTIVOS ====================
    private void TxtProcFilter_TextChanged(object sender, TextChangedEventArgs e) => RefreshProcessesGrid();

    private void RefreshProcessesGrid()
    {
        int? selectedPid = (GridProcesses.SelectedItem as ProcessItem)?.Pid;
        string q = (TxtProcFilter.Text ?? "").Trim();

        var filtered = _latestProcs
            .Where(p => string.IsNullOrEmpty(q) ||
                        p.Name.Contains(q, StringComparison.OrdinalIgnoreCase) ||
                        p.Pid.ToString().Contains(q, StringComparison.Ordinal))
            .ToList();

        _processesView.Clear();
        ProcessItem? toRestore = null;
        foreach (var item in filtered)
        {
            item.IsSelected = item.Stoppable && _checkedProcPackages.Contains(item.Package);
            _processesView.Add(item);
            if (selectedPid.HasValue && item.Pid == selectedPid.Value) toRestore = item;
        }
        if (toRestore != null) GridProcesses.SelectedItem = toRestore;
        TxtProcCount.Text = $"Mostrando {filtered.Count} de {_latestProcs.Count} procesos activos";
        UpdateProcessSelectionUi();
    }

    private void UpdateProcessSelectionUi()
    {
        var stoppableVisible = _processesView.Where(p => p.Stoppable).ToList();
        int checkedVisible = stoppableVisible.Count(p => p.IsSelected);
        int checkedTotal = _latestProcs
            .Where(p => p.Stoppable && _checkedProcPackages.Contains(p.Package))
            .Select(p => p.Package)
            .Distinct(StringComparer.OrdinalIgnoreCase)
            .Count();

        if (stoppableVisible.Count == 0 || checkedVisible == 0)
            ChkSelectAllProcs.IsChecked = false;
        else if (checkedVisible == stoppableVisible.Count)
            ChkSelectAllProcs.IsChecked = true;
        else
            ChkSelectAllProcs.IsChecked = null;

        BtnStopApp.Content = checkedTotal > 0
            ? $"⏹ Detener seleccionadas ({checkedTotal})"
            : "⏹ Detener App seleccionada";
    }

    private void ChkProc_Click(object sender, RoutedEventArgs e)
    {
        if (sender is not CheckBox cb || cb.DataContext is not ProcessItem proc) return;
        if (!proc.Stoppable)
        {
            proc.IsSelected = false;
            return;
        }
        bool isChecked = cb.IsChecked == true;
        proc.IsSelected = isChecked;
        if (isChecked)
            _checkedProcPackages.Add(proc.Package);
        else
            _checkedProcPackages.Remove(proc.Package);

        // Sincronizar otras filas que pertenezcan al mismo paquete
        foreach (var item in _processesView)
        {
            if (item.Stoppable && string.Equals(item.Package, proc.Package, StringComparison.OrdinalIgnoreCase))
                item.IsSelected = isChecked;
        }
        UpdateProcessSelectionUi();
    }

    private void ChkSelectAllProcs_Click(object sender, RoutedEventArgs e)
    {
        bool checkAll = ChkSelectAllProcs.IsChecked == true;
        foreach (var item in _processesView)
        {
            if (!item.Stoppable) continue;
            item.IsSelected = checkAll;
            if (checkAll)
                _checkedProcPackages.Add(item.Package);
            else
                _checkedProcPackages.Remove(item.Package);
        }
        UpdateProcessSelectionUi();
    }

    private async void BtnStopApp_Click(object sender, RoutedEventArgs e)
    {
        var checkedPackages = _latestProcs
            .Where(p => p.Stoppable && _checkedProcPackages.Contains(p.Package))
            .Select(p => p.Package)
            .Distinct(StringComparer.OrdinalIgnoreCase)
            .ToList();

        if (checkedPackages.Count > 0)
        {
            BtnStopApp.IsEnabled = false;
            ShowToast($"Deteniendo {checkedPackages.Count} aplicación(es) seleccionada(s)...", BrushAmber, 0);
            int okCount = 0;
            string lastErr = "";
            foreach (var pkg in checkedPackages)
            {
                var res = await _engine.StopAppSafeAsync(pkg);
                if (res.Ok)
                {
                    okCount++;
                    _checkedProcPackages.Remove(pkg);
                }
                else
                {
                    lastErr = res.Message;
                }
            }
            BtnStopApp.IsEnabled = true;
            RefreshProcessesGrid();
            ShowToast(
                okCount == checkedPackages.Count
                    ? $"Se detuvieron {okCount} aplicación(es) correctamente."
                    : $"Se detuvieron {okCount} de {checkedPackages.Count} aplicación(es). {lastErr}",
                okCount > 0 ? BrushGreen : BrushAmber);
            return;
        }

        if (GridProcesses.SelectedItem is not ProcessItem proc)
        {
            ShowToast("Marca las casillas o selecciona una aplicación en la tabla de procesos.", BrushAmber, 4000);
            return;
        }
        if (!proc.Stoppable)
        {
            ShowToast("🔒 Proceso del sistema protegido: solo se detienen apps de usuario por seguridad.", BrushAmber, 5000);
            return;
        }

        BtnStopApp.IsEnabled = false;
        ShowToast($"Deteniendo aplicación '{proc.Package}'...", BrushAmber, 0);
        var singleRes = await _engine.StopAppSafeAsync(proc.Package);
        BtnStopApp.IsEnabled = true;
        ShowToast(singleRes.Message, singleRes.Ok ? BrushGreen : BrushAmber);
    }

    // ==================== ACCIONES DE CONEXIÓN Y LIMPIEZA SEGURA ====================
    private async Task RefreshDevicesAsync()
    {
        _devices = await _engine.ListDevicesAsync();
        _suppressComboEvent = true;
        CmbDevices.ItemsSource = _devices.Count > 0
            ? _devices.Select(d => d.Label).ToList()
            : new List<string> { "Sin dispositivos detectados" };

        string? curSerial = _engine.GetSerial();
        int idx = _devices.FindIndex(d => d.Serial == curSerial);
        CmbDevices.SelectedIndex = idx >= 0 ? idx : 0;
        _suppressComboEvent = false;
    }

    private async void BtnRefreshDevices_Click(object sender, RoutedEventArgs e) => await RefreshDevicesAsync();

    private void CmbDevices_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_suppressComboEvent) return;
        int idx = CmbDevices.SelectedIndex;
        if (idx >= 0 && idx < _devices.Count && _devices[idx].State == "device")
        {
            _engine.SetSerial(_devices[idx].Serial);
        }
    }

    private async void BtnWifiUsb_Click(object sender, RoutedEventArgs e)
    {
        var usbDev = _devices.FirstOrDefault(d => d.Transport == "USB" && d.State == "device");
        if (usbDev == null)
        {
            MessageBox.Show(
                this,
                "Conecta primero el teléfono por cable USB (o usa 'Conectar IP / Wi-Fi' para Android 11+).",
                "Wi-Fi desde USB",
                MessageBoxButton.OK,
                MessageBoxImage.Information);
            return;
        }
        BtnWifiUsb.IsEnabled = false;
        ShowToast("Activando modo inalámbrico ADB por puerto 5555...", BrushAmber, 0);
        var res = await _engine.EnableWifiFromUsbAsync(usbDev.Serial);
        BtnWifiUsb.IsEnabled = true;
        await RefreshDevicesAsync();
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 6500);
    }

    private async void BtnConnectIpDialog_Click(object sender, RoutedEventArgs e)
    {
        var (accepted, target, pairAddr, pairCode) = ShowWifiDialog();
        if (!accepted || string.IsNullOrWhiteSpace(target)) return;

        ShowToast($"Conectando por Wi-Fi a {target}...", BrushAmber, 0);
        var res = await _engine.ConnectWirelessAsync(target, pairAddr, pairCode);
        await RefreshDevicesAsync();
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 6000);
    }

    private async void BtnFreeStorage_Click(object sender, RoutedEventArgs e)
    {
        BtnFreeStorage.IsEnabled = false;
        ShowToast("🧹 Liberando espacio seguro (solo cachés temporales; tus fotos, archivos y cuentas no se tocan)...", BrushAmber, 0);
        var res = await _engine.FreeStorageSafeAsync();
        BtnFreeStorage.IsEnabled = true;
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 7500);
    }

    private async void BtnFreeRam_Click(object sender, RoutedEventArgs e)
    {
        BtnFreeRam.IsEnabled = false;
        ShowToast("⚡ Liberando procesos inactivos en memoria RAM...", BrushAmber, 0);
        var res = await _engine.FreeRamAsync();
        BtnFreeRam.IsEnabled = true;
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 5500);
    }

    private async void BtnQuickOpt_Click(object sender, RoutedEventArgs e)
    {
        BtnQuickOpt.IsEnabled = false;
        ShowToast("🚀 Ejecutando optimización integral segura (RAM + cachés temporales)...", BrushAmber, 0);
        var res = await _engine.QuickOptimizeAsync();
        BtnQuickOpt.IsEnabled = true;
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 6500);
    }

    private async void BtnShot_Click(object sender, RoutedEventArgs e)
    {
        BtnShot.IsEnabled = false;
        ShowToast("📸 Capturando pantalla del teléfono...", BrushAmber, 0);
        string destFolder = System.IO.Path.Combine(RuntimeTools.AppBaseDir, "capturas");
        var res = await _engine.SaveScreenshotToPcAsync(destFolder);
        BtnShot.IsEnabled = true;
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 6000);
        if (res.Ok && !string.IsNullOrEmpty(res.ExtraPath) && File.Exists(res.ExtraPath))
        {
            try { Process.Start("explorer.exe", $"/select,\"{res.ExtraPath}\""); } catch { }
        }
    }

    // ==================== PESTAÑAS Y PANTALLA COMPARTIDA ====================
    private async void MainTabs_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (!ReferenceEquals(e.Source, MainTabs)) return;
        if (MainTabs.SelectedIndex != 2 && _previewActive)
        {
            _previewActive = false;
            BtnTogglePreview.Content = "▶ Iniciar vista aquí";
        }
        if (MainTabs.SelectedIndex == 0) RenderHistoryChart();
        else if (MainTabs.SelectedIndex == 1) RefreshProcessesGrid();
        else if (MainTabs.SelectedIndex == 3 && !_filesLoadedOnce)
        {
            _filesLoadedOnce = true;
            await LoadRemoteFilesAsync(TxtRemotePath.Text);
        }
    }

    private void BtnQuickMirror_Click(object sender, RoutedEventArgs e)
    {
        MainTabs.SelectedIndex = 2;
        LaunchScrcpyNow();
    }

    private void BtnLaunchScrcpy_Click(object sender, RoutedEventArgs e) => LaunchScrcpyNow();

    private void LaunchScrcpyNow()
    {
        string preset = (CmbScrcpyPreset.SelectedItem as ComboBoxItem)?.Tag?.ToString() ?? "high";
        var res = _engine.LaunchScrcpy(
            preset,
            ChkScrcpyOff.IsChecked == true,
            ChkScrcpyTop.IsChecked == true,
            ChkScrcpyViewOnly.IsChecked == true,
            ChkScrcpyMute.IsChecked == true);
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 6500);
    }

    private async void BtnNavKey_Click(object sender, RoutedEventArgs e)
    {
        if (sender is Button btn && int.TryParse(btn.Tag?.ToString(), out int kc))
        {
            await _engine.SendKeyAsync(kc);
            if (_previewActive) await Task.Delay(300).ContinueWith(_ => Dispatcher.InvokeAsync(CapturePreviewStepAsync));
        }
    }

    private void TxtRemoteInput_KeyDown(object sender, KeyEventArgs e)
    {
        if (e.Key == Key.Enter) BtnSendText_Click(sender, e);
    }

    private async void BtnSendText_Click(object sender, RoutedEventArgs e)
    {
        string txt = TxtRemoteInput.Text;
        if (string.IsNullOrWhiteSpace(txt)) return;
        TxtRemoteInput.Clear();
        var res = await _engine.SendTextAsync(txt);
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushAmber, 4000);
    }

    private async void BtnTogglePreview_Click(object sender, RoutedEventArgs e)
    {
        _previewActive = !_previewActive;
        BtnTogglePreview.Content = _previewActive ? "⏸ Pausar vista" : "▶ Iniciar vista aquí";
        if (_previewActive) await PreviewLoopAsync();
    }

    private async Task PreviewLoopAsync()
    {
        while (_previewActive)
        {
            await CapturePreviewStepAsync();
            await Task.Delay(800);
        }
    }

    private async Task CapturePreviewStepAsync()
    {
        if (_previewBusy) return;
        _previewBusy = true;
        try
        {
            byte[]? png = await _engine.CaptureScreenPngAsync();
            if (png != null)
            {
                using var ms = new MemoryStream(png);
                var bmp = new BitmapImage();
                bmp.BeginInit();
                bmp.CacheOption = BitmapCacheOption.OnLoad;
                bmp.StreamSource = ms;
                bmp.EndInit();
                bmp.Freeze();

                _previewRealW = bmp.PixelWidth;
                _previewRealH = bmp.PixelHeight;
                ImgScreenPreview.Source = bmp;
                TxtPreviewHint.Visibility = Visibility.Collapsed;
            }
        }
        finally
        {
            _previewBusy = false;
        }
    }

    private void ImgScreenPreview_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
    {
        _dragStart = e.GetPosition(ImgScreenPreview);
    }

    private async void ImgScreenPreview_MouseLeftButtonUp(object sender, MouseButtonEventArgs e)
    {
        if (!_dragStart.HasValue || _previewRealW <= 0 || _previewRealH <= 0 || ImgScreenPreview.ActualWidth <= 1)
            return;

        Point pStart = _dragStart.Value;
        Point pEnd = e.GetPosition(ImgScreenPreview);
        _dragStart = null;

        int rx1 = (int)Math.Round((pStart.X / ImgScreenPreview.ActualWidth) * _previewRealW);
        int ry1 = (int)Math.Round((pStart.Y / ImgScreenPreview.ActualHeight) * _previewRealH);
        int rx2 = (int)Math.Round((pEnd.X / ImgScreenPreview.ActualWidth) * _previewRealW);
        int ry2 = (int)Math.Round((pEnd.Y / ImgScreenPreview.ActualHeight) * _previewRealH);

        double dist = (pEnd - pStart).Length;
        if (dist < 12)
            await _engine.SendTapAsync(rx1, ry1);
        else
            await _engine.SendSwipeAsync(rx1, ry1, rx2, ry2, 260);

        await Task.Delay(320);
        await CapturePreviewStepAsync();
    }

    // ==================== TRANSFERENCIA DE ARCHIVOS ====================
    private async Task LoadRemoteFilesAsync(string path)
    {
        var (ok, normPath, items, msg) = await _engine.ListRemoteFilesAsync(path);
        if (!ok)
        {
            ShowToast(msg, BrushAmber, 4500);
            return;
        }
        TxtRemotePath.Text = normPath;
        _filesView.Clear();
        foreach (var it in items) _filesView.Add(it);
    }

    private async void BtnQuickFolder_Click(object sender, RoutedEventArgs e)
    {
        if (sender is Button b && b.Tag is string path)
            await LoadRemoteFilesAsync(path);
    }

    private async void BtnUpDir_Click(object sender, RoutedEventArgs e)
    {
        string cur = AdbEngine.NormalizeRemotePath(TxtRemotePath.Text).TrimEnd('/');
        int idx = cur.LastIndexOf('/');
        string parent = idx > 0 ? cur[..idx] : "/sdcard";
        await LoadRemoteFilesAsync(parent);
    }

    private async void BtnOpenRemotePath_Click(object sender, RoutedEventArgs e) =>
        await LoadRemoteFilesAsync(TxtRemotePath.Text);

    private async void TxtRemotePath_KeyDown(object sender, KeyEventArgs e)
    {
        if (e.Key == Key.Enter) await LoadRemoteFilesAsync(TxtRemotePath.Text);
    }

    private async void GridFiles_MouseDoubleClick(object sender, MouseButtonEventArgs e)
    {
        if (GridFiles.SelectedItem is not RemoteFileItem item) return;
        if (item.IsDir)
            await LoadRemoteFilesAsync(item.FullPath);
        else
            BtnPullPc_Click(sender, e);
    }

    private async void BtnMkdir_Click(object sender, RoutedEventArgs e)
    {
        string? name = ShowSimpleInputDialog("Nueva carpeta en el teléfono", "Ingresa el nombre de la nueva carpeta:");
        if (string.IsNullOrWhiteSpace(name)) return;
        var res = await _engine.CreateRemoteFolderAsync(TxtRemotePath.Text, name);
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 4500);
        if (res.Ok) await LoadRemoteFilesAsync(TxtRemotePath.Text);
    }

    private async void BtnPushFiles_Click(object sender, RoutedEventArgs e)
    {
        var dlg = new Microsoft.Win32.OpenFileDialog
        {
            Title = "Seleccionar archivo(s) de la PC para enviar al teléfono",
            Multiselect = true
        };
        if (dlg.ShowDialog(this) != true || dlg.FileNames.Length == 0) return;

        BtnPushFiles.IsEnabled = false;
        ShowToast($"⬆ Enviando {dlg.FileNames.Length} archivo(s) a {TxtRemotePath.Text}...", BrushAmber, 0);
        var res = await _engine.PushToPhoneAsync(dlg.FileNames, TxtRemotePath.Text);
        BtnPushFiles.IsEnabled = true;
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 6500);
        if (res.Ok) await LoadRemoteFilesAsync(TxtRemotePath.Text);
    }

    private async void BtnPushFolder_Click(object sender, RoutedEventArgs e)
    {
        var dlg = new Microsoft.Win32.OpenFolderDialog
        {
            Title = "Selecciona la carpeta de tu PC para enviar al teléfono"
        };
        if (dlg.ShowDialog(this) != true || string.IsNullOrWhiteSpace(dlg.FolderName))
            return;

        BtnPushFolder.IsEnabled = false;
        ShowToast($"⬆ Enviando carpeta '{System.IO.Path.GetFileName(dlg.FolderName)}'...", BrushAmber, 0);
        var res = await _engine.PushToPhoneAsync([dlg.FolderName], TxtRemotePath.Text);
        BtnPushFolder.IsEnabled = true;
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 6500);
        if (res.Ok) await LoadRemoteFilesAsync(TxtRemotePath.Text);
    }

    private async void BtnPullPc_Click(object sender, RoutedEventArgs e)
    {
        var selected = GridFiles.SelectedItems.OfType<RemoteFileItem>().Select(i => i.FullPath).ToList();
        if (selected.Count == 0)
        {
            ShowToast("Selecciona uno o más archivos/carpetas del teléfono primero.", BrushAmber, 4500);
            return;
        }

        string dlDir = System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "Downloads");
        var dlg = new Microsoft.Win32.OpenFolderDialog
        {
            Title = "Elige en qué carpeta de tu PC guardar los archivos del teléfono",
            InitialDirectory = Directory.Exists(dlDir) ? dlDir : RuntimeTools.AppBaseDir
        };
        if (dlg.ShowDialog(this) != true || string.IsNullOrWhiteSpace(dlg.FolderName))
            return;

        BtnPullPc.IsEnabled = false;
        ShowToast($"⬇ Descargando {selected.Count} elemento(s) a la PC...", BrushAmber, 0);
        var res = await _engine.PullFromPhoneAsync(selected, dlg.FolderName);
        BtnPullPc.IsEnabled = true;
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 6500);
        if (res.Ok && !string.IsNullOrEmpty(res.ExtraPath) && (File.Exists(res.ExtraPath) || Directory.Exists(res.ExtraPath)))
        {
            try { Process.Start("explorer.exe", $"/select,\"{res.ExtraPath}\""); } catch { }
        }
    }

    private async void BtnInstallApk_Click(object sender, RoutedEventArgs e)
    {
        var dlg = new Microsoft.Win32.OpenFileDialog
        {
            Title = "Seleccionar archivo .APK en la PC",
            Filter = "Paquete Android (*.apk)|*.apk|Todos los archivos (*.*)|*.*"
        };
        if (dlg.ShowDialog(this) != true) return;

        BtnInstallApk.IsEnabled = false;
        ShowToast($"📦 Instalando {System.IO.Path.GetFileName(dlg.FileName)}...", BrushAmber, 0);
        var res = await _engine.InstallApkAsync(dlg.FileName);
        BtnInstallApk.IsEnabled = true;
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 6500);
    }

    // ==================== CENTRO DE OPTIMIZACIÓN ====================
    private async void BtnAnimScale_Click(object sender, RoutedEventArgs e)
    {
        if (sender is Button b && b.Tag is string scale)
        {
            ShowToast("Aplicando escala de animaciones...", BrushAmber, 0);
            var res = await _engine.SetAnimationScaleAsync(scale);
            ShowToast(res.Message, res.Ok ? BrushGreen : BrushRed, 5000);
        }
    }

    private async void BtnOptDex_Click(object sender, RoutedEventArgs e)
    {
        BtnOptDex.IsEnabled = false;
        ShowToast("⚙ Optimizando paquetes Android (ART)... Puede tardar entre 10 y 40 segundos.", BrushAmber, 0);
        var res = await _engine.OptimizeAppsDexAsync();
        BtnOptDex.IsEnabled = true;
        ShowToast(res.Message, res.Ok ? BrushGreen : BrushAmber, 6500);
    }

    private async void BtnExportJson_Click(object sender, RoutedEventArgs e)
    {
        var st = _engine.GetLatest();
        if (!st.Connected)
        {
            ShowToast("Conecta un teléfono antes de exportar el diagnóstico.", BrushAmber, 4500);
            return;
        }
        var dlg = new Microsoft.Win32.SaveFileDialog
        {
            Title = "Guardar informe de diagnóstico JSON",
            FileName = $"diagnostico_turbo_{DateTime.Now:yyyyMMdd_HHmmss}.json",
            Filter = "Archivo JSON (*.json)|*.json"
        };
        if (dlg.ShowDialog(this) == true)
        {
            string json = JsonSerializer.Serialize(st, new JsonSerializerOptions { WriteIndented = true });
            await File.WriteAllTextAsync(dlg.FileName, json);
            ShowToast($"📄 Informe guardado en: {dlg.FileName}", BrushGreen, 5500);
        }
    }

    private async void BtnScanFolders_Click(object sender, RoutedEventArgs e)
    {
        BtnScanFolders.IsEnabled = false;
        ShowToast("🔍 Analizando tamaño de carpetas en modo solo lectura...", BrushAmber, 0);
        var (ok, folders, msg) = await _engine.AnalyzeFoldersReadOnlyAsync();
        BtnScanFolders.IsEnabled = true;
        _foldersView.Clear();
        foreach (var f in folders) _foldersView.Add(f);
        ShowToast(msg, ok ? BrushGreen : BrushRed, 5000);
    }

    // ==================== DIÁLOGOS MODALES OSCUROS ====================
    private (bool Accepted, string Target, string? PairAddr, string? PairCode) ShowWifiDialog()
    {
        var dlg = new Window
        {
            Title = "Conectar teléfono por Wi-Fi (ADB)",
            Width = 430, Height = 320,
            WindowStartupLocation = WindowStartupLocation.CenterOwner,
            Owner = this,
            ResizeMode = ResizeMode.NoResize,
            Background = new SolidColorBrush(Color.FromRgb(0x08, 0x0D, 0x1A)),
            Foreground = Brushes.White
        };

        var sp = new StackPanel { Margin = new Thickness(18) };
        sp.Children.Add(new TextBlock { Text = "Conexión inalámbrica (misma red Wi-Fi)", FontSize = 15, FontWeight = FontWeights.Bold, Margin = new Thickness(0, 0, 0, 8) });

        sp.Children.Add(new TextBlock { Text = "IP:Puerto de conexión (ej. 192.168.1.50:5555):", Foreground = BrushMuted, FontSize = 11.5 });
        var tbTarget = new TextBox { Style = (Style)FindResource("DarkTextBox"), Margin = new Thickness(0, 3, 0, 8) };
        sp.Children.Add(tbTarget);

        sp.Children.Add(new TextBlock { Text = "IP:Puerto de emparejamiento (opcional, Android 11+):", Foreground = BrushMuted, FontSize = 11.5 });
        var tbPair = new TextBox { Style = (Style)FindResource("DarkTextBox"), Margin = new Thickness(0, 3, 0, 8) };
        sp.Children.Add(tbPair);

        sp.Children.Add(new TextBlock { Text = "Código de 6 dígitos (opcional):", Foreground = BrushMuted, FontSize = 11.5 });
        var tbCode = new TextBox { Style = (Style)FindResource("DarkTextBox"), Margin = new Thickness(0, 3, 0, 14) };
        sp.Children.Add(tbCode);

        var btnRow = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right };
        bool ok = false;
        var btnCancel = new Button { Style = (Style)FindResource("FlatBtn"), Content = "Cancelar", Margin = new Thickness(0, 0, 8, 0) };
        btnCancel.Click += (_, _) => dlg.Close();
        var btnOk = new Button { Style = (Style)FindResource("FlatBtn"), Background = BrushAccent, Content = "Conectar ahora" };
        btnOk.Click += (_, _) => { ok = true; dlg.Close(); };
        btnRow.Children.Add(btnCancel);
        btnRow.Children.Add(btnOk);
        sp.Children.Add(btnRow);

        dlg.Content = sp;
        dlg.ShowDialog();
        return (ok, tbTarget.Text.Trim(), tbPair.Text.Trim(), tbCode.Text.Trim());
    }

    private string? ShowSimpleInputDialog(string title, string prompt)
    {
        var dlg = new Window
        {
            Title = title,
            Width = 380, Height = 180,
            WindowStartupLocation = WindowStartupLocation.CenterOwner,
            Owner = this,
            ResizeMode = ResizeMode.NoResize,
            Background = new SolidColorBrush(Color.FromRgb(0x08, 0x0D, 0x1A)),
            Foreground = Brushes.White
        };

        var sp = new StackPanel { Margin = new Thickness(18) };
        sp.Children.Add(new TextBlock { Text = prompt, Foreground = BrushMuted, Margin = new Thickness(0, 0, 0, 8) });
        var tb = new TextBox { Style = (Style)FindResource("DarkTextBox"), Margin = new Thickness(0, 0, 0, 14) };
        sp.Children.Add(tb);

        bool ok = false;
        var btnRow = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right };
        var btnCancel = new Button { Style = (Style)FindResource("FlatBtn"), Content = "Cancelar", Margin = new Thickness(0, 0, 8, 0) };
        btnCancel.Click += (_, _) => dlg.Close();
        var btnOk = new Button { Style = (Style)FindResource("FlatBtn"), Background = BrushAccent, Content = "Crear" };
        btnOk.Click += (_, _) => { ok = true; dlg.Close(); };
        btnRow.Children.Add(btnCancel);
        btnRow.Children.Add(btnOk);
        sp.Children.Add(btnRow);

        dlg.Content = sp;
        dlg.ShowDialog();
        return ok ? tb.Text.Trim() : null;
    }
}
