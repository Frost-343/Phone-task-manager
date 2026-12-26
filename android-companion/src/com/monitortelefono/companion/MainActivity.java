package com.monitortelefono.companion;

import android.Manifest;
import android.app.Activity;
import android.app.ActivityManager;
import android.app.AlertDialog;
import android.app.DownloadManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.hardware.Sensor;
import android.hardware.SensorManager;
import android.net.Uri;
import android.net.DhcpInfo;
import android.net.TrafficStats;
import android.net.wifi.WifiInfo;
import android.net.wifi.WifiManager;
import android.os.BatteryManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.os.StatFs;
import android.os.SystemClock;
import android.provider.Settings;
import android.util.DisplayMetrics;
import android.view.Display;
import android.view.Gravity;
import android.view.View;
import android.view.Window;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.Switch;
import android.widget.TextView;
import android.widget.Toast;

import java.io.BufferedReader;
import java.io.File;
import java.io.InputStreamReader;
import java.net.InetAddress;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Date;
import java.util.List;
import java.util.Locale;

public class MainActivity extends Activity {

    public static final String PREFS_NAME = "monitor_companion_prefs";
    public static final String PREF_ALERTS_ENABLED = "pc_alerts_enabled";
    public static final String PREF_BG_SERVICE = "bg_monitor_enabled";
    public static final String PREF_BAT_LIMIT_PCT = "bat_limit_pct";
    public static final String PREF_TEMP_ALERT = "temp_alert_enabled";
    public static final String PREF_THEME = "ui_theme_mode"; // 0=Classic, 1=Dark, 2=Light

    private static final String ACTION_PC_HEARTBEAT = "com.monitortelefono.companion.PC_HEARTBEAT";
    private static final String CHANNEL_PC_ALERTS = "pc_connection_alerts";
    private static final String CHANNEL_BAT_ALERTS = "battery_guard_alerts";
    private static final int NOTIF_ID_PC_STATUS = 1001;
    private static final int NOTIF_ID_BAT_LIMIT = 1002;
    private static final int REQ_POST_NOTIFICATIONS = 2001;
    private static final int REQ_PICK_FILES_TRANSFER = 2010;
    private static final long HEARTBEAT_TIMEOUT_MS = 7500L;

    // Containers & Themeable Views
    private LinearLayout rootLayout;
    private LinearLayout headerContainer;
    private LinearLayout bottomNavContainer;
    private LinearLayout tabPanelContainer;
    private LinearLayout tabTransferContainer;
    private LinearLayout tabHardwareContainer;
    private LinearLayout tabToolsContainer;
    private LinearLayout cardHero;
    private LinearLayout cardTransferRadar;
    private LinearLayout cardTransferActions;
    private LinearLayout cardTransferActive;
    private LinearLayout cardTransferHistory;
    private LinearLayout transferPcListContainer;
    private LinearLayout transferHistoryContainer;
    private LinearLayout tileBattery;
    private LinearLayout tileTemp;
    private LinearLayout tileRam;
    private LinearLayout tileStorage;
    private LinearLayout cardCare;
    private LinearLayout cardHistory;
    private View headerDivider;
    private View bottomNavDivider;
    private LinearLayout cardHwCpu;
    private LinearLayout cardHwDisplay;
    private LinearLayout cardHwSensors;
    private LinearLayout cardClipboardPc;
    private LinearLayout cardNetwork;
    private LinearLayout cardActions;
    private LinearLayout boxIp;
    private LinearLayout boxLastClip;
    private LinearLayout boxTransferWeb;
    private LinearLayout kpiHwSoc;
    private LinearLayout kpiHwDisplay;
    private LinearLayout kpiHwMemory;
    private LinearLayout kpiHwBattery;
    private LinearLayout hwCpuCoresGrid;
    private LinearLayout hwSpecsTableContainer;
    private LinearLayout hwSensorsChipContainer;

    private TextView tvAppTitle;
    private TextView tvDeviceInfo;
    private TextView tvRustBadge;
    private TextView tvWifiIp;
    private TextView tvHeroPin;
    private TextView tvPcStatus;
    private TextView tvPcSummary;
    private TextView tvAdbStatus;
    private TextView tvBattery;
    private TextView tvBatteryPct;
    private TextView tvBatteryPower;
    private TextView tvTempLabel;
    private TextView tvTempValue;
    private TextView tvThermalBadge;
    private TextView tvRam;
    private TextView tvRamPct;
    private TextView tvStorage;
    private TextView tvStoragePct;

    private TextView tvHwSocName;
    private TextView tvHwCpuMeta;
    private TextView tvHwCpuAvgPill;
    private TextView tvHwCpuCoresLive;
    private TextView tvHwDisplaySystem;
    private TextView tvHwSensors;
    private TextView tvHwSensorCountBadge;
    private TextView tvTransferCountBadge;
    private TextView tvKpiSocVal;
    private TextView tvKpiSocSub;
    private TextView tvKpiDisplayVal;
    private TextView tvKpiDisplaySub;
    private TextView tvKpiMemoryVal;
    private TextView tvKpiMemorySub;
    private TextView tvKpiBatteryVal;
    private TextView tvKpiBatterySub;

    private TextView tvNetSpeedLive;
    private TextView tvWifiDetails;
    private EditText etPingHost;
    private TextView tvPingResult;
    private TextView tvRamCleanResult;
    private TextView tvHistoryStats;
    private TextView tvHistorySparklines;
    private TextView tvLastClipMeta;
    private TextView tvLastClipContent;
    private TextView tvTileTip;
    private TextView tvFooterVersion;

    private ProgressBar pbBattery;
    private ProgressBar pbTemp;
    private ProgressBar pbRam;
    private ProgressBar pbStorage;
    private HealthScoreRingView healthScoreRing;
    private BentoAreaChartView chartRam;
    private BentoAreaChartView chartTemp;
    private BentoAreaChartView chartWatts;
    private BentoAreaChartView chartNetwork;

    private Button btnHeaderGuide;
    private Button btnLangToggle;
    private Button btnThemeToggle;
    private Button btnTabPanel;
    private Button btnTabTransfer;
    private Button btnTabHardware;
    private Button btnTabTools;
    private Button btnCopyIp;
    private Button btnHeroOpenTransfer;
    private Button btnNotifPermission;
    private Button btnTransferScan;
    private Button btnTransferManualIp;
    private Button btnTransferCopyWeb;
    private Button btnTransferSend;
    private Button btnTransferReceive;
    private Button btnCatPhotos;
    private Button btnCatVideos;
    private Button btnCatAudio;
    private Button btnCatApks;
    private Button btnCatDocs;
    private Button btnCatAllFiles;
    private Button btnTransferClearHistory;
    private TextView tvTransferPinBadge;
    private TextView tvTransferStatus;
    private TextView tvTransferWebUrl;
    private TextView tvTransferActiveTitle;
    private TextView tvTransferActiveSpeed;
    private TextView tvTransferActiveSub;
    private ProgressBar pbTransferTransfer;
    private String pendingPickCategory = "File";
    private Button btnLimOff;
    private Button btnLim80;
    private Button btnLim90;
    private Button btnLim100;
    private Button btnQuickFreeRam;
    private Button btnCopySpecs;
    private Button btnRunPing;
    private Button btnFullFreeRam;
    private Button btnOpenDownloads;
    private Button btnOpenDevSettings;
    private Button btnOpenWifiSettings;
    private Button btnQuickGuide;
    private Button btnResetHistory;
    private Button btnCopyLastClip;
    private Button btnOpenLastUrl;

    private Switch swAlerts;
    private Switch swBgService;
    private Switch swClipNotify;
    private Switch swClipAutoOpen;

    private final Handler handler = new Handler(Looper.getMainLooper());
    private SharedPreferences prefs;

    private int activeTab = 0; // 0=Panel, 1=Transferir (Transfer), 2=Hardware, 3=Tools
    private int themeMode = 0; // 0=Studio Oscuro, 1=OLED Carbón, 2=Claro Día, 3=Aurora
    private int batLimitPct = 0;
    private boolean alertsEnabled = true;
    private boolean bgServiceEnabled = false;
    private boolean suppressBgSwitchCallback = false;

    private String currentIp = "";
    private String gatewayIp = "";
    private long lastPcHeartbeatMs = 0L;
    private String lastPcName = "";
    private String lastPcTransport = "";
    private boolean pcConnected = false;
    private boolean lastUsbPlugged = false;
    private long lastBatLimitAlertMs = 0L;
    private long lastTempAlertMs = 0L;

    private long prevRxBytes = -1L;
    private long prevTxBytes = -1L;
    private long prevNetAtMs = 0L;
    private int cachedDesignMah = 0;
    private String lastFullSpecsSummary = "";
    private boolean pingRunning = false;

    private final BroadcastReceiver appReceiver = new BroadcastReceiver() {
        @Override
        public void onReceive(Context context, Intent intent) {
            if (intent == null || intent.getAction() == null) {
                return;
            }
            String action = intent.getAction();
            if (ACTION_PC_HEARTBEAT.equals(action)) {
                lastPcHeartbeatMs = System.currentTimeMillis();
                String pc = intent.getStringExtra("pc");
                String transport = intent.getStringExtra("transport");
                lastPcName = (pc != null && !pc.isEmpty()) ? pc : "PC";
                lastPcTransport = (transport != null && !transport.isEmpty()) ? transport : "ADB";

                prefs.edit()
                        .putLong("last_hb_ms", lastPcHeartbeatMs)
                        .putString("last_pc_name", lastPcName)
                        .putString("last_pc_via", lastPcTransport)
                        .apply();

                boolean wasConnected = pcConnected;
                pcConnected = true;
                if (!wasConnected && !bgServiceEnabled) {
                    sendPcConnectionNotification(true);
                }
                scheduleDisconnectWatchdog();
                updatePcStatusText(lastUsbPlugged);
            } else if (MonitorForegroundService.ACTION_STATE_UPDATED.equals(action)) {
                bgServiceEnabled = prefs.getBoolean(PREF_BG_SERVICE, false);
                suppressBgSwitchCallback = true;
                swBgService.setChecked(bgServiceEnabled);
                suppressBgSwitchCallback = false;
            } else if (PcClipboardReceiver.ACTION_CLIP_UPDATED.equals(action)) {
                refreshClipboardCard();
            } else if (TransferStore.ACTION_LAN_STATE_CHANGED.equals(action)) {
                refreshTransferUi();
                updatePcStatusText(lastUsbPlugged);
            }
        }
    };

    private final Runnable refreshTask = new Runnable() {
        @Override
        public void run() {
            updateMetrics();
            handler.postDelayed(this, 2000L);
        }
    };

    private final Runnable disconnectWatchdog = new Runnable() {
        @Override
        public void run() {
            if (!pcConnected) {
                return;
            }
            long ageMs = System.currentTimeMillis() - lastPcHeartbeatMs;
            if (ageMs > HEARTBEAT_TIMEOUT_MS) {
                pcConnected = false;
                if (!bgServiceEnabled) {
                    sendPcConnectionNotification(false);
                }
                updatePcStatusText(lastUsbPlugged);
            } else {
                handler.postDelayed(this, 3000L);
            }
        }
    };

    @Override
    protected void attachBaseContext(Context newBase) {
        super.attachBaseContext(I18n.wrapContext(newBase));
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        prefs = getSharedPreferences(PREFS_NAME, MODE_PRIVATE);
        alertsEnabled = prefs.getBoolean(PREF_ALERTS_ENABLED, true);
        bgServiceEnabled = prefs.getBoolean(PREF_BG_SERVICE, false);
        batLimitPct = prefs.getInt(PREF_BAT_LIMIT_PCT, 0);
        themeMode = prefs.getInt(PREF_THEME, 0);
        lastPcHeartbeatMs = prefs.getLong("last_hb_ms", 0L);
        lastPcName = prefs.getString("last_pc_name", "");
        lastPcTransport = prefs.getString("last_pc_via", "");

        bindViews();
        cachedDesignMah = queryPowerProfileMah();

        tvDeviceInfo.setText(String.format(
                Locale.getDefault(),
                "%s %s · Android %s (SDK %d)",
                Build.MANUFACTURER.toUpperCase(Locale.getDefault()),
                Build.MODEL,
                Build.VERSION.RELEASE,
                Build.VERSION.SDK_INT
        ));
        tvRustBadge.setText("BETA 0.6.0");

        setupListeners();
        createNotificationChannels();
        if (alertsEnabled) {
            ensureNotificationPermission(false);
        }
        refreshNotificationPermissionButton();

        if (bgServiceEnabled) {
            startMonitorServiceSafe();
        }
        CompanionLanServer.getInstance(this).ensureStarted();
        CompanionLanServer.getInstance(this).sendDiscoveryBurstNow();

        applyTheme();
        selectTab(0);
        populateStaticSensorsInfo();

        IntentFilter filter = new IntentFilter();
        filter.addAction(ACTION_PC_HEARTBEAT);
        filter.addAction(MonitorForegroundService.ACTION_STATE_UPDATED);
        filter.addAction(PcClipboardReceiver.ACTION_CLIP_UPDATED);
        filter.addAction(TransferStore.ACTION_LAN_STATE_CHANGED);
        if (Build.VERSION.SDK_INT >= 33) {
            registerReceiver(appReceiver, filter, Context.RECEIVER_EXPORTED);
        } else {
            registerReceiver(appReceiver, filter);
        }
        refreshClipboardCard();
        refreshTransferUi();
        handleIncomingIntent(getIntent());
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        handleIncomingIntent(intent);
    }

    private void bindViews() {
        rootLayout = findViewById(R.id.rootLayout);
        headerContainer = findViewById(R.id.headerContainer);
        bottomNavContainer = findViewById(R.id.bottomNavContainer);
        tabPanelContainer = findViewById(R.id.tabPanelContainer);
        tabTransferContainer = findViewById(R.id.tabTransferContainer);
        tabHardwareContainer = findViewById(R.id.tabHardwareContainer);
        tabToolsContainer = findViewById(R.id.tabToolsContainer);

        cardHero = findViewById(R.id.cardHero);
        cardTransferRadar = findViewById(R.id.cardTransferRadar);
        cardTransferActions = findViewById(R.id.cardTransferActions);
        cardTransferActive = findViewById(R.id.cardTransferActive);
        cardTransferHistory = findViewById(R.id.cardTransferHistory);
        transferPcListContainer = findViewById(R.id.transferPcListContainer);
        transferHistoryContainer = findViewById(R.id.transferHistoryContainer);
        tileBattery = findViewById(R.id.tileBattery);
        tileTemp = findViewById(R.id.tileTemp);
        tileRam = findViewById(R.id.tileRam);
        tileStorage = findViewById(R.id.tileStorage);
        cardCare = findViewById(R.id.cardCare);
        cardHistory = findViewById(R.id.cardHistory);
        headerDivider = findViewById(R.id.headerDivider);
        bottomNavDivider = findViewById(R.id.bottomNavDivider);
        cardHwCpu = findViewById(R.id.cardHwCpu);
        cardHwDisplay = findViewById(R.id.cardHwDisplay);
        cardHwSensors = findViewById(R.id.cardHwSensors);
        cardClipboardPc = findViewById(R.id.cardClipboardPc);
        cardNetwork = findViewById(R.id.cardNetwork);
        cardActions = findViewById(R.id.cardActions);
        boxIp = findViewById(R.id.boxIp);
        boxLastClip = findViewById(R.id.boxLastClip);
        boxTransferWeb = findViewById(R.id.boxTransferWeb);
        kpiHwSoc = findViewById(R.id.kpiHwSoc);
        kpiHwDisplay = findViewById(R.id.kpiHwDisplay);
        kpiHwMemory = findViewById(R.id.kpiHwMemory);
        kpiHwBattery = findViewById(R.id.kpiHwBattery);
        hwCpuCoresGrid = findViewById(R.id.hwCpuCoresGrid);
        hwSpecsTableContainer = findViewById(R.id.hwSpecsTableContainer);
        hwSensorsChipContainer = findViewById(R.id.hwSensorsChipContainer);

        tvAppTitle = findViewById(R.id.tvAppTitle);
        tvDeviceInfo = findViewById(R.id.tvDeviceInfo);
        tvRustBadge = findViewById(R.id.tvRustBadge);
        tvWifiIp = findViewById(R.id.tvWifiIp);
        tvHeroPin = findViewById(R.id.tvHeroPin);
        tvPcStatus = findViewById(R.id.tvPcStatus);
        tvPcSummary = findViewById(R.id.tvPcSummary);
        tvAdbStatus = findViewById(R.id.tvAdbStatus);
        tvBattery = findViewById(R.id.tvBattery);
        tvBatteryPct = findViewById(R.id.tvBatteryPct);
        tvBatteryPower = findViewById(R.id.tvBatteryPower);
        tvTempLabel = findViewById(R.id.tvTempLabel);
        tvTempValue = findViewById(R.id.tvTempValue);
        tvThermalBadge = findViewById(R.id.tvThermalBadge);
        tvRam = findViewById(R.id.tvRam);
        tvRamPct = findViewById(R.id.tvRamPct);
        tvStorage = findViewById(R.id.tvStorage);
        tvStoragePct = findViewById(R.id.tvStoragePct);

        tvHwSocName = findViewById(R.id.tvHwSocName);
        tvHwCpuMeta = findViewById(R.id.tvHwCpuMeta);
        tvHwCpuAvgPill = findViewById(R.id.tvHwCpuAvgPill);
        tvHwCpuCoresLive = findViewById(R.id.tvHwCpuCoresLive);
        tvHwDisplaySystem = findViewById(R.id.tvHwDisplaySystem);
        tvHwSensors = findViewById(R.id.tvHwSensors);
        tvHwSensorCountBadge = findViewById(R.id.tvHwSensorCountBadge);
        tvTransferCountBadge = findViewById(R.id.tvTransferCountBadge);
        tvKpiSocVal = findViewById(R.id.tvKpiSocVal);
        tvKpiSocSub = findViewById(R.id.tvKpiSocSub);
        tvKpiDisplayVal = findViewById(R.id.tvKpiDisplayVal);
        tvKpiDisplaySub = findViewById(R.id.tvKpiDisplaySub);
        tvKpiMemoryVal = findViewById(R.id.tvKpiMemoryVal);
        tvKpiMemorySub = findViewById(R.id.tvKpiMemorySub);
        tvKpiBatteryVal = findViewById(R.id.tvKpiBatteryVal);
        tvKpiBatterySub = findViewById(R.id.tvKpiBatterySub);

        tvNetSpeedLive = findViewById(R.id.tvNetSpeedLive);
        tvWifiDetails = findViewById(R.id.tvWifiDetails);
        etPingHost = findViewById(R.id.etPingHost);
        tvPingResult = findViewById(R.id.tvPingResult);
        tvRamCleanResult = findViewById(R.id.tvRamCleanResult);
        tvHistoryStats = findViewById(R.id.tvHistoryStats);
        tvHistorySparklines = findViewById(R.id.tvHistorySparklines);
        tvLastClipMeta = findViewById(R.id.tvLastClipMeta);
        tvLastClipContent = findViewById(R.id.tvLastClipContent);
        tvTileTip = findViewById(R.id.tvTileTip);
        tvFooterVersion = findViewById(R.id.tvFooterVersion);

        pbBattery = findViewById(R.id.pbBattery);
        pbTemp = findViewById(R.id.pbTemp);
        pbRam = findViewById(R.id.pbRam);
        pbStorage = findViewById(R.id.pbStorage);
        healthScoreRing = findViewById(R.id.healthScoreRing);
        chartRam = findViewById(R.id.chartRam);
        chartTemp = findViewById(R.id.chartTemp);
        chartWatts = findViewById(R.id.chartWatts);
        chartNetwork = findViewById(R.id.chartNetwork);
        if (chartRam != null) chartRam.setRange(0f, 100f, false);
        if (chartTemp != null) chartTemp.setRange(20f, 50f, true);
        if (chartWatts != null) chartWatts.setRange(0f, 35f, true);
        if (chartNetwork != null) chartNetwork.setRange(0f, 100f, true);

        btnHeaderGuide = findViewById(R.id.btnHeaderGuide);
        btnLangToggle = findViewById(R.id.btnLangToggle);
        btnThemeToggle = findViewById(R.id.btnThemeToggle);
        btnTabPanel = findViewById(R.id.btnTabPanel);
        btnTabTransfer = findViewById(R.id.btnTabTransfer);
        btnTabHardware = findViewById(R.id.btnTabHardware);
        btnTabTools = findViewById(R.id.btnTabTools);
        btnCopyIp = findViewById(R.id.btnCopyIp);
        btnHeroOpenTransfer = findViewById(R.id.btnHeroOpenTransfer);
        btnNotifPermission = findViewById(R.id.btnNotifPermission);
        btnTransferScan = findViewById(R.id.btnTransferScan);
        btnTransferManualIp = findViewById(R.id.btnTransferManualIp);
        btnTransferCopyWeb = findViewById(R.id.btnTransferCopyWeb);
        btnTransferSend = findViewById(R.id.btnTransferSend);
        btnTransferReceive = findViewById(R.id.btnTransferReceive);
        btnCatPhotos = findViewById(R.id.btnCatPhotos);
        btnCatVideos = findViewById(R.id.btnCatVideos);
        btnCatAudio = findViewById(R.id.btnCatAudio);
        btnCatApks = findViewById(R.id.btnCatApks);
        btnCatDocs = findViewById(R.id.btnCatDocs);
        btnCatAllFiles = findViewById(R.id.btnCatAllFiles);
        btnTransferClearHistory = findViewById(R.id.btnTransferClearHistory);
        tvTransferPinBadge = findViewById(R.id.tvTransferPinBadge);
        tvTransferStatus = findViewById(R.id.tvTransferStatus);
        tvTransferWebUrl = findViewById(R.id.tvTransferWebUrl);
        tvTransferActiveTitle = findViewById(R.id.tvTransferActiveTitle);
        tvTransferActiveSpeed = findViewById(R.id.tvTransferActiveSpeed);
        tvTransferActiveSub = findViewById(R.id.tvTransferActiveSub);
        pbTransferTransfer = findViewById(R.id.pbTransferTransfer);
        btnLimOff = findViewById(R.id.btnLimOff);
        btnLim80 = findViewById(R.id.btnLim80);
        btnLim90 = findViewById(R.id.btnLim90);
        btnLim100 = findViewById(R.id.btnLim100);
        btnQuickFreeRam = findViewById(R.id.btnQuickFreeRam);
        btnCopySpecs = findViewById(R.id.btnCopySpecs);
        btnRunPing = findViewById(R.id.btnRunPing);
        btnFullFreeRam = findViewById(R.id.btnFullFreeRam);
        btnOpenDownloads = findViewById(R.id.btnOpenDownloads);
        btnOpenDevSettings = findViewById(R.id.btnOpenDevSettings);
        btnOpenWifiSettings = findViewById(R.id.btnOpenWifiSettings);
        btnQuickGuide = findViewById(R.id.btnQuickGuide);
        btnResetHistory = findViewById(R.id.btnResetHistory);
        btnCopyLastClip = findViewById(R.id.btnCopyLastClip);
        btnOpenLastUrl = findViewById(R.id.btnOpenLastUrl);

        swAlerts = findViewById(R.id.swAlerts);
        swBgService = findViewById(R.id.swBgService);
        swClipNotify = findViewById(R.id.swClipNotify);
        swClipAutoOpen = findViewById(R.id.swClipAutoOpen);
    }

    private void setupListeners() {
        btnTabPanel.setOnClickListener(v -> selectTab(0));
        btnTabTransfer.setOnClickListener(v -> selectTab(1));
        btnTabHardware.setOnClickListener(v -> selectTab(2));
        btnTabTools.setOnClickListener(v -> selectTab(3));
        btnHeroOpenTransfer.setOnClickListener(v -> selectTab(1));

        btnTransferScan.setOnClickListener(v -> {
            CompanionLanServer.getInstance(this).ensureStarted();
            CompanionLanServer.getInstance(this).sendDiscoveryBurstNow();
            Toast.makeText(this, I18n.tr("📡 Searching for PC MonitorTelefono in your Wi-Fi...", "📡 Buscando PC MonitorTelefono en tu Wi-Fi..."), Toast.LENGTH_SHORT).show();
            refreshTransferUi();
        });
        btnTransferManualIp.setOnClickListener(v -> showManualPcConnectDialog());
        btnTransferCopyWeb.setOnClickListener(v -> {
            String ip = MonitorForegroundService.getWifiIpv4();
            if (ip == null || ip.isEmpty()) {
                Toast.makeText(this, I18n.tr("Connect the mobile to a Wi-Fi network first", "Conecta el móvil a una red Wi-Fi primero"), Toast.LENGTH_SHORT).show();
                return;
            }
            String url = "http://" + ip + ":" + TransferStore.PHONE_HTTP_PORT;
            copyToClipboard("Web PC URL", url, I18n.tr("Web PC URL copied: ", "URL Web PC copiada: ") + url);
        });
        btnTransferSend.setOnClickListener(v -> launchTransferFilePicker("*/*", I18n.tr("File", "Archivo")));
        btnTransferReceive.setOnClickListener(v -> showReceiveGuideDialog());
        btnCatPhotos.setOnClickListener(v -> launchTransferFilePicker("image/*", "Foto"));
        btnCatVideos.setOnClickListener(v -> launchTransferFilePicker("video/*", "Video"));
        btnCatAudio.setOnClickListener(v -> launchTransferFilePicker("audio/*", I18n.tr("Music", "Música")));
        btnCatApks.setOnClickListener(v -> showInstalledAppsApkPicker());
        btnCatDocs.setOnClickListener(v -> launchTransferFilePicker("application/*", "Documento"));
        btnCatAllFiles.setOnClickListener(v -> launchTransferFilePicker("*/*", I18n.tr("File", "Archivo")));
        btnTransferClearHistory.setOnClickListener(v -> {
            TransferStore.clearHistory(this);
            refreshTransferUi();
        });

        btnHeaderGuide.setOnClickListener(v -> AppDialogs.showQuickGuideDialog(this, themeMode, () -> selectTab(1)));
        btnQuickGuide.setOnClickListener(v -> AppDialogs.showQuickGuideDialog(this, themeMode, () -> selectTab(1)));
        btnLangToggle.setOnClickListener(v -> showLanguageDialog());
        btnThemeToggle.setOnClickListener(v -> showThemeDialog());

        swAlerts.setChecked(alertsEnabled);
        swAlerts.setOnCheckedChangeListener((buttonView, isChecked) -> {
            alertsEnabled = isChecked;
            prefs.edit().putBoolean(PREF_ALERTS_ENABLED, isChecked).apply();
            if (isChecked) {
                ensureNotificationPermission(true);
            }
            refreshNotificationPermissionButton();
        });

        swBgService.setChecked(bgServiceEnabled);
        swBgService.setOnCheckedChangeListener((buttonView, isChecked) -> {
            if (suppressBgSwitchCallback) {
                return;
            }
            bgServiceEnabled = isChecked;
            prefs.edit().putBoolean(PREF_BG_SERVICE, isChecked).apply();
            if (isChecked) {
                ensureNotificationPermission(true);
                startMonitorServiceSafe();
                Toast.makeText(this, I18n.tr("Background Monitor Activated", "Monitor en segundo plano activado"), Toast.LENGTH_SHORT).show();
            } else {
                stopService(new Intent(this, MonitorForegroundService.class));
                Toast.makeText(this, I18n.tr("Background Monitor Deactivated", "Monitor en segundo plano detenido"), Toast.LENGTH_SHORT).show();
            }
        });

        btnNotifPermission.setOnClickListener(v -> ensureNotificationPermission(true));

        btnCopyIp.setOnClickListener(v -> {
            if (currentIp.isEmpty() || currentIp.equals("--")) {
                Toast.makeText(this, I18n.tr("Connect to a Wi-Fi network first", "Conéctate a una red Wi-Fi primero"), Toast.LENGTH_SHORT).show();
                return;
            }
            copyToClipboard("Wi-Fi IP", currentIp, I18n.tr("IP copied: ", "IP copiada: ") + currentIp);
        });

        btnLimOff.setOnClickListener(v -> setBatteryLimit(0));
        btnLim80.setOnClickListener(v -> setBatteryLimit(80));
        btnLim90.setOnClickListener(v -> setBatteryLimit(90));
        btnLim100.setOnClickListener(v -> setBatteryLimit(100));

        btnQuickFreeRam.setOnClickListener(v -> cleanBackgroundRam());
        btnFullFreeRam.setOnClickListener(v -> cleanBackgroundRam());

        btnCopySpecs.setOnClickListener(v -> {
            if (!lastFullSpecsSummary.isEmpty()) {
                copyToClipboard(I18n.tr("Technical Sheet", "Ficha Técnica"), lastFullSpecsSummary, I18n.tr("Technical Sheet copied to clipboard", "Ficha técnica copiada al portapapeles"));
            }
        });

        btnRunPing.setOnClickListener(v -> executePingTest());

        btnOpenDownloads.setOnClickListener(v -> openDownloadsFolder());
        btnOpenDevSettings.setOnClickListener(v -> openDeveloperSettings());
        btnOpenWifiSettings.setOnClickListener(v -> {
            try {
                startActivity(new Intent(Settings.ACTION_WIFI_SETTINGS));
            } catch (Exception ignored) {
            }
        });

        btnResetHistory.setOnClickListener(v -> {
            TelemetryHistoryStore.resetSession();
            updateHistoryCard();
            Toast.makeText(this, I18n.tr("Session History Reset", "Historial de sesión reiniciado"), Toast.LENGTH_SHORT).show();
        });

        swClipNotify.setChecked(prefs.getBoolean(PcClipboardReceiver.PREF_CLIP_NOTIFY, true));
        swClipNotify.setOnCheckedChangeListener((btn, isChecked) -> {
            prefs.edit().putBoolean(PcClipboardReceiver.PREF_CLIP_NOTIFY, isChecked).apply();
            if (isChecked) {
                ensureNotificationPermission(true);
            }
        });

        swClipAutoOpen.setChecked(prefs.getBoolean(PcClipboardReceiver.PREF_CLIP_AUTO_OPEN, false));
        swClipAutoOpen.setOnCheckedChangeListener((btn, isChecked) ->
                prefs.edit().putBoolean(PcClipboardReceiver.PREF_CLIP_AUTO_OPEN, isChecked).apply()
        );

        btnCopyLastClip.setOnClickListener(v -> {
            String lastText = prefs.getString(PcClipboardReceiver.PREF_LAST_CLIP_TEXT, "");
            if (lastText == null || lastText.isEmpty()) {
                Toast.makeText(this, I18n.tr("No text received from the PC yet", "Aún no se ha recibido texto desde la PC"), Toast.LENGTH_SHORT).show();
                return;
            }
            copyToClipboard(I18n.tr("MonitorPhone PC", "MonitorTelefono PC"), lastText, I18n.tr("Text received copied to clipboard", "Texto recibido copiado al portapapeles"));
        });

        btnOpenLastUrl.setOnClickListener(v -> {
            String lastText = prefs.getString(PcClipboardReceiver.PREF_LAST_CLIP_TEXT, "");
            String url = PcClipboardReceiver.normalizeUrlOrNull(lastText);
            if (url == null) {
                Toast.makeText(this, I18n.tr("The last received text is not a web link", "El último texto recibido no es un enlace web"), Toast.LENGTH_SHORT).show();
                return;
            }
            if (!PcClipboardReceiver.openUrlSafe(this, url)) {
                Toast.makeText(this, I18n.tr("Could not open the browser", "No se pudo abrir el navegador"), Toast.LENGTH_SHORT).show();
            }
        });
    }

    private void showLanguageDialog() {
        AppDialogs.showLanguageDialog(this, themeMode);
    }

    private void showThemeDialog() {
        AppDialogs.showThemeDialog(this, themeMode, selected -> {
            themeMode = selected;
            prefs.edit().putInt(PREF_THEME, themeMode).apply();
            applyTheme();
            refreshTransferUi();
        });
    }

    private void setBatteryLimit(int pct) {
        batLimitPct = pct;
        lastBatLimitAlertMs = 0L;
        prefs.edit().putInt(PREF_BAT_LIMIT_PCT, pct).apply();
        if (pct > 0) {
            ensureNotificationPermission(true);
            Toast.makeText(this, I18n.tr("Charge alarm set to ", "Alarma de carga fijada al ") + pct + "%", Toast.LENGTH_SHORT).show();
        } else {
            Toast.makeText(this, I18n.tr("Battery and Temperature Alerts Disabled", "Alarma de límite de carga desactivada"), Toast.LENGTH_SHORT).show();
        }
        styleLimitButtons();
    }

    private void selectTab(int idx) {
        activeTab = idx;
        tabPanelContainer.setVisibility(idx == 0 ? View.VISIBLE : View.GONE);
        tabTransferContainer.setVisibility(idx == 1 ? View.VISIBLE : View.GONE);
        tabHardwareContainer.setVisibility(idx == 2 ? View.VISIBLE : View.GONE);
        tabToolsContainer.setVisibility(idx == 3 ? View.VISIBLE : View.GONE);
        styleTabButtons();
        if (idx == 1) {
            CompanionLanServer.getInstance(this).sendDiscoveryBurstNow();
            refreshTransferUi();
        }
        updateMetrics();
    }

    private void applyTheme() {
        ThemeManager.Palette p = ThemeManager.get(themeMode);
        ThemeManager.applySystemBars(this, p);

        rootLayout.setBackgroundColor(p.bg);
        headerContainer.setBackgroundColor(p.headerBg);
        if (headerDivider != null) headerDivider.setBackgroundColor(p.divider);
        if (bottomNavDivider != null) bottomNavDivider.setBackgroundColor(p.divider);
        if (bottomNavContainer != null) bottomNavContainer.setBackgroundColor(p.headerBg);

        cardHero.setBackground(ThemeManager.makeBentoCard(this, p, p.accentGreen, 16));
        cardTransferRadar.setBackground(ThemeManager.makeBentoCard(this, p, p.accentGreen, 16));
        if (tileRam != null) tileRam.setBackground(ThemeManager.makeBentoCard(this, p, p.accentPurple, 14));
        if (tileBattery != null) tileBattery.setBackground(ThemeManager.makeBentoCard(this, p, p.accentGreen, 14));
        if (tileTemp != null) tileTemp.setBackground(ThemeManager.makeBentoCard(this, p, p.accentAmber, 14));
        if (tileStorage != null) tileStorage.setBackground(ThemeManager.makeBentoCard(this, p, p.accentTeal, 14));
        if (cardHistory != null) cardHistory.setBackground(ThemeManager.makeBentoCard(this, p, p.accentRed, 14));
        if (cardCare != null) cardCare.setBackground(ThemeManager.makeBentoCard(this, p, p.accentBlue, 14));
        if (cardTransferActions != null) cardTransferActions.setBackground(ThemeManager.makeBentoCard(this, p, p.accentBlue, 14));
        if (cardTransferActive != null) cardTransferActive.setBackground(ThemeManager.makeBentoCard(this, p, p.accentTeal, 14));
        if (cardTransferHistory != null) cardTransferHistory.setBackground(ThemeManager.makeBentoCard(this, p, p.accentTeal, 14));
        if (boxTransferWeb != null) boxTransferWeb.setBackground(ThemeManager.makeRounded(this, p.inputBg, p.border, 10));
        if (tvTransferPinBadge != null) {
            tvTransferPinBadge.setBackground(ThemeManager.makeAccentPill(this, p, p.accentTeal, 999));
            tvTransferPinBadge.setTextColor(p.accentTeal);
        }
        if (tvTransferCountBadge != null) {
            tvTransferCountBadge.setBackground(ThemeManager.makeAccentPill(this, p, p.accentTeal, 999));
            tvTransferCountBadge.setTextColor(p.accentTeal);
        }
        if (tvTransferActiveSpeed != null) {
            tvTransferActiveSpeed.setBackground(ThemeManager.makeAccentPill(this, p, p.accentTeal, 999));
            tvTransferActiveSpeed.setTextColor(p.accentTeal);
        }
        if (kpiHwSoc != null) kpiHwSoc.setBackground(ThemeManager.makeBentoCard(this, p, p.accentBlue, 13));
        if (kpiHwDisplay != null) kpiHwDisplay.setBackground(ThemeManager.makeBentoCard(this, p, p.accentTeal, 13));
        if (kpiHwMemory != null) kpiHwMemory.setBackground(ThemeManager.makeBentoCard(this, p, p.accentPurple, 13));
        if (kpiHwBattery != null) kpiHwBattery.setBackground(ThemeManager.makeBentoCard(this, p, p.accentGreen, 13));
        if (tvKpiSocVal != null) tvKpiSocVal.setTextColor(p.textPrimary);
        if (tvKpiDisplayVal != null) tvKpiDisplayVal.setTextColor(p.textPrimary);
        if (tvKpiMemoryVal != null) tvKpiMemoryVal.setTextColor(p.textPrimary);
        if (tvKpiBatteryVal != null) tvKpiBatteryVal.setTextColor(p.textPrimary);
        if (tvKpiSocSub != null) tvKpiSocSub.setTextColor(p.accentBlue);
        if (tvKpiDisplaySub != null) tvKpiDisplaySub.setTextColor(p.accentTeal);
        if (tvKpiMemorySub != null) tvKpiMemorySub.setTextColor(p.accentPurple);
        if (tvKpiBatterySub != null) tvKpiBatterySub.setTextColor(p.accentGreen);
        if (tvHwCpuAvgPill != null) {
            tvHwCpuAvgPill.setBackground(ThemeManager.makeAccentPill(this, p, p.accentBlue, 999));
            tvHwCpuAvgPill.setTextColor(p.accentBlue);
        }
        if (tvHwSensorCountBadge != null) {
            tvHwSensorCountBadge.setBackground(ThemeManager.makeAccentPill(this, p, p.accentTeal, 999));
            tvHwSensorCountBadge.setTextColor(p.accentTeal);
        }
        if (cardHwCpu != null) cardHwCpu.setBackground(ThemeManager.makeBentoCard(this, p, p.accentBlue, 14));
        if (cardHwDisplay != null) cardHwDisplay.setBackground(ThemeManager.makeBentoCard(this, p, p.accentPurple, 14));
        if (cardHwSensors != null) cardHwSensors.setBackground(ThemeManager.makeBentoCard(this, p, p.accentTeal, 14));
        if (cardNetwork != null) cardNetwork.setBackground(ThemeManager.makeBentoCard(this, p, p.accentAmber, 14));
        if (cardClipboardPc != null) cardClipboardPc.setBackground(ThemeManager.makeBentoCard(this, p, p.accentBlue, 14));
        if (cardActions != null) cardActions.setBackground(ThemeManager.makeBentoCard(this, p, p.accentPurple, 14));

        if (chartRam != null) chartRam.setColors(p.accentPurple, p.chartBg, p.chartGrid);
        if (chartTemp != null) chartTemp.setColors(p.accentRed, p.chartBg, p.chartGrid);
        if (chartWatts != null) chartWatts.setColors(p.accentTeal, p.chartBg, p.chartGrid);
        if (chartNetwork != null) chartNetwork.setColors(p.accentAmber, p.chartBg, p.chartGrid);

        if (tvRam != null) {
            tvRam.setBackground(ThemeManager.makeAccentPill(this, p, p.accentPurple, 999));
            tvRam.setTextColor(p.accentPurple);
        }
        if (tvStorage != null) {
            tvStorage.setBackground(ThemeManager.makeAccentPill(this, p, p.accentTeal, 999));
            tvStorage.setTextColor(p.accentTeal);
        }
        boxIp.setBackground(ThemeManager.makeRounded(this, p.inputBg, p.border, 12));
        boxLastClip.setBackground(ThemeManager.makeRounded(this, p.inputBg, p.border, 12));

        btnHeaderGuide.setBackground(ThemeManager.makeRippleButton(this, p.neutralBtnBg, p.border, 10, !p.isLight));
        btnHeaderGuide.setTextColor(p.neutralBtnFg);

        btnLangToggle.setText(I18n.shortLabel());
        btnLangToggle.setBackground(ThemeManager.makeRippleButton(this, p.neutralBtnBg, p.border, 10, !p.isLight));
        btnLangToggle.setTextColor(p.neutralBtnFg);

        btnThemeToggle.setText(ThemeManager.shortName(themeMode));
        btnThemeToggle.setBackground(ThemeManager.makeRippleButton(this, p.neutralBtnBg, p.border, 10, !p.isLight));
        btnThemeToggle.setTextColor(p.neutralBtnFg);

        for (Button catBtn : new Button[]{
                btnTransferScan, btnTransferManualIp, btnTransferCopyWeb, btnTransferClearHistory
        }) {
            catBtn.setBackground(ThemeManager.makeRippleButton(this, p.neutralBtnBg, p.border, 10, !p.isLight));
            catBtn.setTextColor(p.neutralBtnFg);
        }
        Button[] quickCats = new Button[]{btnCatPhotos, btnCatVideos, btnCatAudio, btnCatApks, btnCatDocs, btnCatAllFiles};
        int[] quickAccents = new int[]{p.accentTeal, p.accentPurple, p.accentGreen, p.accentAmber, p.accentBlue, p.borderHi};
        for (int i = 0; i < quickCats.length; i++) {
            int stroke = ThemeManager.blendColor(p.border, quickAccents[i], p.isLight ? 0.45f : 0.55f);
            quickCats[i].setBackground(ThemeManager.makeRippleButton(this, p.inputBg, stroke, 10, !p.isLight));
            quickCats[i].setTextColor(p.textPrimary);
        }
        tvTransferActiveTitle.setTextColor(p.textPrimary);
        tvTransferWebUrl.setTextColor(p.textMuted);
        tvTransferActiveSub.setTextColor(p.textMuted);

        tvAppTitle.setTextColor(p.textPrimary);
        tvDeviceInfo.setTextColor(p.textMuted);
        tvPcSummary.setTextColor(p.textMuted);
        tvWifiIp.setTextColor(p.accentGreen);
        tvHeroPin.setTextColor(p.accentBlue);

        int[] primaryIds = new int[]{
                R.id.lblBatLimit, R.id.lblAlertsTitle, R.id.lblBgMonitorTitle,
                R.id.tvHistoryStats, R.id.tvHwSocName, R.id.tvHwDisplaySystem,
                R.id.tvHwSensors, R.id.tvLastClipContent, R.id.lblClipNotifyTitle, R.id.lblClipAutoOpenTitle
        };
        for (int id : primaryIds) {
            TextView tv = findViewById(id);
            if (tv != null) tv.setTextColor(p.textPrimary);
        }

        int[] mutedIds = new int[]{
                R.id.lblSecLink, R.id.lblWifiIpTitle, R.id.lblSecTelemetry, R.id.lblSecCare,
                R.id.lblBatLimitSub, R.id.lblAlertsSub, R.id.lblBgMonitorSub,
                R.id.tvBattery, R.id.tvBatteryPower, R.id.tvTempLabel,
                R.id.lblRamTitle, R.id.tvRam, R.id.lblStorageTitle, R.id.tvStorage,
                R.id.lblHistoryTitle, R.id.lblSecRadar, R.id.lblSecTransferActions,
                R.id.lblQuickCats, R.id.lblSecTransferHist,
                R.id.lblHwCpuTitle, R.id.tvHwCpuMeta, R.id.lblHwSysTitle, R.id.lblHwSensorsTitle,
                R.id.lblClipPcTitle, R.id.tvLastClipMeta, R.id.lblNetTitle, R.id.tvWifiDetails,
                R.id.tvPingResult, R.id.lblToolsTitle, R.id.tvRamCleanResult,
                R.id.tvTileTip, R.id.tvFooterVersion
        };
        for (int id : mutedIds) {
            TextView tv = findViewById(id);
            if (tv != null) tv.setTextColor(p.textMuted);
        }

        tvHwCpuCoresLive.setTextColor(p.accentGreen);
        tvNetSpeedLive.setTextColor(p.accentAmber);
        tvHistorySparklines.setTextColor(p.accentGreen);
        tvBatteryPct.setTextColor(p.accentGreen);
        tvRamPct.setTextColor(p.accentPurple);
        tvStoragePct.setTextColor(p.accentTeal);
        if (tvRam != null) tvRam.setTextColor(p.accentPurple);
        if (tvStorage != null) tvStorage.setTextColor(p.accentTeal);

        etPingHost.setBackground(ThemeManager.makeRounded(this, p.inputBg, p.border, 10));
        etPingHost.setTextColor(p.textPrimary);
        etPingHost.setHintTextColor(p.textMuted);

        btnCopyIp.setBackground(ThemeManager.makeRippleButton(this, p.neutralBtnBg, p.border, 9, !p.isLight));
        btnCopyIp.setTextColor(p.neutralBtnFg);

        btnNotifPermission.setBackground(ThemeManager.makeRippleButton(this, p.neutralBtnBg, p.accentAmber, 10, !p.isLight));

        btnQuickFreeRam.setBackground(ThemeManager.makeGradientRippleButton(this, p.accentPurple, p.accentBlue, 9));
        btnQuickFreeRam.setTextColor(Color.WHITE);

        btnCopySpecs.setBackground(ThemeManager.makeGradientRippleButton(this, p.accentBlue, p.accentTeal, 10));
        btnCopySpecs.setTextColor(Color.WHITE);

        btnRunPing.setBackground(ThemeManager.makeRippleButton(this, p.accentAmber, p.accentAmber, 10, true));
        btnRunPing.setTextColor(Color.WHITE);

        btnFullFreeRam.setBackground(ThemeManager.makeGradientRippleButton(this, p.accentPurple, p.accentBlue, 11));
        btnFullFreeRam.setTextColor(Color.WHITE);

        btnOpenDevSettings.setBackground(ThemeManager.makeRippleButton(this, p.accentPurple, p.accentPurple, 11, true));
        btnOpenDevSettings.setTextColor(Color.WHITE);

        for (Button nb : new Button[]{btnOpenDownloads, btnOpenWifiSettings, btnQuickGuide, btnResetHistory, btnCopyLastClip}) {
            nb.setBackground(ThemeManager.makeRippleButton(this, p.neutralBtnBg, p.border, 10, !p.isLight));
            nb.setTextColor(p.neutralBtnFg);
        }

        btnOpenLastUrl.setBackground(ThemeManager.makeRippleButton(this, p.accentBlue, p.accentBlue, 10, true));
        btnOpenLastUrl.setTextColor(Color.WHITE);

        styleTabButtons();
        styleLimitButtons();
        populateStaticSensorsInfo();
        refreshTransferUi();
    }

    private void styleTabButtons() {
        ThemeManager.Palette p = ThemeManager.get(themeMode);
        Button[] tabs = new Button[]{btnTabPanel, btnTabTransfer, btnTabHardware, btnTabTools};
        for (int i = 0; i < tabs.length; i++) {
            boolean sel = (activeTab == i);
            int accent = (i == 1) ? p.accentGreen : p.accentBlue;
            tabs[i].setBackground(ThemeManager.makeRippleButton(
                    this,
                    sel ? p.selectedTileBg : Color.TRANSPARENT,
                    sel ? accent : Color.TRANSPARENT,
                    11,
                    sel || !p.isLight
            ));
            tabs[i].setTextColor(sel ? accent : p.textMuted);
        }
    }

    private void styleLimitButtons() {
        ThemeManager.Palette p = ThemeManager.get(themeMode);
        int[] vals = new int[]{0, 80, 90, 100};
        Button[] btns = new Button[]{btnLimOff, btnLim80, btnLim90, btnLim100};
        for (int i = 0; i < btns.length; i++) {
            boolean sel = (batLimitPct == vals[i]);
            btns[i].setBackground(ThemeManager.makeRippleButton(
                    this,
                    sel ? p.accentGreen : p.neutralBtnBg,
                    sel ? p.accentGreen : p.border,
                    9,
                    sel || !p.isLight
            ));
            btns[i].setTextColor(sel ? Color.WHITE : p.neutralBtnFg);
        }
    }

    private GradientDrawable makeRounded(int fillColor, int strokeColor, int radiusDp) {
        float density = getResources().getDisplayMetrics().density;
        GradientDrawable gd = new GradientDrawable();
        gd.setShape(GradientDrawable.RECTANGLE);
        gd.setCornerRadius(radiusDp * density);
        gd.setColor(fillColor);
        gd.setStroke(Math.max(1, Math.round(1.0f * density)), strokeColor);
        return gd;
    }

    @Override
    protected void onResume() {
        super.onResume();
        refreshNotificationPermissionButton();
        bgServiceEnabled = prefs.getBoolean(PREF_BG_SERVICE, false);
        suppressBgSwitchCallback = true;
        swBgService.setChecked(bgServiceEnabled);
        suppressBgSwitchCallback = false;
        refreshClipboardCard();
        handler.removeCallbacks(refreshTask);
        handler.post(refreshTask);
    }

    @Override
    protected void onPause() {
        super.onPause();
        handler.removeCallbacks(refreshTask);
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        handler.removeCallbacks(refreshTask);
        handler.removeCallbacks(disconnectWatchdog);
        try {
            unregisterReceiver(appReceiver);
        } catch (Exception ignored) {
        }
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode == REQ_POST_NOTIFICATIONS) {
            refreshNotificationPermissionButton();
            if (grantResults.length > 0 && grantResults[0] == PackageManager.PERMISSION_GRANTED) {
                Toast.makeText(this, "Notificaciones activadas correctamente", Toast.LENGTH_SHORT).show();
                if (bgServiceEnabled) {
                    startMonitorServiceSafe();
                }
            }
        }
    }

    private void startMonitorServiceSafe() {
        try {
            Intent svc = new Intent(this, MonitorForegroundService.class);
            if (Build.VERSION.SDK_INT >= 26) {
                startForegroundService(svc);
            } else {
                startService(svc);
            }
        } catch (Exception ignored) {
        }
    }

    private void scheduleDisconnectWatchdog() {
        handler.removeCallbacks(disconnectWatchdog);
        handler.postDelayed(disconnectWatchdog, 3000L);
    }

    private void createNotificationChannels() {
        NotificationManager nm = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm == null) {
            return;
        }
        NotificationChannel chPc = new NotificationChannel(
                CHANNEL_PC_ALERTS,
                I18n.tr("PC Connection", "Conexión con la PC"),
                NotificationManager.IMPORTANCE_HIGH
        );
        chPc.setDescription("Notifica cuando MonitorTelefono se conecta o desconecta.");
        nm.createNotificationChannel(chPc);

        NotificationChannel chBat = new NotificationChannel(
                CHANNEL_BAT_ALERTS,
                I18n.tr("Battery and Temperature Alerts", "Alertas de batería y temperatura"),
                NotificationManager.IMPORTANCE_HIGH
        );
        chBat.setDescription(I18n.tr("Alert when battery reaches the chosen limit or temperature increases.", "Avisa cuando la batería alcanza el límite elegido o sube la temperatura."));
        nm.createNotificationChannel(chBat);
        PcClipboardReceiver.ensureChannel(this);
    }

    private boolean hasNotificationPermission() {
        if (Build.VERSION.SDK_INT < 33) {
            return true;
        }
        return checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED;
    }

    private void ensureNotificationPermission(boolean forceRequest) {
        if (Build.VERSION.SDK_INT >= 33 && !hasNotificationPermission()) {
            if (forceRequest || shouldShowRequestPermissionRationale(Manifest.permission.POST_NOTIFICATIONS)
                    || !prefs.getBoolean("asked_notif_once", false)) {
                prefs.edit().putBoolean("asked_notif_once", true).apply();
                requestPermissions(new String[]{Manifest.permission.POST_NOTIFICATIONS}, REQ_POST_NOTIFICATIONS);
            }
        }
    }

    private void refreshNotificationPermissionButton() {
        boolean show = (alertsEnabled || bgServiceEnabled) && !hasNotificationPermission();
        btnNotifPermission.setVisibility(show ? View.VISIBLE : View.GONE);
    }

    private void sendPcConnectionNotification(boolean connected) {
        if (!alertsEnabled || !hasNotificationPermission()) {
            return;
        }
        String pcLabel = lastPcName.isEmpty() ? "PC" : lastPcName;
        String viaLabel = lastPcTransport.isEmpty() ? "ADB" : lastPcTransport;
        String title = connected ? I18n.tr("PC connected", "PC conectada") : I18n.tr("PC disconnected", "PC desconectada");
        String body = connected
                ? String.format(Locale.getDefault(), I18n.tr("Connected to %s (%s)", "Conectado a %s (%s)"), pcLabel, viaLabel)
                : String.format(Locale.getDefault(), I18n.tr("Lost connection with %s", "Se perdió la conexión con %s"), pcLabel);
        postHighNotification(NOTIF_ID_PC_STATUS, CHANNEL_PC_ALERTS, title, body, connected ? "#2EE59D" : "#FF5C7C");
    }

    private void postHighNotification(int id, String channelId, String title, String body, String colorHex) {
        if (!alertsEnabled || !hasNotificationPermission()) {
            return;
        }
        NotificationManager nm = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm == null) {
            return;
        }
        Intent openIntent = new Intent(this, MainActivity.class);
        openIntent.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        PendingIntent pi = PendingIntent.getActivity(
                this,
                id,
                openIntent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
        );
        Notification n = new Notification.Builder(this, channelId)
                .setSmallIcon(R.drawable.ic_stat_monitor)
                .setContentTitle(title)
                .setContentText(body)
                .setColor(Color.parseColor(colorHex))
                .setContentIntent(pi)
                .setAutoCancel(true)
                .setWhen(System.currentTimeMillis())
                .setShowWhen(true)
                .build();
        nm.notify(id, n);
    }

    private void updatePcStatusText(boolean usbPlugged) {
        long now = System.currentTimeMillis();
        long ageMs = lastPcHeartbeatMs > 0 ? (now - lastPcHeartbeatMs) : -1L;
        boolean adbActive = lastPcHeartbeatMs > 0 && ageMs <= HEARTBEAT_TIMEOUT_MS;
        boolean lanActive = TransferStore.isPcConnected();
        boolean active = adbActive || lanActive;

        if (pcConnected && !active) {
            pcConnected = false;
            if (!bgServiceEnabled) {
                sendPcConnectionNotification(false);
            }
        }

        if (lanActive) {
            tvPcStatus.setText(String.format(
                    Locale.getDefault(),
                    I18n.tr("● Connected (%s · Wi-Fi Direct)", "● Conectado (%s · Wi-Fi Directo)"),
                    TransferStore.getPairedPcName()
            ));
            tvPcStatus.setTextColor(Color.parseColor(themeMode == 2 ? "#047857" : "#00E5A0"));
            tvPcStatus.setBackgroundResource(R.drawable.bg_pill_connected);
            tvPcSummary.setText(I18n.tr("Active direct link without Developer Options · Ready to transfer files", "Enlace directo activo sin Opciones de Desarrollador · Listo para transferir archivos"));
        } else if (adbActive) {
            tvPcStatus.setText(String.format(
                    Locale.getDefault(),
                    I18n.tr("● Connected (%s · %s)", "● Conectado (%s · %s)"),
                    lastPcName,
                    lastPcTransport
            ));
            tvPcStatus.setTextColor(Color.parseColor(themeMode == 2 ? "#047857" : "#2EE59D"));
            tvPcStatus.setBackgroundResource(R.drawable.bg_pill_connected);
            long ageSecs = ageMs >= 0 ? (ageMs / 1000L) : 0L;
            tvPcSummary.setText(String.format(
                    Locale.getDefault(),
                    I18n.tr("Active link with %s via %s (%ds ago)", "Enlace activo con %s vía %s (hace %ds)"),
                    lastPcName,
                    lastPcTransport,
                    ageSecs
            ));
        } else if (usbPlugged) {
            tvPcStatus.setText(I18n.tr("● USB connected · Use Wi-Fi Direct", "● USB conectado · O usa Wi-Fi Directo"));
            tvPcStatus.setTextColor(Color.parseColor(themeMode == 2 ? "#B45309" : "#FFB84D"));
            tvPcStatus.setBackgroundResource(R.drawable.bg_pill_waiting);
            tvPcSummary.setText(I18n.tr("Open MonitorTelefono on your PC (no need for Developer Options for Wi-Fi Direct).", "Abre MonitorTelefono en tu PC (no necesitas Opciones de desarrollador para Wi-Fi Directo)."));
        } else {
            tvPcStatus.setText(I18n.tr("● Ready to connect (PIN ", "● Listo para conectar (PIN ") + TransferStore.getOrCreatePin(this) + ")");
            tvPcStatus.setTextColor(Color.parseColor(themeMode == 2 ? "#0284C7" : "#38BDF8"));
            tvPcStatus.setBackgroundResource(R.drawable.bg_pill_waiting);
            tvPcSummary.setText(I18n.tr("Open MonitorTelefono on your PC in the same Wi-Fi and connect in one tap from Transfer.", "Abre MonitorTelefono en tu PC en el mismo Wi-Fi y conecta en 1 toque desde Transferir."));
        }
    }

    private void updateMetrics() {
        currentIp = MonitorForegroundService.getWifiIpv4();
        tvWifiIp.setText(currentIp.isEmpty() ? I18n.tr("No Wi-Fi", "Sin Wi-Fi") : currentIp);
        if (tvHeroPin != null) {
            tvHeroPin.setText("PIN " + TransferStore.getOrCreatePin(this));
        }
        if (activeTab == 1) {
            refreshTransferUi();
        }

        int adbEnabled = Settings.Global.getInt(getContentResolver(), Settings.Global.ADB_ENABLED, 0);
        tvAdbStatus.setText("USB ADB: " + (adbEnabled == 1 ? I18n.tr("Active", "Activo") : I18n.tr("Inactive", "Inactivo")));
        tvAdbStatus.setTextColor(Color.parseColor(adbEnabled == 1
                ? (themeMode == 2 ? "#047857" : "#2EE59D")
                : (themeMode == 2 ? "#475569" : "#A7B5DC")));

        // 1. Battery + Charging Watts / mA / mAh via Rust JNI
        boolean usbPlugged = false;
        int pct = 0;
        float tempC = 0.0f;
        float voltageV = 0.0f;
        String batHealthStr = I18n.tr("Good", "Buena");
        String batTech = "Li-poly";
        String realCapStr = "-- mAh";
        String wattsStr = "0.0 W";
        String maStr = "-- mA";
        String storedMahStr = "-- mAh";

        Intent batIntent = registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        if (batIntent != null) {
            int plugged = batIntent.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0);
            usbPlugged = (plugged == BatteryManager.BATTERY_PLUGGED_USB);
            int level = batIntent.getIntExtra(BatteryManager.EXTRA_LEVEL, -1);
            int scale = batIntent.getIntExtra(BatteryManager.EXTRA_SCALE, 100);
            pct = (level >= 0 && scale > 0) ? (level * 100) / scale : 0;
            tempC = batIntent.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0) / 10.0f;
            int voltageMv = batIntent.getIntExtra(BatteryManager.EXTRA_VOLTAGE, 0);
            voltageV = voltageMv > 100000 ? voltageMv / 1000000.0f : voltageMv / 1000.0f;
            int status = batIntent.getIntExtra(BatteryManager.EXTRA_STATUS, -1);
            boolean isCharging = (status == BatteryManager.BATTERY_STATUS_CHARGING
                    || status == BatteryManager.BATTERY_STATUS_FULL && plugged != 0);
            String statusStr = (status == BatteryManager.BATTERY_STATUS_CHARGING) ? I18n.tr("Charging", "Cargando")
                    : (status == BatteryManager.BATTERY_STATUS_FULL) ? I18n.tr("Full", "Completa") : I18n.tr("In use", "En uso");
            String techExtra = batIntent.getStringExtra(BatteryManager.EXTRA_TECHNOLOGY);
            if (techExtra != null && !techExtra.isEmpty()) {
                batTech = techExtra;
            }
            int healthCode = batIntent.getIntExtra(BatteryManager.EXTRA_HEALTH, BatteryManager.BATTERY_HEALTH_GOOD);
            batHealthStr = (healthCode == BatteryManager.BATTERY_HEALTH_OVERHEAT) ? I18n.tr("Overheated", "Sobrecalentada")
                    : (healthCode == BatteryManager.BATTERY_HEALTH_DEAD) ? I18n.tr("Degraded", "Degradada") : I18n.tr("Good", "Buena");

            long currentRaw = 0L;
            long counterUah = 0L;
            BatteryManager bm = (BatteryManager) getSystemService(Context.BATTERY_SERVICE);
            if (bm != null) {
                currentRaw = bm.getLongProperty(BatteryManager.BATTERY_PROPERTY_CURRENT_NOW);
                counterUah = bm.getLongProperty(BatteryManager.BATTERY_PROPERTY_CHARGE_COUNTER);
            }

            String[] pSummary = NativeCore.safeComputeBatteryPowerSummary(
                    currentRaw,
                    voltageMv,
                    isCharging,
                    counterUah,
                    pct,
                    cachedDesignMah
            ).split("\\|", -1);
            if (pSummary.length >= 4) {
                wattsStr = pSummary[0];
                maStr = pSummary[1];
                storedMahStr = pSummary[2];
                realCapStr = pSummary[3];
            }
            TelemetryHistoryStore.recordSample(pct, tempC, wattsStr, isCharging);

            tvBattery.setText(String.format(Locale.getDefault(), "%s · %s", I18n.tr("Battery", "Batería"), statusStr));
            tvBatteryPct.setText(String.format(Locale.getDefault(), "%d%%", pct));
            tvBatteryPower.setText(String.format(Locale.getDefault(), "%s · %.2f V", wattsStr, voltageV));
            pbBattery.setProgress(pct);

            tvTempValue.setText(String.format(Locale.getDefault(), "%.1f °C", tempC));
            int tempBar = Math.min(100, Math.max(0, Math.round(((tempC - 20.0f) / 35.0f) * 100.0f)));
            pbTemp.setProgress(tempBar);

            int thermalState = NativeCore.safeEvaluateThermalState(tempC);
            ThemeManager.Palette pal = ThemeManager.get(themeMode);
            if (thermalState >= 2) {
                tvThermalBadge.setText(I18n.tr("High", "Alta"));
                tvThermalBadge.setTextColor(pal.accentRed);
                tvTempValue.setTextColor(pal.accentRed);
            } else if (thermalState == 1) {
                tvThermalBadge.setText(I18n.tr("Warm", "Tibia"));
                tvThermalBadge.setTextColor(pal.accentAmber);
                tvTempValue.setTextColor(pal.accentAmber);
            } else {
                tvThermalBadge.setText(I18n.tr("Normal", "Normal"));
                tvThermalBadge.setTextColor(pal.accentGreen);
                tvTempValue.setTextColor(pal.accentGreen);
            }

            if (!bgServiceEnabled) {
                long now = System.currentTimeMillis();
                if (isCharging && batLimitPct > 0 && pct >= batLimitPct && (now - lastBatLimitAlertMs) > 600_000L) {
                    lastBatLimitAlertMs = now;
                    postHighNotification(
                            NOTIF_ID_BAT_LIMIT,
                            CHANNEL_BAT_ALERTS,
                            I18n.tr("Battery limit reached (", "Límite de carga alcanzado (") + pct + "%)",
                            I18n.tr("Battery reached the configured limit (", "La batería llegó al límite configurado (") + batLimitPct + "%).",
                            "#2EE59D"
                    );
                }
                if (tempC >= 42.0f && (now - lastTempAlertMs) > 600_000L) {
                    lastTempAlertMs = now;
                    postHighNotification(
                            NOTIF_ID_BAT_LIMIT + 1,
                            CHANNEL_BAT_ALERTS,
                            I18n.tr("Thermal Alert (", "Alerta térmica (") + String.format(Locale.getDefault(), "%.1f °C", tempC) + ")",
                            I18n.tr("Temperature exceeded 42 °C. Avoid using the device while charging.", "La temperatura superó 42 °C. Evita exigir el equipo mientras carga."),
                            "#FFB84D"
                    );
                }
            }
        }
        lastUsbPlugged = usbPlugged;
        updatePcStatusText(usbPlugged);

        // 2. RAM
        long totalMb = 0L;
        long availMb = 0L;
        int ramUsedPct = 0;
        ActivityManager am = (ActivityManager) getSystemService(Context.ACTIVITY_SERVICE);
        if (am != null) {
            ActivityManager.MemoryInfo mi = new ActivityManager.MemoryInfo();
            am.getMemoryInfo(mi);
            totalMb = mi.totalMem / (1024L * 1024L);
            availMb = mi.availMem / (1024L * 1024L);
            ramUsedPct = totalMb > 0 ? (int) (((totalMb - availMb) * 100L) / totalMb) : 0;
            double usedGb = Math.max(0L, totalMb - availMb) / 1024.0;
            double totalRamGb = totalMb / 1024.0;
            tvRam.setText(String.format(Locale.getDefault(), "%.1f / %.1f GB", usedGb, totalRamGb));
            tvRamPct.setText(String.format(Locale.getDefault(), "%d%%", ramUsedPct));
            pbRam.setProgress(ramUsedPct);
            if (chartRam != null) {
                chartRam.pushSample(ramUsedPct);
            }
        }

        // 3. Storage
        StatFs stat = new StatFs(Environment.getDataDirectory().getPath());
        long totalBytes = stat.getTotalBytes();
        long availBytes = stat.getAvailableBytes();
        double totalGb = totalBytes / (1024.0 * 1024.0 * 1024.0);
        double availGb = availBytes / (1024.0 * 1024.0 * 1024.0);
        int stoUsedPct = totalBytes > 0 ? (int) (((totalBytes - availBytes) * 100L) / totalBytes) : 0;
        tvStorage.setText(String.format(Locale.getDefault(), I18n.tr("Free: %.1f GB", "Libre: %.1f GB"), availGb));
        tvStoragePct.setText(String.format(Locale.getDefault(), "%d%%", stoUsedPct));
        pbStorage.setProgress(stoUsedPct);

        // 3b. Studio Health Score Ring (mirrors PC sidebar score badge)
        if (healthScoreRing != null) {
            int score = 100;
            if (tempC >= 43.0f) score -= 24;
            else if (tempC >= 39.0f) score -= 12;
            else if (tempC >= 36.0f) score -= 4;
            if (ramUsedPct >= 90) score -= 22;
            else if (ramUsedPct >= 80) score -= 12;
            else if (ramUsedPct >= 70) score -= 5;
            if (stoUsedPct >= 92) score -= 16;
            else if (stoUsedPct >= 82) score -= 8;
            if (pct <= 15) score -= 14;
            else if (pct <= 25) score -= 6;
            score = Math.max(15, Math.min(100, score));

            ThemeManager.Palette hp = ThemeManager.get(themeMode);
            int ringCol = score >= 75 ? hp.accentGreen : (score >= 50 ? hp.accentAmber : hp.accentRed);
            int fillCol = hp.isLight
                    ? ThemeManager.blendColor(Color.WHITE, ringCol, 0.14f)
                    : ThemeManager.blendColor(hp.cardBg, ringCol, 0.18f);
            healthScoreRing.setColors(ringCol, hp.border, fillCol, ringCol);
            healthScoreRing.setScore(score);
        }

        // 4. Live Network Speed (only when on Tools tab)
        if (activeTab == 3) {
            updateNetworkMetrics();
        }

        // 5. Live Hardware & CPU Tab via Rust JNI (only when on Device tab or first load)
        if (activeTab == 2 || lastFullSpecsSummary.isEmpty()) {
            updateHardwareMetrics(realCapStr, batTech, batHealthStr, voltageV, totalMb, totalGb, availGb);
        }

        // 6. Session Charge/Thermal History + Home Screen Widget Sync
        updateHistoryCard();
        MonitorAppWidget.updateAllWidgets(this);
    }

    private void updateHistoryCard() {
        TelemetryHistoryStore.Snapshot snap = TelemetryHistoryStore.getSnapshot();
        if (snap.totalSamples == 0) {
            tvHistoryStats.setText(I18n.tr("Recording thermal and charge samples in memory...", "Registrando muestras térmicas y de carga en memoria..."));
            tvHistorySparklines.setText("🌡 --\n⚡ --");
            return;
        }
        String chargeInfo;
        if (snap.chargingSamples > 0) {
            String rateSuffix = snap.chargePctPerHour >= 0.5f
                    ? String.format(Locale.getDefault(), " · +%.1f %%/h", snap.chargePctPerHour)
                    : "";
            chargeInfo = String.format(
                    Locale.getDefault(),
                    I18n.tr("⚡ Average charge: %.1f W · Peak: %.1f W%s", "⚡ Carga media: %.1f W · Pico: %.1f W%s"),
                    snap.avgChargeWatts,
                    snap.peakChargeWatts,
                    rateSuffix
            );
        } else {
            chargeInfo = I18n.tr("⚡ Charge in session: no active charge samples", "⚡ Carga en sesión: sin muestras de carga activa");
        }
        String summary = String.format(
                Locale.getDefault(),
                I18n.tr("Session: %s (%d samples · circular buffer %d)\n🌡 Thermal: min %.1f °C · avg %.1f °C · peak %.1f °C (%s)\n%s", "Sesión: %s (%d muestras · buffer circular %d)\n🌡 Térmico: mín %.1f °C · media %.1f °C · pico %.1f °C (%s)\n%s"),
                snap.formatDuration(),
                snap.totalSamples,
                TelemetryHistoryStore.CAPACITY,
                snap.minTempC,
                snap.avgTempC,
                snap.maxTempC,
                snap.peakTempTime,
                chargeInfo
        );
        tvHistoryStats.setText(summary);
        if (chartTemp != null) {
            chartTemp.setSamples(snap.recentTemps, snap.recentTemps.length);
        }
        if (chartWatts != null) {
            chartWatts.setSamples(snap.recentWatts, snap.recentWatts.length);
        }
        tvHistorySparklines.setText(String.format(
                Locale.getDefault(),
                "🌡 Curva °C : %s\n⚡ Curva W  : %s",
                snap.tempSparkline,
                snap.wattsSparkline
        ));
    }

    private void refreshClipboardCard() {
        String lastText = prefs.getString(PcClipboardReceiver.PREF_LAST_CLIP_TEXT, "");
        long lastTs = prefs.getLong(PcClipboardReceiver.PREF_LAST_CLIP_TIME, 0L);
        boolean isUrl = prefs.getBoolean(PcClipboardReceiver.PREF_LAST_CLIP_URL, false);

        if (lastText == null || lastText.isEmpty() || lastTs <= 0L) {
            tvLastClipMeta.setText(I18n.tr("No recent sends from MonitorTelefono", "Sin envíos recientes desde MonitorTelefono"));
            tvLastClipContent.setText(I18n.tr("Send text or URLs from the PC via ADB (PC_CLIPBOARD / PC_OPEN_URL) to copy them or open them instantly.", "Envía texto o URLs desde la PC vía ADB (PC_CLIPBOARD / PC_OPEN_URL) para copiarlos o abrirlos al instante."));
            btnOpenLastUrl.setAlpha(0.55f);
            return;
        }
        String timeStr = new SimpleDateFormat("HH:mm:ss", Locale.getDefault()).format(new Date(lastTs));
        tvLastClipMeta.setText(String.format(
                Locale.getDefault(),
                I18n.tr("%s received at %s (copied to clipboard)", "%s recibido a las %s (copiado al portapapeles)"),
                isUrl ? I18n.tr("🌐 Link", "🌐 Enlace") : "📋 Texto",
                timeStr
        ));
        tvLastClipContent.setText(lastText);
        btnOpenLastUrl.setAlpha(isUrl ? 1.0f : 0.55f);
    }

    @SuppressWarnings("deprecation")
    private void updateNetworkMetrics() {
        long nowMs = SystemClock.elapsedRealtime();
        long rx = TrafficStats.getTotalRxBytes();
        long tx = TrafficStats.getTotalTxBytes();
        if (rx >= 0 && tx >= 0) {
            if (prevRxBytes >= 0 && nowMs > prevNetAtMs) {
                double dt = (nowMs - prevNetAtMs) / 1000.0;
                double rxKbs = Math.max(0L, rx - prevRxBytes) / 1024.0 / dt;
                double txKbs = Math.max(0L, tx - prevTxBytes) / 1024.0 / dt;
                tvNetSpeedLive.setText(String.format(
                        Locale.getDefault(),
                        "↓ %s   ·   ↑ %s",
                        formatRate(rxKbs),
                        formatRate(txKbs)
                ));
                if (chartNetwork != null) {
                    chartNetwork.pushSample((float) (rxKbs + txKbs));
                }
            }
            prevRxBytes = rx;
            prevTxBytes = tx;
            prevNetAtMs = nowMs;
        }

        WifiManager wm = (WifiManager) getApplicationContext().getSystemService(Context.WIFI_SERVICE);
        if (wm != null && wm.isWifiEnabled()) {
            WifiInfo wi = wm.getConnectionInfo();
            DhcpInfo dhcp = wm.getDhcpInfo();
            if (dhcp != null && dhcp.gateway != 0) {
                int gw = dhcp.gateway;
                gatewayIp = String.format(
                        Locale.US,
                        "%d.%d.%d.%d",
                        (gw & 0xff),
                        (gw >> 8 & 0xff),
                        (gw >> 16 & 0xff),
                        (gw >> 24 & 0xff)
                );
                if (etPingHost.getText().toString().trim().isEmpty()) {
                    etPingHost.setText(gatewayIp);
                }
            }
            if (wi != null) {
                int rssi = wi.getRssi();
                int linkMbps = wi.getLinkSpeed();
                int freqMhz = wi.getFrequency();
                String band = freqMhz >= 4900 ? "5 GHz" : (freqMhz >= 2400 ? "2.4 GHz" : "--");
                String sigLabel = rssi >= -60 ? "Excelente" : (rssi >= -72 ? I18n.tr("Good", "Buena") : I18n.tr("Weak", "Débil"));
                tvWifiDetails.setText(String.format(
                        Locale.getDefault(),
                        I18n.tr("Signal: %d dBm (%s) · Link: %d Mbps (%s)\nMobile IP: %s · Router: %s", "Señal: %d dBm (%s) · Enlace: %d Mbps (%s)\nIP Móvil: %s · Router: %s"),
                        rssi,
                        sigLabel,
                        Math.max(0, linkMbps),
                        band,
                        currentIp.isEmpty() ? "--" : currentIp,
                        gatewayIp.isEmpty() ? "--" : gatewayIp
                ));
                return;
            }
        }
        tvWifiDetails.setText(I18n.tr("Wi-Fi disconnected · Connect to the same network as your PC to use ADB over Wi-Fi.", "Wi-Fi desconectado · Conéctate a la misma red que tu PC para usar ADB inalámbrico."));
    }

    private String formatRate(double kbs) {
        if (kbs >= 1024.0) {
            return String.format(Locale.getDefault(), "%.2f MB/s", kbs / 1024.0);
        }
        return String.format(Locale.getDefault(), "%.1f KB/s", kbs);
    }

    @SuppressWarnings("deprecation")
    private void updateHardwareMetrics(
            String realCapStr,
            String batTech,
            String batHealth,
            float voltageV,
            long ramTotalMb,
            double stoTotalGb,
            double stoAvailGb
    ) {
        String socName = resolveSocName();
        String[] cpuSnap = NativeCore.safeReadCpuSnapshot().split("\\|", -1);
        String avgGhz = cpuSnap.length > 0 ? cpuSnap[0] : "-- GHz";
        String maxGhz = cpuSnap.length > 1 ? cpuSnap[1] : "-- GHz";
        String cores = cpuSnap.length > 2 ? cpuSnap[2] : String.valueOf(Runtime.getRuntime().availableProcessors());
        String gov = cpuSnap.length > 3 ? cpuSnap[3] : "schedutil";
        String clusters = cpuSnap.length > 4 ? cpuSnap[4] : "--";
        String perCore = cpuSnap.length > 5 ? cpuSnap[5] : "--";

        String abis = String.join(", ", Build.SUPPORTED_ABIS);
        ThemeManager.Palette hp = ThemeManager.get(themeMode);
        tvHwSocName.setText(socName);
        if (tvHwCpuAvgPill != null) {
            tvHwCpuAvgPill.setText(avgGhz);
        }
        tvHwCpuMeta.setText(String.format(
                Locale.getDefault(),
                I18n.tr("%s cores · Max %s · %s\nClusters: %s · ABIs: %s", "%s núcleos · Máx %s · %s\nClústeres: %s · ABIs: %s"),
                cores,
                maxGhz,
                gov,
                clusters,
                abis
        ));
        tvHwCpuCoresLive.setText(perCore);
        renderCpuCoreGrid(perCore, hp);

        DisplayMetrics dm = new DisplayMetrics();
        float curHz = 60.0f;
        float maxHz = 60.0f;
        Display display = getWindowManager().getDefaultDisplay();
        if (display != null) {
            display.getRealMetrics(dm);
            curHz = display.getRefreshRate();
            maxHz = curHz;
            Display.Mode[] modes = display.getSupportedModes();
            if (modes != null) {
                for (Display.Mode m : modes) {
                    if (m.getRefreshRate() > maxHz) {
                        maxHz = m.getRefreshRate();
                    }
                }
            }
        } else {
            dm = getResources().getDisplayMetrics();
        }

        double wi = dm.xdpi > 50 ? (dm.widthPixels / dm.xdpi) : 0;
        double hi = dm.ydpi > 50 ? (dm.heightPixels / dm.ydpi) : 0;
        double diag = Math.sqrt(wi * wi + hi * hi);
        String inchesStr = (diag >= 3.0 && diag <= 15.0)
                ? String.format(Locale.getDefault(), "~%.2f\"", diag)
                : "--";
        String hzStr = (Math.round(maxHz) > Math.round(curHz))
                ? String.format(Locale.getDefault(), "%.0f Hz (soporta %.0f Hz)", curHz, maxHz)
                : String.format(Locale.getDefault(), "%.0f Hz", curHz);

        String[] kernUp = NativeCore.safeReadKernelAndUptime().split("\\|", -1);
        String kernelVer = kernUp.length > 0 ? kernUp[0] : "--";
        String uptimeStr = kernUp.length > 1 ? kernUp[1] : "--";

        String dispSysText = String.format(
                Locale.getDefault(),
                I18n.tr("• Device: %s %s (%s)\n", "• Dispositivo: %s %s (%s)\n")
                        + I18n.tr("• Screen: %d × %d px · %s · %d dpi · %s\n", "• Pantalla: %d × %d px · %s · %d dpi · %s\n")
                        + I18n.tr("• Physical battery: %s · %s · Health: %s (%.2f V)\n", "• Batería física: %s · %s · Salud: %s (%.2f V)\n")
                        + I18n.tr("• Memory / Disk: %d MB RAM · %.1f GB free of %.1f GB\n", "• Memoria / Disco: %d MB RAM · %.1f GB libres de %.1f GB\n")
                        + I18n.tr("• System: Android %s (SDK %d) · Patch %s\n", "• Sistema: Android %s (SDK %d) · Parche %s\n")
                        + I18n.tr("• Build: %s\n", "• Compilación: %s\n")
                        + I18n.tr("• Kernel: %s · Active: %s", "• Kernel: %s · Activo: %s"),
                Build.MANUFACTURER,
                Build.MODEL,
                Build.DEVICE,
                dm.widthPixels,
                dm.heightPixels,
                inchesStr,
                dm.densityDpi,
                hzStr,
                realCapStr,
                batTech,
                batHealth,
                voltageV,
                ramTotalMb,
                stoAvailGb,
                stoTotalGb,
                Build.VERSION.RELEASE,
                Build.VERSION.SDK_INT,
                Build.VERSION.SECURITY_PATCH,
                Build.DISPLAY,
                kernelVer,
                uptimeStr
        );
        tvHwDisplaySystem.setText(dispSysText);

        // Update Top 2x2 PC-Style Device KPI Grid
        if (tvKpiSocVal != null) {
            tvKpiSocVal.setText(socName.replace("MediaTek ", "").replace("Qualcomm ", ""));
            tvKpiSocSub.setText(cores + I18n.tr(" cores · ", " núcleos · ") + avgGhz);
        }
        if (tvKpiDisplayVal != null) {
            tvKpiDisplayVal.setText(dm.widthPixels + " × " + dm.heightPixels);
            tvKpiDisplaySub.setText(inchesStr + " · " + Math.round(curHz) + " Hz");
        }
        if (tvKpiMemoryVal != null) {
            tvKpiMemoryVal.setText(String.format(Locale.getDefault(), "%.1f GB RAM", ramTotalMb / 1024.0));
            tvKpiMemorySub.setText(String.format(Locale.getDefault(), I18n.tr("%.1f GB free", "%.1f GB libres"), stoAvailGb));
        }
        if (tvKpiBatteryVal != null) {
            tvKpiBatteryVal.setText(realCapStr);
            tvKpiBatterySub.setText(batHealth + " · " + String.format(Locale.getDefault(), "%.2f V", voltageV));
        }

        // Render PC-Style 2-Column Spec Table
        renderDeviceSpecsTable(
                hp,
                new String[][]{
                        {I18n.tr("Model", "Modelo"), Build.MANUFACTURER + " " + Build.MODEL + " (" + Build.DEVICE + ")"},
                        {I18n.tr("Display", "Pantalla"), String.format(Locale.getDefault(), "%d × %d px · %s · %d dpi · %s", dm.widthPixels, dm.heightPixels, inchesStr, dm.densityDpi, hzStr)},
                        {I18n.tr("Battery", "Batería"), String.format(Locale.getDefault(), "%s · %s · %s (%.2f V)", realCapStr, batTech, batHealth, voltageV)},
                        {I18n.tr("RAM / Storage", "RAM / Disco"), String.format(Locale.getDefault(), "%d MB RAM · %.1f / %.1f GB %s", ramTotalMb, stoAvailGb, stoTotalGb, I18n.tr("free", "libres"))},
                        {I18n.tr("OS & Patch", "Sistema"), String.format(Locale.getDefault(), "Android %s (SDK %d) · %s", Build.VERSION.RELEASE, Build.VERSION.SDK_INT, Build.VERSION.SECURITY_PATCH)},
                        {I18n.tr("Build", "Compilación"), Build.DISPLAY},
                        {I18n.tr("Kernel / Uptime", "Kernel / Activo"), kernelVer + " · " + uptimeStr}
                }
        );

        lastFullSpecsSummary = "=== Phone Task Manager Companion Beta 0.6.0 ===\n"
                + "Procesador: " + socName + " (" + clusters + ")\n"
                + dispSysText + "\n"
                + tvHwSensors.getText().toString();
    }

    private void renderCpuCoreGrid(String perCoreText, ThemeManager.Palette p) {
        if (hwCpuCoresGrid == null) return;
        hwCpuCoresGrid.removeAllViews();
        if (perCoreText == null || perCoreText.trim().isEmpty() || "--".equals(perCoreText.trim())) {
            return;
        }
        String[] parts = perCoreText.split("·");
        List<String[]> items = new ArrayList<>();
        for (String raw : parts) {
            String t = raw.trim();
            if (t.isEmpty()) continue;
            int colon = t.indexOf(':');
            if (colon > 0) {
                items.add(new String[]{t.substring(0, colon).trim(), t.substring(colon + 1).trim()});
            } else {
                items.add(new String[]{"CPU", t});
            }
        }
        if (items.isEmpty()) return;

        float d = getResources().getDisplayMetrics().density;
        int cols = 4;
        for (int i = 0; i < items.size(); i += cols) {
            LinearLayout row = new LinearLayout(this);
            row.setOrientation(LinearLayout.HORIZONTAL);
            LinearLayout.LayoutParams rlp = new LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
            if (i > 0) rlp.topMargin = (int) (6 * d);
            row.setLayoutParams(rlp);

            for (int c = 0; c < cols; c++) {
                int idx = i + c;
                LinearLayout tile = new LinearLayout(this);
                tile.setOrientation(LinearLayout.VERTICAL);
                tile.setGravity(Gravity.CENTER);
                LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
                if (c > 0) tlp.leftMargin = (int) (5 * d);
                tile.setLayoutParams(tlp);

                if (idx < items.size()) {
                    tile.setPadding((int) (4 * d), (int) (6 * d), (int) (4 * d), (int) (6 * d));
                    int coreStroke = ThemeManager.blendColor(p.border, p.accentBlue, p.isLight ? 0.35f : 0.45f);
                    tile.setBackground(ThemeManager.makeRounded(this, p.inputBg, coreStroke, 9));

                    TextView tvId = new TextView(this);
                    tvId.setText(items.get(idx)[0]);
                    tvId.setTextColor(p.textMuted);
                    tvId.setTextSize(10f);
                    tvId.setGravity(Gravity.CENTER);
                    tvId.setTypeface(android.graphics.Typeface.SANS_SERIF, android.graphics.Typeface.BOLD);
                    tile.addView(tvId);

                    TextView tvFreq = new TextView(this);
                    tvFreq.setText(items.get(idx)[1].replace(" GHz", "G").replace(" MHz", "M"));
                    tvFreq.setTextColor(p.accentGreen);
                    tvFreq.setTextSize(11.5f);
                    tvFreq.setGravity(Gravity.CENTER);
                    tvFreq.setTypeface(android.graphics.Typeface.MONOSPACE, android.graphics.Typeface.BOLD);
                    tile.addView(tvFreq);
                } else {
                    tile.setVisibility(View.INVISIBLE);
                }
                row.addView(tile);
            }
            hwCpuCoresGrid.addView(row);
        }
    }

    private void renderDeviceSpecsTable(ThemeManager.Palette p, String[][] rows) {
        if (hwSpecsTableContainer == null) return;
        hwSpecsTableContainer.removeAllViews();
        float d = getResources().getDisplayMetrics().density;
        for (int i = 0; i < rows.length; i++) {
            LinearLayout row = new LinearLayout(this);
            row.setOrientation(LinearLayout.HORIZONTAL);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setPadding(0, (int) (7 * d), 0, (int) (7 * d));

            TextView tvKey = new TextView(this);
            LinearLayout.LayoutParams klp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 0.36f);
            tvKey.setLayoutParams(klp);
            tvKey.setText(rows[i][0]);
            tvKey.setTextColor(p.textMuted);
            tvKey.setTextSize(11.5f);
            tvKey.setTypeface(android.graphics.Typeface.SANS_SERIF, android.graphics.Typeface.BOLD);
            row.addView(tvKey);

            TextView tvVal = new TextView(this);
            LinearLayout.LayoutParams vlp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 0.64f);
            tvVal.setLayoutParams(vlp);
            tvVal.setGravity(Gravity.END);
            tvVal.setText(rows[i][1]);
            tvVal.setTextColor(p.textPrimary);
            tvVal.setTextSize(11.5f);
            tvVal.setTypeface(android.graphics.Typeface.SANS_SERIF, android.graphics.Typeface.NORMAL);
            row.addView(tvVal);

            hwSpecsTableContainer.addView(row);
            if (i < rows.length - 1) {
                View div = new View(this);
                div.setLayoutParams(new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, Math.max(1, (int) (1 * d))));
                div.setBackgroundColor(p.divider);
                hwSpecsTableContainer.addView(div);
            }
        }
    }

    private String resolveSocName() {
        String mfg = "";
        String mod = "";
        if (Build.VERSION.SDK_INT >= 31) {
            mfg = Build.SOC_MANUFACTURER != null ? Build.SOC_MANUFACTURER.trim() : "";
            mod = Build.SOC_MODEL != null ? Build.SOC_MODEL.trim() : "";
            if ("unknown".equalsIgnoreCase(mfg)) mfg = "";
            if ("unknown".equalsIgnoreCase(mod)) mod = "";
        }
        if (mod.isEmpty()) {
            mod = Build.HARDWARE != null ? Build.HARDWARE.trim() : Build.BOARD;
        }
        if (mfg.equalsIgnoreCase("mediatek")) mfg = "MediaTek";
        else if (mfg.equalsIgnoreCase("qti") || mfg.equalsIgnoreCase("qualcomm")) mfg = "Qualcomm";

        if (!mfg.isEmpty() && !mod.toLowerCase(Locale.US).contains(mfg.toLowerCase(Locale.US))) {
            return mfg + " " + mod;
        }
        return mod.isEmpty() ? "Procesador Android" : mod;
    }

    private void populateStaticSensorsInfo() {
        SensorManager sm = (SensorManager) getSystemService(Context.SENSOR_SERVICE);
        PackageManager pm = getPackageManager();
        int totalSensors = 0;
        boolean hasGyro = false;
        boolean hasAccel = false;
        boolean hasMag = false;
        boolean hasLight = false;
        boolean hasProx = false;
        boolean hasStep = false;

        if (sm != null) {
            List<Sensor> all = sm.getSensorList(Sensor.TYPE_ALL);
            totalSensors = all != null ? all.size() : 0;
            hasGyro = sm.getDefaultSensor(Sensor.TYPE_GYROSCOPE) != null;
            hasAccel = sm.getDefaultSensor(Sensor.TYPE_ACCELEROMETER) != null;
            hasMag = sm.getDefaultSensor(Sensor.TYPE_MAGNETIC_FIELD) != null;
            hasLight = sm.getDefaultSensor(Sensor.TYPE_LIGHT) != null;
            hasProx = sm.getDefaultSensor(Sensor.TYPE_PROXIMITY) != null;
            hasStep = sm.getDefaultSensor(Sensor.TYPE_STEP_COUNTER) != null;
        }

        boolean hasFp = pm.hasSystemFeature(PackageManager.FEATURE_FINGERPRINT);
        boolean hasNfc = pm.hasSystemFeature(PackageManager.FEATURE_NFC);
        boolean hasBle = pm.hasSystemFeature(PackageManager.FEATURE_BLUETOOTH_LE);
        boolean hasIr = pm.hasSystemFeature(PackageManager.FEATURE_CONSUMER_IR);
        boolean hasOtg = pm.hasSystemFeature(PackageManager.FEATURE_USB_HOST);

        String info = String.format(
                Locale.getDefault(),
                I18n.tr(
                        "Sensors detected on device: %d\n"
                                + "%s Fingerprint  ·  %s NFC  ·  %s Bluetooth LE  ·  %s USB OTG  ·  %s Infrared IR\n",
                        "Sensores detectados en el equipo: %d\n"
                                + "%s Huella  ·  %s NFC  ·  %s Bluetooth LE  ·  %s USB OTG  ·  %s Infrarrojos IR\n"
                )
                        + I18n.tr("%s Accelerometer  ·  %s Gyroscope  ·  %s Compass  ·  %s Light  ·  %s Proximity  ·  %s Pedometer", "%s Acelerómetro  ·  %s Giroscopio  ·  %s Brújula  ·  %s Luz  ·  %s Proximidad  ·  %s Podómetro"),
                totalSensors,
                hasFp ? "✓" : "✕",
                hasNfc ? "✓" : "✕",
                hasBle ? "✓" : "✕",
                hasOtg ? "✓" : "✕",
                hasIr ? "✓" : "✕",
                hasAccel ? "✓" : "✕",
                hasGyro ? "✓" : "✕",
                hasMag ? "✓" : "✕",
                hasLight ? "✓" : "✕",
                hasProx ? "✓" : "✕",
                hasStep ? "✓" : "✕"
        );
        tvHwSensors.setText(info);
        if (tvHwSensorCountBadge != null) {
            tvHwSensorCountBadge.setText(totalSensors + I18n.tr(" sensors", " sensores"));
        }
        renderSensorChips(
                ThemeManager.get(themeMode),
                new Object[][]{
                        {I18n.tr("Fingerprint", "Huella"), hasFp},
                        {"NFC", hasNfc},
                        {"Bluetooth LE", hasBle},
                        {"USB OTG", hasOtg},
                        {I18n.tr("Infrared IR", "Infrarrojos IR"), hasIr},
                        {I18n.tr("Accelerometer", "Acelerómetro"), hasAccel},
                        {I18n.tr("Gyroscope", "Giroscopio"), hasGyro},
                        {I18n.tr("Compass", "Brújula"), hasMag},
                        {I18n.tr("Light", "Luz"), hasLight},
                        {I18n.tr("Proximity", "Proximidad"), hasProx},
                        {I18n.tr("Pedometer", "Podómetro"), hasStep}
                }
        );
    }

    private void renderSensorChips(ThemeManager.Palette p, Object[][] sensors) {
        if (hwSensorsChipContainer == null) return;
        hwSensorsChipContainer.removeAllViews();
        float d = getResources().getDisplayMetrics().density;
        int cols = 2;
        for (int i = 0; i < sensors.length; i += cols) {
            LinearLayout row = new LinearLayout(this);
            row.setOrientation(LinearLayout.HORIZONTAL);
            LinearLayout.LayoutParams rlp = new LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
            if (i > 0) rlp.topMargin = (int) (6 * d);
            row.setLayoutParams(rlp);

            for (int c = 0; c < cols; c++) {
                int idx = i + c;
                TextView chip = new TextView(this);
                LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
                if (c > 0) clp.leftMargin = (int) (6 * d);
                chip.setLayoutParams(clp);
                if (idx < sensors.length) {
                    String label = (String) sensors[idx][0];
                    boolean present = Boolean.TRUE.equals(sensors[idx][1]);
                    chip.setText((present ? "✓  " : "✕  ") + label);
                    chip.setTextSize(11.5f);
                    chip.setTypeface(android.graphics.Typeface.SANS_SERIF, present ? android.graphics.Typeface.BOLD : android.graphics.Typeface.NORMAL);
                    chip.setPadding((int) (10 * d), (int) (7 * d), (int) (10 * d), (int) (7 * d));
                    if (present) {
                        chip.setBackground(ThemeManager.makeAccentPill(this, p, p.accentGreen, 10));
                        chip.setTextColor(p.accentGreen);
                    } else {
                        chip.setBackground(ThemeManager.makeRounded(this, p.inputBg, p.border, 10));
                        chip.setTextColor(p.textMuted);
                    }
                } else {
                    chip.setVisibility(View.INVISIBLE);
                }
                row.addView(chip);
            }
            hwSensorsChipContainer.addView(row);
        }
    }

    private void executePingTest() {
        if (pingRunning) {
            return;
        }
        String target = etPingHost.getText().toString().trim();
        if (target.isEmpty()) {
            target = !gatewayIp.isEmpty() ? gatewayIp : "8.8.8.8";
            etPingHost.setText(target);
        }
        final String host = target;
        pingRunning = true;
        btnRunPing.setEnabled(false);
        tvPingResult.setText(I18n.tr("⏳ Measuring latency to ", "⏳ Midiendo latencia hacia ") + host + "...");

        new Thread(() -> {
            String summary = runPingCommand(host);
            handler.post(() -> {
                pingRunning = false;
                btnRunPing.setEnabled(true);
                tvPingResult.setText(summary);
            });
        }).start();
    }

    private String runPingCommand(String host) {
        try {
            Process p = new ProcessBuilder("/system/bin/ping", "-c", "3", "-W", "1", host)
                    .redirectErrorStream(true)
                    .start();
            BufferedReader br = new BufferedReader(new InputStreamReader(p.getInputStream()));
            String line;
            String rttLine = null;
            while ((line = br.readLine()) != null) {
                if (line.contains("min/avg/max") || line.contains("rtt")) {
                    rttLine = line.trim();
                }
            }
            int code = p.waitFor();
            if (code == 0 && rttLine != null) {
                int eq = rttLine.indexOf('=');
                String statsPart = eq >= 0 ? rttLine.substring(eq + 1).trim() : rttLine;
                String[] slash = statsPart.split("/");
                double avgMs = slash.length >= 2 ? Double.parseDouble(slash[1]) : 10.0;
                String quality = avgMs <= 12.0
                        ? I18n.tr("Excellent (ideal for scrcpy 60 FPS without delay)", "Excelente (ideal para scrcpy 60 FPS sin retraso)")
                        : (avgMs <= 35.0 ? I18n.tr("Good (stable for Wi-Fi ADB)", "Buena (estable para Wi-Fi ADB)") : I18n.tr("High latency (get closer to the router)", "Latencia alta (acércate al router)"));
                return String.format(Locale.getDefault(), I18n.tr("✓ %s → Average: %.1f ms · %s", "✓ %s → Promedio: %.1f ms · %s"), host, avgMs, quality);
            }
        } catch (Exception ignored) {
        }

        // Fallback via InetAddress.isReachable
        try {
            long t0 = SystemClock.elapsedRealtime();
            boolean ok = InetAddress.getByName(host).isReachable(1500);
            long dt = SystemClock.elapsedRealtime() - t0;
            if (ok) {
                return "✓ " + host + " accesible en ~" + dt + " ms";
            }
        } catch (Exception ignored) {
        }
        return I18n.tr("✕ No response from ", "✕ Sin respuesta de ") + host + I18n.tr(". Check the IP or that both are on the same Wi-Fi network.", ". Verifica la IP o que ambos estén en la misma red Wi-Fi.");
    }

    private void cleanBackgroundRam() {
        ActivityManager am = (ActivityManager) getSystemService(Context.ACTIVITY_SERVICE);
        if (am == null) {
            return;
        }
        ActivityManager.MemoryInfo miBefore = new ActivityManager.MemoryInfo();
        am.getMemoryInfo(miBefore);
        long beforeMb = miBefore.availMem / (1024L * 1024L);

        int touched = 0;
        String myPkg = getPackageName();
        try {
            PackageManager pm = getPackageManager();
            List<ApplicationInfo> apps = pm.getInstalledApplications(0);
            for (ApplicationInfo ai : apps) {
                if (ai.packageName == null || ai.packageName.equals(myPkg)) {
                    continue;
                }
                if ((ai.flags & ApplicationInfo.FLAG_SYSTEM) == 0) {
                    am.killBackgroundProcesses(ai.packageName);
                    touched++;
                }
            }
        } catch (Exception ignored) {
        }
        System.gc();
        final int touchedCount = touched;

        handler.postDelayed(() -> {
            ActivityManager.MemoryInfo miAfter = new ActivityManager.MemoryInfo();
            am.getMemoryInfo(miAfter);
            long afterMb = miAfter.availMem / (1024L * 1024L);
            long diff = Math.max(0L, afterMb - beforeMb);
            String msg = diff > 5
                    ? String.format(Locale.getDefault(), I18n.tr("✓ +%d MB recovered · Free now: %d MB", "✓ +%d MB recuperados · Libre ahora: %d MB"), diff, afterMb)
                    : String.format(Locale.getDefault(), I18n.tr("✓ Memory optimized (%d apps reviewed) · Free: %d MB", "✓ Memoria optimizada (%d apps revisadas) · Libre: %d MB"), touchedCount, afterMb);
            tvRamCleanResult.setText(msg);
            Toast.makeText(this, msg, Toast.LENGTH_SHORT).show();
            updateMetrics();
        }, 350L);
    }

    private void openDownloadsFolder() {
        try {
            startActivity(new Intent(DownloadManager.ACTION_VIEW_DOWNLOADS));
            return;
        } catch (Exception ignored) {
        }
        try {
            Intent i = new Intent(Intent.ACTION_GET_CONTENT);
            i.setType("*/*");
            startActivity(Intent.createChooser(i, I18n.tr("View files", "Ver archivos")));
        } catch (Exception e) {
            Toast.makeText(this, I18n.tr("Open Files app → Downloads", "Abre la app Archivos → Descargas"), Toast.LENGTH_SHORT).show();
        }
    }

    private void openDeveloperSettings() {
        try {
            startActivity(new Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS));
        } catch (Exception e) {
            Toast.makeText(this, I18n.tr("Activate 'Developer Options' in About Phone first", "Activa primero 'Opciones de desarrollador' en Sobre el teléfono"), Toast.LENGTH_LONG).show();
            try {
                startActivity(new Intent(Settings.ACTION_DEVICE_INFO_SETTINGS));
            } catch (Exception ignored) {
            }
        }
    }

    private void copyToClipboard(String label, String value, String toastMsg) {
        ClipboardManager cm = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
        if (cm != null) {
            cm.setPrimaryClip(ClipData.newPlainText(label, value));
            Toast.makeText(this, toastMsg, Toast.LENGTH_SHORT).show();
        }
    }

    private int queryPowerProfileMah() {
        try {
            Class<?> ppClass = Class.forName("com.android.internal.os.PowerProfile");
            Object pp = ppClass.getConstructor(Context.class).newInstance(this);
            Object cap = ppClass.getMethod("getBatteryCapacity").invoke(pp);
            if (cap instanceof Double) {
                int v = (int) Math.round((Double) cap);
                if (v > 500) return v;
            }
        } catch (Exception ignored) {
        }
        return 0;
    }

    // ==================== TRANSFERENCIA WI-FI: RADAR, ENVÍO Y RECEPCIÓN ====================

    private void handleIncomingIntent(Intent intent) {
        if (intent == null) return;
        String action = intent.getAction();
        if (Intent.ACTION_VIEW.equals(action) && intent.getData() != null) {
            Uri data = intent.getData();
            if ("monitorcompanero".equalsIgnoreCase(data.getScheme()) && "pair".equalsIgnoreCase(data.getHost())) {
                String pcIp = data.getQueryParameter("ip");
                String portStr = data.getQueryParameter("port");
                String pin = data.getQueryParameter("pin");
                String name = data.getQueryParameter("name");
                int port = TransferStore.PC_HTTP_PORT;
                try {
                    if (portStr != null) port = Integer.parseInt(portStr);
                } catch (Exception ignored) {}
                selectTab(1);
                if (pcIp != null && !pcIp.isEmpty()) {
                    Toast.makeText(this, I18n.tr("⚡ Connecting via QR to ", "⚡ Conectando por QR a ") + (name != null ? name : pcIp) + "...", Toast.LENGTH_SHORT).show();
                    CompanionLanServer.getInstance(this).pairWithPcAsync(pcIp, port, pin, name, (ok, msg) -> {
                        Toast.makeText(this, (ok ? "✅ " : "⚠ ") + msg, Toast.LENGTH_LONG).show();
                        refreshTransferUi();
                        updatePcStatusText(lastUsbPlugged);
                    });
                }
            }
        } else if (Intent.ACTION_SEND.equals(action)) {
            Uri stream = intent.getParcelableExtra(Intent.EXTRA_STREAM);
            if (stream != null) {
                selectTab(1);
                CompanionLanServer.getInstance(this).sendUrisToPcAsync(Collections.singletonList(stream), "Compartido");
                Toast.makeText(this, I18n.tr("↑ Sending shared file to PC...", "↑ Enviando archivo compartido al PC..."), Toast.LENGTH_SHORT).show();
            }
        } else if (Intent.ACTION_SEND_MULTIPLE.equals(action)) {
            ArrayList<Uri> streams = intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM);
            if (streams != null && !streams.isEmpty()) {
                selectTab(1);
                CompanionLanServer.getInstance(this).sendUrisToPcAsync(streams, "Compartido");
                Toast.makeText(this, I18n.tr("↑ Sending ", "↑ Enviando ") + streams.size() + I18n.tr(" file(s) to PC...", " archivo(s) al PC..."), Toast.LENGTH_SHORT).show();
            }
        }
    }

    private void launchTransferFilePicker(String mime, String category) {
        pendingPickCategory = category;
        Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        i.addCategory(Intent.CATEGORY_OPENABLE);
        i.setType(mime);
        i.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
        try {
            startActivityForResult(Intent.createChooser(i, I18n.tr("Select ", "Seleccionar ") + category + I18n.tr(" to send to PC", " para enviar a PC")), REQ_PICK_FILES_TRANSFER);
        } catch (Exception e) {
            Toast.makeText(this, I18n.tr("Failed to open the file selector", "No se pudo abrir el selector de archivos"), Toast.LENGTH_SHORT).show();
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == REQ_PICK_FILES_TRANSFER && resultCode == RESULT_OK && data != null) {
            List<Uri> uris = new ArrayList<>();
            if (data.getClipData() != null) {
                ClipData cd = data.getClipData();
                for (int i = 0; i < cd.getItemCount(); i++) {
                    Uri u = cd.getItemAt(i).getUri();
                    if (u != null) uris.add(u);
                }
            } else if (data.getData() != null) {
                uris.add(data.getData());
            }
            if (!uris.isEmpty()) {
                CompanionLanServer.getInstance(this).sendUrisToPcAsync(uris, pendingPickCategory);
                Toast.makeText(
                        this,
                        String.format(Locale.getDefault(), I18n.tr("↑ Sending %d item(s) to PC...", "↑ Enviando %d elemento(s) al PC..."), uris.size()),
                        Toast.LENGTH_SHORT
                ).show();
                refreshTransferUi();
            }
        }
    }

    private void showManualPcConnectDialog() {
        AppDialogs.showManualPcConnectDialog(this, themeMode, (ok, msg) -> {
            Toast.makeText(this, (ok ? "✅ " : "⚠ ") + msg, Toast.LENGTH_LONG).show();
            refreshTransferUi();
            updatePcStatusText(lastUsbPlugged);
        });
    }

    private void showReceiveGuideDialog() {
        AppDialogs.showReceiveGuideDialog(this, themeMode, this::openDownloadsFolder, this::copyToClipboard);
    }

    private void showInstalledAppsApkPicker() {
        AppDialogs.showInstalledAppsApkPickerAsync(this, themeMode, this::refreshTransferUi);
    }

    private void refreshTransferUi() {
        if (tvTransferPinBadge == null) return;
        ThemeManager.Palette p = ThemeManager.get(themeMode);
        float d = getResources().getDisplayMetrics().density;

        String pin = TransferStore.getOrCreatePin(this);
        String ip = MonitorForegroundService.getWifiIpv4();
        tvTransferPinBadge.setText("PIN " + pin);
        tvTransferWebUrl.setText((ip == null || ip.isEmpty())
                ? I18n.tr("Connect to Wi-Fi or Hotspot to activate Browser & Radar mode", "Conecta a Wi-Fi o Hotspot para activar el modo Navegador y Radar")
                : ("🌐  http://" + ip + ":" + TransferStore.PHONE_HTTP_PORT));

        boolean connected = TransferStore.isPcConnected();
        if (connected) {
            tvTransferStatus.setText(I18n.tr("● Connected to ", "● Conectado a ") + TransferStore.getPairedPcName() + " (" + TransferStore.getPairedPcIp() + ")");
            tvTransferStatus.setTextColor(p.accentGreen);
            tvTransferStatus.setBackground(ThemeManager.makeAccentPill(this, p, p.accentGreen, 10));
        } else {
            List<TransferStore.DiscoveredPc> pcs = TransferStore.getDiscoveredPcs();
            if (!pcs.isEmpty()) {
                tvTransferStatus.setText("●  " + pcs.size() + I18n.tr(" PC ready on Wi-Fi · Tap Connect", " PC lista en Wi-Fi · Toca Conectar"));
                tvTransferStatus.setTextColor(p.accentTeal);
                tvTransferStatus.setBackground(ThemeManager.makeAccentPill(this, p, p.accentTeal, 10));
            } else {
                tvTransferStatus.setText(I18n.tr("●  Waiting for PC on same Wi-Fi (no developer mode)", "●  Esperando PC en el mismo Wi-Fi (sin desarrollador)"));
                tvTransferStatus.setTextColor(p.accentAmber);
                tvTransferStatus.setBackground(ThemeManager.makeAccentPill(this, p, p.accentAmber, 10));
            }
        }

        // Radar list of discovered PCs
        transferPcListContainer.removeAllViews();
        if (connected) {
            LinearLayout row = new LinearLayout(this);
            row.setOrientation(LinearLayout.HORIZONTAL);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setPadding((int) (12 * d), (int) (10 * d), (int) (10 * d), (int) (10 * d));
            row.setBackground(ThemeManager.makeBentoCard(this, p, p.accentGreen, 12));

            TextView tv = new TextView(this);
            tv.setLayoutParams(new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
            tv.setText("💻  " + TransferStore.getPairedPcName() + "\n" + TransferStore.getPairedPcIp() + ":" + TransferStore.getPairedPcPort() + I18n.tr(" · Ready PC ↔ Mobile", " · Listo PC ↔ Móvil"));
            tv.setTextColor(p.textPrimary);
            tv.setTextSize(12.5f);
            row.addView(tv);

            Button btnDisc = new Button(this);
            btnDisc.setText(I18n.tr("Disconnect", "Desconectar"));
            btnDisc.setAllCaps(false);
            btnDisc.setTextSize(11.5f);
            btnDisc.setTextColor(Color.WHITE);
            btnDisc.setStateListAnimator(null);
            btnDisc.setBackground(ThemeManager.makeRippleButton(this, p.accentRed, p.accentRed, 9, true));
            btnDisc.setPadding((int) (11 * d), 0, (int) (11 * d), 0);
            btnDisc.setOnClickListener(v -> {
                TransferStore.disconnectPc(this);
                refreshTransferUi();
                updatePcStatusText(lastUsbPlugged);
            });
            row.addView(btnDisc);
            transferPcListContainer.addView(row);
        } else {
            List<TransferStore.DiscoveredPc> pcs = TransferStore.getDiscoveredPcs();
            for (TransferStore.DiscoveredPc pc : pcs) {
                LinearLayout row = new LinearLayout(this);
                row.setOrientation(LinearLayout.HORIZONTAL);
                row.setGravity(Gravity.CENTER_VERTICAL);
                LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
                lp.bottomMargin = (int) (6 * d);
                row.setLayoutParams(lp);
                row.setPadding((int) (12 * d), (int) (10 * d), (int) (10 * d), (int) (10 * d));
                row.setBackground(ThemeManager.makeRounded(this, p.inputBg, ThemeManager.blendColor(p.border, p.accentGreen, 0.45f), 12));

                LinearLayout infoCol = new LinearLayout(this);
                infoCol.setOrientation(LinearLayout.VERTICAL);
                infoCol.setLayoutParams(new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));

                TextView tvName = new TextView(this);
                tvName.setText("💻  " + pc.name);
                tvName.setTextColor(p.textPrimary);
                tvName.setTextSize(13f);
                tvName.setTypeface(android.graphics.Typeface.SANS_SERIF, android.graphics.Typeface.BOLD);
                infoCol.addView(tvName);

                TextView tvAddr = new TextView(this);
                tvAddr.setText(pc.ip + ":" + pc.port);
                tvAddr.setTextColor(p.textMuted);
                tvAddr.setTextSize(11f);
                tvAddr.setTypeface(android.graphics.Typeface.MONOSPACE);
                infoCol.addView(tvAddr);
                row.addView(infoCol);

                Button btnConn = new Button(this);
                btnConn.setText(I18n.tr("⚡ Connect", "⚡ Conectar"));
                btnConn.setAllCaps(false);
                btnConn.setTextSize(12f);
                btnConn.setTextColor(Color.WHITE);
                btnConn.setTypeface(android.graphics.Typeface.SANS_SERIF, android.graphics.Typeface.BOLD);
                btnConn.setStateListAnimator(null);
                btnConn.setBackground(ThemeManager.makeGradientRippleButton(this, p.accentGreen, p.accentTeal, 10));
                btnConn.setPadding((int) (14 * d), 0, (int) (14 * d), 0);
                btnConn.setOnClickListener(v -> {
                    Toast.makeText(this, I18n.tr("⚡ Connecting to ", "⚡ Conectando a ") + pc.name + "...", Toast.LENGTH_SHORT).show();
                    CompanionLanServer.getInstance(this).pairWithPcAsync(pc.ip, pc.port, pc.pin, pc.name, (ok, msg) -> {
                        Toast.makeText(this, (ok ? "✅ " : "⚠ ") + msg, Toast.LENGTH_SHORT).show();
                        refreshTransferUi();
                        updatePcStatusText(lastUsbPlugged);
                    });
                });
                row.addView(btnConn);
                transferPcListContainer.addView(row);
            }
        }

        // Active transfer progress
        TransferStore.ActiveTransfer act = TransferStore.getActiveTransfer();
        if (act.active) {
            cardTransferActive.setVisibility(View.VISIBLE);
            String arrow = "TX".equals(act.direction) ? I18n.tr("↑ Sending", "↑ Enviando") : I18n.tr("↓ Receiving", "↓ Recibiendo");
            String q = act.queueTotal > 1 ? (" [" + act.queueIndex + "/" + act.queueTotal + "]") : "";
            tvTransferActiveTitle.setText(arrow + q + ": " + act.fileName);
            tvTransferActiveSpeed.setText(String.format(Locale.US, "%.1f MB/s", act.speedMbps));
            int pct = act.progressPct();
            pbTransferTransfer.setProgress(pct);
            tvTransferActiveSub.setText(TransferStore.formatSize(act.bytesDone)
                    + (act.bytesTotal > 0 ? (" / " + TransferStore.formatSize(act.bytesTotal)) : "")
                    + " · " + pct + "%");
        } else {
            cardTransferActive.setVisibility(View.GONE);
        }

        // Transfer history list
        transferHistoryContainer.removeAllViews();
        List<TransferStore.TransferRecord> hist = TransferStore.getHistory();
        if (tvTransferCountBadge != null) {
            tvTransferCountBadge.setText(String.valueOf(hist.size()));
        }
        if (hist.isEmpty()) {
            TextView empty = new TextView(this);
            empty.setText(I18n.tr("No transfers yet. Tap ↑ SEND to send photos, videos, apps, or documents to your PC, or drag files from the PC.", "Aún no hay transferencias. Toca ↑ ENVIAR para mandar fotos, videos, apps o documentos a tu PC, o arrastra archivos desde la PC."));
            empty.setTextColor(p.textMuted);
            empty.setTextSize(11.5f);
            empty.setPadding((int) (12 * d), (int) (11 * d), (int) (12 * d), (int) (11 * d));
            empty.setBackground(ThemeManager.makeRounded(this, p.inputBg, p.border, 10));
            transferHistoryContainer.addView(empty);
        } else {
            SimpleDateFormat sdf = new SimpleDateFormat("HH:mm:ss", Locale.getDefault());
            int limit = Math.min(hist.size(), 18);
            for (int i = 0; i < limit; i++) {
                TransferStore.TransferRecord rec = hist.get(i);
                LinearLayout item = new LinearLayout(this);
                item.setOrientation(LinearLayout.VERTICAL);
                LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
                lp.bottomMargin = (int) (7 * d);
                item.setLayoutParams(lp);
                item.setPadding((int) (11 * d), (int) (9 * d), (int) (11 * d), (int) (9 * d));
                int accent = !rec.ok ? p.accentRed : ("TX".equals(rec.direction) ? p.accentGreen : p.accentBlue);
                item.setBackground(ThemeManager.makeRounded(this, p.inputBg, ThemeManager.blendColor(p.border, accent, 0.40f), 10));

                TextView t1 = new TextView(this);
                String dirTag = "TX".equals(rec.direction) ? I18n.tr("↑ Phone ➔ PC", "↑ Móvil ➔ PC") : I18n.tr("↓ PC ➔ Phone", "↓ PC ➔ Móvil");
                t1.setText((rec.ok ? "✅  " : "❌  ") + rec.fileName);
                t1.setTextColor(p.textPrimary);
                t1.setTextSize(12.5f);
                t1.setTypeface(android.graphics.Typeface.SANS_SERIF, android.graphics.Typeface.BOLD);
                item.addView(t1);

                TextView t2 = new TextView(this);
                String meta = dirTag + " · " + TransferStore.formatSize(rec.sizeBytes)
                        + (rec.speedMbps > 0.05 ? String.format(Locale.US, " · %.1f MB/s", rec.speedMbps) : "")
                        + " · " + sdf.format(new Date(rec.timestampMs));
                if (!rec.ok && !rec.note.isEmpty()) meta += "\n" + rec.note;
                t2.setText(meta);
                t2.setTextColor(accent);
                t2.setTextSize(11f);
                item.addView(t2);

                if (rec.ok && "RX".equals(rec.direction)) {
                    item.setOnClickListener(v -> openDownloadsFolder());
                }
                transferHistoryContainer.addView(item);
            }
        }
    }
}
