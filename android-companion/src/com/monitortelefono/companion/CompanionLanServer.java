package com.monitortelefono.companion;

import android.app.ActivityManager;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageManager;
import android.database.Cursor;
import android.net.TrafficStats;
import android.net.Uri;
import android.net.wifi.WifiInfo;
import android.net.wifi.WifiManager;
import android.os.BatteryManager;
import android.os.Build;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.os.StatFs;
import android.os.SystemClock;
import android.provider.MediaStore;
import android.provider.OpenableColumns;
import android.util.DisplayMetrics;
import android.view.Display;
import android.view.WindowManager;

import java.io.BufferedInputStream;
import java.io.BufferedOutputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.DatagramPacket;
import java.net.DatagramSocket;
import java.net.HttpURLConnection;
import java.net.Inet4Address;
import java.net.InetAddress;
import java.net.InterfaceAddress;
import java.net.NetworkInterface;
import java.net.ServerSocket;
import java.net.Socket;
import java.net.URL;
import java.net.URLDecoder;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Enumeration;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Servidor LAN embebido (HTTP :8765 + Descubrimiento UDP :45678) y cliente de transferencia Wi-Fi
 * para conexión directa PC <-> Móvil sin Opciones de Desarrollador ni ADB.
 */
public final class CompanionLanServer {

    public interface PairCallback {
        void onResult(boolean ok, String message);
    }

    private static volatile CompanionLanServer instance;

    private final Context appCtx;
    private final AtomicBoolean running = new AtomicBoolean(false);
    private final ExecutorService httpPool = Executors.newFixedThreadPool(6);
    private final ExecutorService transferPool = Executors.newSingleThreadExecutor();
    private final Handler mainHandler = new Handler(Looper.getMainLooper());

    private ServerSocket serverSocket;
    private DatagramSocket udpSocket;

    private long lastNetRxBytes = -1L;
    private long lastNetTxBytes = -1L;
    private long lastNetSampleMs = 0L;
    private double lastNetRxKbs = 0.0;
    private double lastNetTxKbs = 0.0;

    private CompanionLanServer(Context ctx) {
        this.appCtx = ctx.getApplicationContext();
    }

    public static CompanionLanServer getInstance(Context ctx) {
        if (instance == null) {
            synchronized (CompanionLanServer.class) {
                if (instance == null) {
                    instance = new CompanionLanServer(ctx);
                }
            }
        }
        return instance;
    }

    public void ensureStarted() {
        if (!running.compareAndSet(false, true)) {
            return;
        }
        TransferStore.getOrCreatePin(appCtx);
        startHttpServerThread();
        startUdpDiscoveryThreads();
    }

    public void stop() {
        running.set(false);
        TransferStore.setServerRunning(false);
        try {
            if (serverSocket != null) serverSocket.close();
        } catch (Exception ignored) {}
        try {
            if (udpSocket != null) udpSocket.close();
        } catch (Exception ignored) {}
    }

    public void sendDiscoveryBurstNow() {
        httpPool.execute(this::broadcastPhoneBeacon);
    }

    // ==================== SERVIDOR HTTP (:8765) ====================

    private void startHttpServerThread() {
        Thread t = new Thread(() -> {
            try {
                serverSocket = new ServerSocket();
                serverSocket.setReuseAddress(true);
                serverSocket.bind(new java.net.InetSocketAddress(TransferStore.PHONE_HTTP_PORT));
                TransferStore.setServerRunning(true);
                TransferStore.notifyStateChanged(appCtx);
                while (running.get()) {
                    try {
                        Socket client = serverSocket.accept();
                        httpPool.execute(() -> handleHttpClient(client));
                    } catch (IOException e) {
                        if (!running.get()) break;
                    }
                }
            } catch (Exception ignored) {
                TransferStore.setServerRunning(false);
            }
        }, "CompanionHttpServer");
        t.setDaemon(true);
        t.start();
    }

    private void handleHttpClient(Socket socket) {
        try (Socket s = socket) {
            s.setSoTimeout(120_000);
            BufferedInputStream in = new BufferedInputStream(s.getInputStream(), 65536);
            BufferedOutputStream out = new BufferedOutputStream(s.getOutputStream(), 65536);

            String requestLine = readAsciiLine(in);
            if (requestLine == null || requestLine.isEmpty()) return;

            String[] parts = requestLine.split(" ");
            if (parts.length < 2) return;
            String method = parts[0].trim().toUpperCase(Locale.US);
            String fullTarget = parts[1].trim();
            String path = fullTarget;
            String query = "";
            int qIdx = fullTarget.indexOf('?');
            if (qIdx >= 0) {
                path = fullTarget.substring(0, qIdx);
                query = fullTarget.substring(qIdx + 1);
            }

            Map<String, String> headers = new HashMap<>();
            String line;
            while ((line = readAsciiLine(in)) != null && !line.isEmpty()) {
                int c = line.indexOf(':');
                if (c > 0) {
                    headers.put(line.substring(0, c).trim().toLowerCase(Locale.US), line.substring(c + 1).trim());
                }
            }

            long contentLength = -1L;
            String clVal = headers.get("content-length");
            if (clVal != null) {
                try {
                    contentLength = Long.parseLong(clVal.trim());
                } catch (Exception ignored) {}
            }
            String expectVal = headers.get("expect");
            if (expectVal != null && expectVal.toLowerCase(Locale.US).contains("100-continue")) {
                out.write("HTTP/1.1 100 Continue\r\n\r\n".getBytes(StandardCharsets.US_ASCII));
                out.flush();
            }

            if ("OPTIONS".equals(method)) {
                sendSimpleResponse(out, 200, "OK", "text/plain", "");
                return;
            }

            if ("GET".equals(method) && ("/".equals(path) || "/index.html".equals(path))) {
                String ip = MonitorForegroundService.getWifiIpv4();
                String pin = TransferStore.getOrCreatePin(appCtx);
                String html = CompanionWebUi.buildHtml(Build.MODEL, ip, TransferStore.PHONE_HTTP_PORT, pin);
                sendSimpleResponse(out, 200, "OK", "text/html; charset=utf-8", html);
                return;
            }

            if ("GET".equals(method) && "/api/info".equals(path)) {
                sendSimpleResponse(out, 200, "OK", "application/json; charset=utf-8", buildInfoJson());
                return;
            }

            if ("POST".equals(method) && "/api/pair".equals(path)) {
                drainBody(in, contentLength);
                String remoteIp = headers.get("x-pc-ip");
                if (remoteIp == null || remoteIp.isEmpty()) {
                    remoteIp = s.getInetAddress().getHostAddress();
                }
                String pcName = decodeHeader(headers.get("x-pc-name"), "PC MonitorTelefono");
                int pcPort = TransferStore.PC_HTTP_PORT;
                try {
                    String p = headers.get("x-pc-port");
                    if (p != null && !p.isEmpty()) pcPort = Integer.parseInt(p.trim());
                } catch (Exception ignored) {}
                String pcPin = headers.get("x-pc-pin");
                TransferStore.setPairedPc(appCtx, pcName, remoteIp, pcPort, pcPin);
                MonitorAppWidget.updateAllWidgets(appCtx);
                sendSimpleResponse(out, 200, "OK", "application/json; charset=utf-8", buildInfoJson());
                return;
            }

            if ("POST".equals(method) && "/api/unpair".equals(path)) {
                drainBody(in, contentLength);
                TransferStore.disconnectPc(appCtx);
                sendSimpleResponse(out, 200, "OK", "application/json; charset=utf-8", "{\"ok\":true}");
                return;
            }

            if ("GET".equals(method) && "/api/telemetry".equals(path)) {
                TransferStore.touchPcActivity(appCtx);
                sendSimpleResponse(out, 200, "OK", "application/json; charset=utf-8", buildTelemetryJson());
                return;
            }

            if ("POST".equals(method) && "/api/upload".equals(path)) {
                TransferStore.touchPcActivity(appCtx);
                handleIncomingUpload(in, out, headers, contentLength);
                return;
            }

            if ("GET".equals(method) && "/api/shared".equals(path)) {
                TransferStore.touchPcActivity(appCtx);
                sendSimpleResponse(out, 200, "OK", "application/json; charset=utf-8", buildSharedFilesJson());
                return;
            }

            if ("GET".equals(method) && "/api/download".equals(path)) {
                TransferStore.touchPcActivity(appCtx);
                String id = extractQueryParam(query, "id");
                handleOutgoingDownload(out, id);
                return;
            }

            if ("POST".equals(method) && "/api/clipboard".equals(path)) {
                TransferStore.touchPcActivity(appCtx);
                String body = readBodyUtf8(in, contentLength, 256 * 1024);
                String text = body == null ? "" : body;
                if (!text.trim().isEmpty()) {
                    Intent clipIntent = new Intent(PcClipboardReceiver.ACTION_PC_CLIPBOARD);
                    clipIntent.setPackage(appCtx.getPackageName());
                    clipIntent.putExtra("text", text);
                    clipIntent.putExtra("pc", TransferStore.getPairedPcName());
                    clipIntent.putExtra("transport", "Wi-Fi Directo");
                    clipIntent.putExtra("copy", true);
                    clipIntent.putExtra("notify", true);
                    mainHandler.post(() -> new PcClipboardReceiver().onReceive(appCtx, clipIntent));
                }
                sendSimpleResponse(out, 200, "OK", "application/json; charset=utf-8", "{\"ok\":true}");
                return;
            }

            if ("GET".equals(method) && "/api/clipboard".equals(path)) {
                TransferStore.touchPcActivity(appCtx);
                String clip = readClipboardSafe();
                String json = "{\"ok\":true,\"text\":\"" + escJson(clip) + "\"}";
                sendSimpleResponse(out, 200, "OK", "application/json; charset=utf-8", json);
                return;
            }

            if ("POST".equals(method) && "/api/open-url".equals(path)) {
                TransferStore.touchPcActivity(appCtx);
                String body = readBodyUtf8(in, contentLength, 16 * 1024);
                String url = body == null ? "" : body.trim();
                boolean opened = false;
                if (!url.isEmpty()) {
                    String norm = PcClipboardReceiver.normalizeUrlOrNull(url);
                    String target = (norm != null) ? norm : (url.startsWith("http") ? url : "https://" + url);
                    mainHandler.post(() -> {
                        try {
                            Intent i = new Intent(Intent.ACTION_VIEW, Uri.parse(target));
                            i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                            appCtx.startActivity(i);
                        } catch (Exception ignored) {}
                    });
                    opened = true;
                }
                sendSimpleResponse(out, 200, "OK", "application/json; charset=utf-8", "{\"ok\":" + opened + "}");
                return;
            }

            sendSimpleResponse(out, 404, "Not Found", "application/json", "{\"error\":\"not_found\"}");
        } catch (Exception ignored) {
        }
    }

    private void handleIncomingUpload(
            BufferedInputStream in,
            BufferedOutputStream out,
            Map<String, String> headers,
            long contentLength
    ) throws IOException {
        String rawName = decodeHeader(headers.get("x-file-name"), "archivo_" + System.currentTimeMillis() + ".bin");
        String safeName = sanitizeFilename(rawName);
        String te = headers.get("transfer-encoding");
        boolean isChunked = (te != null && te.toLowerCase(Locale.US).contains("chunked"));
        long total = contentLength;
        if (total < 0) {
            try {
                String s = headers.get("x-file-size");
                if (s != null) total = Long.parseLong(s.trim());
            } catch (Exception ignored) {}
        }

        long startMs = SystemClock.elapsedRealtime();
        Uri savedUri = null;
        File savedFile = null;
        OutputStream fileOut = null;

        try {
            if (Build.VERSION.SDK_INT >= 29) {
                ContentValues cv = new ContentValues();
                cv.put(MediaStore.Downloads.DISPLAY_NAME, safeName);
                cv.put(MediaStore.Downloads.MIME_TYPE, guessMime(safeName));
                cv.put(MediaStore.Downloads.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS + "/MonitorCompanero");
                cv.put(MediaStore.Downloads.IS_PENDING, 1);
                ContentResolver cr = appCtx.getContentResolver();
                savedUri = cr.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, cv);
                if (savedUri != null) {
                    OutputStream rawOs = cr.openOutputStream(savedUri);
                    if (rawOs != null) {
                        fileOut = new BufferedOutputStream(rawOs, 65536);
                    }
                }
            }
            if (fileOut == null) {
                File dir = new File(
                        Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS),
                        "MonitorCompanero"
                );
                if (!dir.exists()) dir.mkdirs();
                savedFile = uniqueFile(dir, safeName);
                fileOut = new BufferedOutputStream(new FileOutputStream(savedFile), 65536);
            }

            byte[] buf = new byte[65536];
            long received = 0L;
            long lastUiUpdate = 0L;
            boolean chunkedDone = !isChunked;
            TransferStore.setActiveTransfer(appCtx, new TransferStore.ActiveTransfer(
                    true, "RX", safeName, 0, Math.max(0L, total), 0.0, 1, 1
            ));

            if (isChunked) {
                while (true) {
                    String sizeLine = readAsciiLine(in);
                    if (sizeLine == null) break;
                    int semi = sizeLine.indexOf(';');
                    String hex = (semi >= 0 ? sizeLine.substring(0, semi) : sizeLine).trim();
                    long chunkRem = Long.parseLong(hex, 16);
                    if (chunkRem == 0L) {
                        readAsciiLine(in);
                        chunkedDone = true;
                        break;
                    }
                    while (chunkRem > 0L) {
                        int toRead = (int) Math.min(buf.length, chunkRem);
                        int r = in.read(buf, 0, toRead);
                        if (r == -1) throw new IOException(I18n.tr("Connection closed mid-block", "Conexión cerrada a mitad de bloque"));
                        if (r > 0) {
                            fileOut.write(buf, 0, r);
                            received += r;
                            chunkRem -= r;
                            long now = SystemClock.elapsedRealtime();
                            if (now - lastUiUpdate >= 180) {
                                double sec = Math.max(0.05, (now - startMs) / 1000.0);
                                double mbps = (received / (1024.0 * 1024.0)) / sec;
                                TransferStore.setActiveTransfer(appCtx, new TransferStore.ActiveTransfer(
                                        true, "RX", safeName, received, Math.max(0L, total), mbps, 1, 1
                                ));
                                lastUiUpdate = now;
                            }
                        }
                    }
                    readAsciiLine(in); // CRLF tras chunk
                }
            } else {
                while (total < 0 || received < total) {
                    int toRead = buf.length;
                    if (total >= 0) {
                        long rem = total - received;
                        if (rem <= 0) break;
                        if (rem < toRead) toRead = (int) rem;
                    }
                    int r = in.read(buf, 0, toRead);
                    if (r == -1) break;
                    if (r > 0) {
                        fileOut.write(buf, 0, r);
                        received += r;
                        long now = SystemClock.elapsedRealtime();
                        if (now - lastUiUpdate >= 180) {
                            double sec = Math.max(0.05, (now - startMs) / 1000.0);
                            double mbps = (received / (1024.0 * 1024.0)) / sec;
                            TransferStore.setActiveTransfer(appCtx, new TransferStore.ActiveTransfer(
                                    true, "RX", safeName, received, Math.max(0L, total), mbps, 1, 1
                            ));
                            lastUiUpdate = now;
                        }
                    }
                }
            }
            fileOut.flush();
            fileOut.close();
            fileOut = null;

            boolean complete = chunkedDone && (isChunked || total < 0 || received == total);
            double sec = Math.max(0.05, (SystemClock.elapsedRealtime() - startMs) / 1000.0);
            double mbps = (received / (1024.0 * 1024.0)) / sec;
            TransferStore.setActiveTransfer(appCtx, TransferStore.ActiveTransfer.idle());

            if (!complete) {
                cleanupIncompleteUpload(savedUri, savedFile);
                String err = "Transferencia incompleta (" + TransferStore.formatSize(received)
                        + " / " + TransferStore.formatSize(Math.max(0L, total)) + ")";
                TransferStore.addHistory(appCtx, "RX", safeName, received, mbps, "", "", false, err);
                sendSimpleResponse(out, 400, "Bad Request", "application/json; charset=utf-8",
                        "{\"ok\":false,\"bytes\":" + received + ",\"error\":\"" + escJson(err) + "\"}");
                return;
            }

            if (savedUri != null && Build.VERSION.SDK_INT >= 29) {
                ContentValues done = new ContentValues();
                done.put(MediaStore.Downloads.IS_PENDING, 0);
                appCtx.getContentResolver().update(savedUri, done, null, null);
            }

            TransferStore.addHistory(
                    appCtx,
                    "RX",
                    safeName,
                    received,
                    mbps,
                    savedUri != null ? savedUri.toString() : "",
                    savedFile != null ? savedFile.getAbsolutePath() : (I18n.tr("Downloads/MonitorCompanero/", "Descargas/MonitorCompanero/") + safeName),
                    true,
                    I18n.tr("Received in Downloads/MonitorCompanero", "Recibido en Descargas/MonitorCompanero")
            );

            String resp = "{\"ok\":true,\"savedName\":\"" + escJson(safeName) + "\",\"bytes\":" + received + "}";
            sendSimpleResponse(out, 200, "OK", "application/json; charset=utf-8", resp);
        } catch (Exception e) {
            if (fileOut != null) {
                try { fileOut.close(); } catch (Exception ignored) {}
            }
            cleanupIncompleteUpload(savedUri, savedFile);
            TransferStore.setActiveTransfer(appCtx, TransferStore.ActiveTransfer.idle());
            TransferStore.addHistory(appCtx, "RX", safeName, 0, 0.0, "", "", false, "Error: " + e.getMessage());
            sendSimpleResponse(out, 500, "Error", "application/json", "{\"ok\":false,\"error\":\"" + escJson(String.valueOf(e.getMessage())) + "\"}");
        }
    }

    private void cleanupIncompleteUpload(Uri savedUri, File savedFile) {
        try {
            if (savedUri != null) {
                appCtx.getContentResolver().delete(savedUri, null, null);
            }
        } catch (Exception ignored) {}
        try {
            if (savedFile != null && savedFile.exists()) {
                savedFile.delete();
            }
        } catch (Exception ignored) {}
    }

    private void handleOutgoingDownload(BufferedOutputStream out, String id) throws IOException {
        if (id == null || id.isEmpty()) {
            sendSimpleResponse(out, 400, "Bad Request", "application/json", "{\"error\":\"missing_id\"}");
            return;
        }
        String fileName = I18n.tr("file.bin", "archivo.bin");
        long size = -1L;
        InputStream src = null;
        try {
            if (id.startsWith("apk:")) {
                String pkg = id.substring(4);
                PackageManager pm = appCtx.getPackageManager();
                ApplicationInfo ai = pm.getApplicationInfo(pkg, 0);
                File apk = new File(ai.sourceDir);
                if (!apk.exists()) {
                    sendSimpleResponse(out, 404, "Not Found", "application/json", "{\"error\":\"apk_not_found\"}");
                    return;
                }
                CharSequence label = pm.getApplicationLabel(ai);
                fileName = sanitizeFilename((label != null ? label.toString() : pkg) + ".apk");
                size = apk.length();
                src = new FileInputStream(apk);
            } else if (id.startsWith("dl:")) {
                String name = URLDecoder.decode(id.substring(3), "UTF-8");
                File dir = new File(
                        Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS),
                        "MonitorCompanero"
                );
                File f = new File(dir, sanitizeFilename(name));
                if (f.exists() && f.isFile()) {
                    fileName = f.getName();
                    size = f.length();
                    src = new FileInputStream(f);
                }
            } else if (id.startsWith("ms:")) {
                long rowId = Long.parseLong(id.substring(3));
                Uri uri = Uri.withAppendedPath(MediaStore.Downloads.EXTERNAL_CONTENT_URI, String.valueOf(rowId));
                fileName = queryDisplayName(uri);
                size = queryFileSize(uri);
                src = appCtx.getContentResolver().openInputStream(uri);
            } else {
                TransferStore.SharedItem item = TransferStore.findStagedItem(id);
                if (item != null) {
                    fileName = item.name;
                    size = item.size;
                    if (item.uriString != null && !item.uriString.isEmpty()) {
                        src = appCtx.getContentResolver().openInputStream(Uri.parse(item.uriString));
                    } else if (item.filePath != null && !item.filePath.isEmpty()) {
                        src = new FileInputStream(new File(item.filePath));
                    }
                }
            }

            if (src == null) {
                sendSimpleResponse(out, 404, "Not Found", "application/json", "{\"error\":\"file_not_found\"}");
                return;
            }

            String encName = URLEncoder.encode(fileName, "UTF-8").replace("+", "%20");
            StringBuilder hdr = new StringBuilder();
            hdr.append("HTTP/1.1 200 OK\r\n");
            hdr.append("Content-Type: application/octet-stream\r\n");
            hdr.append("Content-Disposition: attachment; filename=\"").append(fileName.replace("\"", "")).append("\"; filename*=UTF-8''").append(encName).append("\r\n");
            hdr.append("Access-Control-Allow-Origin: *\r\n");
            if (size >= 0) {
                hdr.append("Content-Length: ").append(size).append("\r\n");
            }
            hdr.append("Connection: close\r\n\r\n");
            out.write(hdr.toString().getBytes(StandardCharsets.US_ASCII));

            byte[] buf = new byte[65536];
            long sent = 0L;
            long startMs = SystemClock.elapsedRealtime();
            long lastUi = 0L;
            TransferStore.setActiveTransfer(appCtx, new TransferStore.ActiveTransfer(true, "TX", fileName, 0, size, 0.0, 1, 1));
            int r;
            while ((r = src.read(buf)) != -1) {
                if (r == 0) continue;
                out.write(buf, 0, r);
                sent += r;
                long now = SystemClock.elapsedRealtime();
                if (now - lastUi >= 200) {
                    double sec = Math.max(0.05, (now - startMs) / 1000.0);
                    double mbps = (sent / (1024.0 * 1024.0)) / sec;
                    TransferStore.setActiveTransfer(appCtx, new TransferStore.ActiveTransfer(true, "TX", fileName, sent, size, mbps, 1, 1));
                    lastUi = now;
                }
            }
            out.flush();
            double sec = Math.max(0.05, (SystemClock.elapsedRealtime() - startMs) / 1000.0);
            double mbps = (sent / (1024.0 * 1024.0)) / sec;
            TransferStore.setActiveTransfer(appCtx, TransferStore.ActiveTransfer.idle());
            TransferStore.addHistory(appCtx, "TX", fileName, sent, mbps, "", "", true, I18n.tr("Downloaded by PC", "Descargado por PC"));
        } catch (Exception e) {
            TransferStore.setActiveTransfer(appCtx, TransferStore.ActiveTransfer.idle());
        } finally {
            if (src != null) {
                try { src.close(); } catch (Exception ignored) {}
            }
        }
    }

    // ==================== DESCUBRIMIENTO UDP (:45678) ====================

    private void startUdpDiscoveryThreads() {
        Thread listener = new Thread(() -> {
            try {
                udpSocket = new DatagramSocket(null);
                udpSocket.setReuseAddress(true);
                udpSocket.setBroadcast(true);
                udpSocket.bind(new java.net.InetSocketAddress(TransferStore.DISCOVERY_UDP_PORT));
                byte[] buf = new byte[1024];
                while (running.get()) {
                    try {
                        DatagramPacket pkt = new DatagramPacket(buf, buf.length);
                        udpSocket.receive(pkt);
                        String msg = new String(pkt.getData(), pkt.getOffset(), pkt.getLength(), StandardCharsets.UTF_8).trim();
                        if (msg.startsWith("MT_PC|v1|")) {
                            String[] parts = msg.split("\\|");
                            if (parts.length >= 6) {
                                String pcName = parts[2];
                                String pcIp = parts[3];
                                if (pcIp.isEmpty() || "0.0.0.0".equals(pcIp)) {
                                    pcIp = pkt.getAddress().getHostAddress();
                                }
                                int pcPort = TransferStore.PC_HTTP_PORT;
                                try { pcPort = Integer.parseInt(parts[4]); } catch (Exception ignored) {}
                                String pcPin = parts[5];
                                TransferStore.recordDiscoveredPc(appCtx, pcName, pcIp, pcPort, pcPin);
                                // Responder directamente a la PC para descubrimiento instantáneo (<1s)
                                sendPhoneBeaconUnicast(pkt.getAddress(), TransferStore.DISCOVERY_UDP_PORT);
                            }
                        }
                    } catch (Exception e) {
                        if (!running.get()) break;
                    }
                }
            } catch (Exception ignored) {}
        }, "CompanionUdpListener");
        listener.setDaemon(true);
        listener.start();

        Thread broadcaster = new Thread(() -> {
            while (running.get()) {
                broadcastPhoneBeacon();
                try {
                    Thread.sleep(2500L);
                } catch (InterruptedException e) {
                    break;
                }
            }
        }, "CompanionUdpBroadcaster");
        broadcaster.setDaemon(true);
        broadcaster.start();
    }

    private String buildPhoneBeaconPayload() {
        String ip = MonitorForegroundService.getWifiIpv4();
        if (ip == null || ip.startsWith(I18n.tr("No ", "Sin "))) ip = "";
        String pin = TransferStore.getOrCreatePin(appCtx);
        Intent bat = appCtx.registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        int pct = 0;
        int temp10 = 0;
        if (bat != null) {
            int l = bat.getIntExtra(BatteryManager.EXTRA_LEVEL, -1);
            int sc = bat.getIntExtra(BatteryManager.EXTRA_SCALE, 100);
            if (l >= 0 && sc > 0) pct = (l * 100) / sc;
            temp10 = bat.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0);
        }
        ActivityManager am = (ActivityManager) appCtx.getSystemService(Context.ACTIVITY_SERVICE);
        int ramPct = 0;
        if (am != null) {
            ActivityManager.MemoryInfo mi = new ActivityManager.MemoryInfo();
            am.getMemoryInfo(mi);
            if (mi.totalMem > 0) {
                ramPct = (int) (((mi.totalMem - mi.availMem) * 100L) / mi.totalMem);
            }
        }
        String devName = cleanBeaconField(Build.MODEL);
        String brandModel = cleanBeaconField(Build.BRAND + " " + Build.MODEL);
        String ver = cleanBeaconField(Build.VERSION.RELEASE);
        return "MT_PHONE|v1|" + devName + "|" + brandModel + "|" + ver + "|" + ip + "|"
                + TransferStore.PHONE_HTTP_PORT + "|" + pin + "|" + pct + "|" + temp10 + "|" + ramPct;
    }

    private void broadcastPhoneBeacon() {
        try {
            byte[] data = buildPhoneBeaconPayload().getBytes(StandardCharsets.UTF_8);
            try (DatagramSocket sock = new DatagramSocket()) {
                sock.setBroadcast(true);
                try {
                    InetAddress bcast = InetAddress.getByName("255.255.255.255");
                    sock.send(new DatagramPacket(data, data.length, bcast, TransferStore.DISCOVERY_UDP_PORT));
                } catch (Exception ignored) {}

                Enumeration<NetworkInterface> ifaces = NetworkInterface.getNetworkInterfaces();
                if (ifaces != null) {
                    while (ifaces.hasMoreElements()) {
                        NetworkInterface nif = ifaces.nextElement();
                        if (!nif.isUp() || nif.isLoopback()) continue;
                        for (InterfaceAddress ia : nif.getInterfaceAddresses()) {
                            InetAddress b = ia.getBroadcast();
                            if (b != null) {
                                try {
                                    sock.send(new DatagramPacket(data, data.length, b, TransferStore.DISCOVERY_UDP_PORT));
                                } catch (Exception ignored) {}
                            }
                        }
                    }
                }
            }
        } catch (Exception ignored) {}
    }

    private void sendPhoneBeaconUnicast(InetAddress target, int port) {
        try {
            byte[] data = buildPhoneBeaconPayload().getBytes(StandardCharsets.UTF_8);
            try (DatagramSocket sock = new DatagramSocket()) {
                sock.send(new DatagramPacket(data, data.length, target, port));
            }
        } catch (Exception ignored) {}
    }

    // ==================== CLIENTE MÓVIL -> PC ====================

    public void pairWithPcAsync(String pcIp, int pcPort, String pcPin, String pcName, PairCallback cb) {
        httpPool.execute(() -> {
            String ip = (pcIp == null) ? "" : pcIp.trim();
            int port = (pcPort > 0) ? pcPort : TransferStore.PC_HTTP_PORT;
            if (ip.isEmpty()) {
                postPairCallback(cb, false, I18n.tr("PC IP address is empty.", "IP de PC vacía."));
                return;
            }
            HttpURLConnection conn = null;
            try {
                URL url = new URL("http://" + ip + ":" + port + "/api/pair");
                conn = (HttpURLConnection) url.openConnection();
                conn.setRequestMethod("POST");
                conn.setConnectTimeout(4500);
                conn.setReadTimeout(4500);
                conn.setDoOutput(true);
                String myIp = MonitorForegroundService.getWifiIpv4();
                if (myIp == null || myIp.startsWith(I18n.tr("No ", "Sin "))) myIp = "";
                conn.setRequestProperty("X-Phone-Name", URLEncoder.encode(Build.MODEL, "UTF-8"));
                conn.setRequestProperty("X-Phone-Model", URLEncoder.encode(Build.BRAND + " " + Build.MODEL, "UTF-8"));
                conn.setRequestProperty("X-Phone-Ip", myIp);
                conn.setRequestProperty("X-Phone-Port", String.valueOf(TransferStore.PHONE_HTTP_PORT));
                conn.setRequestProperty("X-Phone-Pin", TransferStore.getOrCreatePin(appCtx));
                if (pcPin != null && !pcPin.isEmpty()) {
                    conn.setRequestProperty("X-Pin", pcPin.trim());
                }
                conn.getOutputStream().write(new byte[0]);
                int code = conn.getResponseCode();
                if (code == 200) {
                    String body = readStreamShort(conn.getInputStream());
                    String resolvedName = extractJsonString(body, "pcName");
                    if (resolvedName.isEmpty()) resolvedName = (pcName != null && !pcName.isEmpty()) ? pcName : ("PC (" + ip + ")");
                    TransferStore.setPairedPc(appCtx, resolvedName, ip, port, pcPin);
                    MonitorAppWidget.updateAllWidgets(appCtx);
                    postPairCallback(cb, true, I18n.tr("Connected to ", "Conectado a ") + resolvedName + I18n.tr(" (Wi-Fi Direct)", " (Wi-Fi Directo)"));
                } else {
                    postPairCallback(cb, false, I18n.tr("PC responded HTTP ", "PC respondió HTTP ") + code);
                }
            } catch (Exception e) {
                postPairCallback(cb, false, I18n.tr("Could not connect to ", "No se pudo conectar a ") + ip + ":" + port + " (" + e.getMessage() + ")");
            } finally {
                if (conn != null) conn.disconnect();
            }
        });
    }

    public void sendUrisToPcAsync(List<Uri> uris, String category) {
        if (uris == null || uris.isEmpty()) return;
        final List<Uri> copy = new ArrayList<>(uris);
        transferPool.execute(() -> {
            String pcIp = TransferStore.getPairedPcIp();
            int pcPort = TransferStore.getPairedPcPort();
            if (!TransferStore.isPcConnected() || pcIp.isEmpty()) {
                // Si hay exactamente 1 PC descubierta, intentar conectar automáticamente
                List<TransferStore.DiscoveredPc> pcs = TransferStore.getDiscoveredPcs();
                if (!pcs.isEmpty()) {
                    TransferStore.DiscoveredPc first = pcs.get(0);
                    pcIp = first.ip;
                    pcPort = first.port;
                    TransferStore.setPairedPc(appCtx, first.name, first.ip, first.port, first.pin);
                } else {
                    TransferStore.addHistory(appCtx, "TX", copy.size() + I18n.tr(" file(s)", " archivo(s)"), 0, 0.0, "", "", false, I18n.tr("Connect to PC first", "Conecta primero con la PC"));
                    return;
                }
            }
            int totalFiles = copy.size();
            for (int idx = 0; idx < totalFiles; idx++) {
                Uri uri = copy.get(idx);
                String name = sanitizeFilename(queryDisplayName(uri));
                long size = queryFileSize(uri);
                try (InputStream is = appCtx.getContentResolver().openInputStream(uri)) {
                    if (is == null) {
                        TransferStore.addHistory(appCtx, "TX", name, 0, 0.0, "", "", false, I18n.tr("Could not read file", "No se pudo leer el archivo"));
                        continue;
                    }
                    streamToPc(pcIp, pcPort, name, size, category, is, idx + 1, totalFiles);
                } catch (Exception e) {
                    TransferStore.setActiveTransfer(appCtx, TransferStore.ActiveTransfer.idle());
                    TransferStore.addHistory(appCtx, "TX", name, 0, 0.0, "", "", false, "Error: " + e.getMessage());
                }
            }
        });
    }

    public void sendLocalFilesToPcAsync(List<File> files, List<String> displayNames, String category) {
        if (files == null || files.isEmpty()) return;
        final List<File> fCopy = new ArrayList<>(files);
        final List<String> nCopy = (displayNames != null) ? new ArrayList<>(displayNames) : Collections.emptyList();
        transferPool.execute(() -> {
            String pcIp = TransferStore.getPairedPcIp();
            int pcPort = TransferStore.getPairedPcPort();
            if (!TransferStore.isPcConnected() || pcIp.isEmpty()) {
                List<TransferStore.DiscoveredPc> pcs = TransferStore.getDiscoveredPcs();
                if (!pcs.isEmpty()) {
                    TransferStore.DiscoveredPc first = pcs.get(0);
                    pcIp = first.ip;
                    pcPort = first.port;
                    TransferStore.setPairedPc(appCtx, first.name, first.ip, first.port, first.pin);
                } else {
                    TransferStore.addHistory(appCtx, "TX", fCopy.size() + " APK(s)", 0, 0.0, "", "", false, I18n.tr("Connect to PC first", "Conecta primero con la PC"));
                    return;
                }
            }
            int totalFiles = fCopy.size();
            for (int idx = 0; idx < totalFiles; idx++) {
                File f = fCopy.get(idx);
                String name = (idx < nCopy.size() && !nCopy.get(idx).isEmpty()) ? sanitizeFilename(nCopy.get(idx)) : sanitizeFilename(f.getName());
                try (InputStream is = new FileInputStream(f)) {
                    streamToPc(pcIp, pcPort, name, f.length(), category, is, idx + 1, totalFiles);
                } catch (Exception e) {
                    TransferStore.setActiveTransfer(appCtx, TransferStore.ActiveTransfer.idle());
                    TransferStore.addHistory(appCtx, "TX", name, 0, 0.0, "", "", false, "Error: " + e.getMessage());
                }
            }
        });
    }

    private void streamToPc(
            String pcIp,
            int pcPort,
            String fileName,
            long fileSize,
            String category,
            InputStream src,
            int queueIdx,
            int queueTotal
    ) throws IOException {
        HttpURLConnection conn = null;
        long startMs = SystemClock.elapsedRealtime();
        long sent = 0L;
        try {
            URL url = new URL("http://" + pcIp + ":" + pcPort + "/api/upload");
            conn = (HttpURLConnection) url.openConnection();
            conn.setRequestMethod("POST");
            conn.setConnectTimeout(8000);
            conn.setReadTimeout(120000);
            conn.setDoOutput(true);
            conn.setRequestProperty("Connection", "close");
            if (fileSize > 0) {
                conn.setFixedLengthStreamingMode(fileSize);
            } else {
                conn.setChunkedStreamingMode(65536);
            }
            conn.setRequestProperty("Content-Type", "application/octet-stream");
            conn.setRequestProperty("X-File-Name", URLEncoder.encode(fileName, "UTF-8").replace("+", "%20"));
            conn.setRequestProperty("X-File-Size", String.valueOf(Math.max(0L, fileSize)));
            conn.setRequestProperty("X-Category", category == null ? I18n.tr("File", "Archivo") : category);
            conn.setRequestProperty("X-Phone-Name", URLEncoder.encode(Build.MODEL, "UTF-8").replace("+", "%20"));
            String pcPin = TransferStore.getPairedPcPin();
            if (!pcPin.isEmpty()) {
                conn.setRequestProperty("X-Pin", pcPin);
            }

            TransferStore.setActiveTransfer(appCtx, new TransferStore.ActiveTransfer(
                    true, "TX", fileName, 0, fileSize, 0.0, queueIdx, queueTotal
            ));

            byte[] buf = new byte[65536];
            long lastUi = 0L;
            try (OutputStream os = new BufferedOutputStream(conn.getOutputStream(), 65536)) {
                int r;
                while ((r = src.read(buf)) != -1) {
                    if (r == 0) continue;
                    os.write(buf, 0, r);
                    sent += r;
                    long now = SystemClock.elapsedRealtime();
                    if (now - lastUi >= 160) {
                        double sec = Math.max(0.05, (now - startMs) / 1000.0);
                        double mbps = (sent / (1024.0 * 1024.0)) / sec;
                        TransferStore.setActiveTransfer(appCtx, new TransferStore.ActiveTransfer(
                                true, "TX", fileName, sent, fileSize, mbps, queueIdx, queueTotal
                        ));
                        lastUi = now;
                    }
                }
                os.flush();
            }

            int code = conn.getResponseCode();
            String respBody = "";
            try {
                InputStream respIn = (code >= 200 && code < 400) ? conn.getInputStream() : conn.getErrorStream();
                respBody = readStreamShort(respIn);
            } catch (Exception ignored) {}
            double sec = Math.max(0.05, (SystemClock.elapsedRealtime() - startMs) / 1000.0);
            double mbps = (sent / (1024.0 * 1024.0)) / sec;
            TransferStore.setActiveTransfer(appCtx, TransferStore.ActiveTransfer.idle());
            long pcBytes = extractJsonLong(respBody, "bytes", -1L);
            boolean verified = (code == 200) && (pcBytes < 0 || pcBytes == sent);
            if (verified) {
                TransferStore.touchPcActivity(appCtx);
                TransferStore.addHistory(appCtx, "TX", fileName, sent, mbps, "", "", true, I18n.tr("Sent to", "Enviado a ") + TransferStore.getPairedPcName());
            } else {
                String why = (pcBytes >= 0 && pcBytes != sent)
                        ? (I18n.tr("PC received", "PC recibió ") + TransferStore.formatSize(pcBytes) + " de " + TransferStore.formatSize(sent))
                        : (I18n.tr("PC responded HTTP", "PC respondió HTTP ") + code);
                TransferStore.addHistory(appCtx, "TX", fileName, sent, mbps, "", "", false, why);
            }
        } finally {
            if (conn != null) conn.disconnect();
        }
    }

    // ==================== TELEMETRÍA & ARCHIVOS JSON ====================

    private String buildInfoJson() {
        String ip = MonitorForegroundService.getWifiIpv4();
        if (ip == null) ip = "";
        return "{"
                + "\"ok\":true,"
                + "\"deviceName\":\"" + escJson(Build.MODEL) + "\","
                + "\"brand\":\"" + escJson(Build.BRAND) + "\","
                + "\"model\":\"" + escJson(Build.MODEL) + "\","
                + "\"androidVersion\":\"" + escJson(Build.VERSION.RELEASE) + "\","
                + "\"sdk\":" + Build.VERSION.SDK_INT + ","
                + "\"ip\":\"" + escJson(ip) + "\","
                + "\"port\":" + TransferStore.PHONE_HTTP_PORT + ","
                + "\"pin\":\"" + escJson(TransferStore.getOrCreatePin(appCtx)) + "\","
                + "\"version\":\"0.5.0-beta\""
                + "}";
    }

    private String buildTelemetryJson() {
        Intent bat = appCtx.registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        int level = 0;
        float tempC = 0f;
        int voltageMv = 0;
        boolean charging = false;
        String chargeStatus = I18n.tr("Discharging", "Descargando");
        if (bat != null) {
            int l = bat.getIntExtra(BatteryManager.EXTRA_LEVEL, -1);
            int s = bat.getIntExtra(BatteryManager.EXTRA_SCALE, 100);
            if (l >= 0 && s > 0) level = (l * 100) / s;
            tempC = bat.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0) / 10.0f;
            voltageMv = bat.getIntExtra(BatteryManager.EXTRA_VOLTAGE, 0);
            int st = bat.getIntExtra(BatteryManager.EXTRA_STATUS, -1);
            int plugged = bat.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0);
            charging = (st == BatteryManager.BATTERY_STATUS_CHARGING
                    || (st == BatteryManager.BATTERY_STATUS_FULL && plugged != 0));
            if (st == BatteryManager.BATTERY_STATUS_FULL) chargeStatus = I18n.tr("Full", "Completa");
            else if (st == BatteryManager.BATTERY_STATUS_CHARGING) chargeStatus = I18n.tr("Charging", "Cargando");
        }
        double currentMa = 0.0;
        double watts = 0.0;
        try {
            BatteryManager bm = (BatteryManager) appCtx.getSystemService(Context.BATTERY_SERVICE);
            if (bm != null) {
                int nowUa = bm.getIntProperty(BatteryManager.BATTERY_PROPERTY_CURRENT_NOW);
                if (nowUa != Integer.MIN_VALUE && nowUa != 0) {
                    currentMa = Math.abs(nowUa) > 10000 ? (nowUa / 1000.0) : (double) nowUa;
                    watts = Math.abs((voltageMv / 1000.0) * (currentMa / 1000.0));
                }
            }
        } catch (Exception ignored) {}

        ActivityManager am = (ActivityManager) appCtx.getSystemService(Context.ACTIVITY_SERVICE);
        double ramUsedMb = 0.0;
        double ramTotalMb = 0.0;
        if (am != null) {
            ActivityManager.MemoryInfo mi = new ActivityManager.MemoryInfo();
            am.getMemoryInfo(mi);
            ramTotalMb = mi.totalMem / (1024.0 * 1024.0);
            ramUsedMb = (mi.totalMem - mi.availMem) / (1024.0 * 1024.0);
        }

        double storTotalGb = 0.0;
        double storUsedGb = 0.0;
        try {
            StatFs sf = new StatFs(Environment.getDataDirectory().getPath());
            long tot = sf.getTotalBytes();
            long avail = sf.getAvailableBytes();
            storTotalGb = tot / (1024.0 * 1024.0 * 1024.0);
            storUsedGb = (tot - avail) / (1024.0 * 1024.0 * 1024.0);
        } catch (Exception ignored) {}

        // Net speed delta
        long nowMs = SystemClock.elapsedRealtime();
        long rx = TrafficStats.getTotalRxBytes();
        long tx = TrafficStats.getTotalTxBytes();
        if (rx >= 0 && tx >= 0) {
            if (lastNetSampleMs > 0 && nowMs > lastNetSampleMs) {
                double dt = (nowMs - lastNetSampleMs) / 1000.0;
                lastNetRxKbs = Math.max(0.0, (rx - lastNetRxBytes) / 1024.0 / dt);
                lastNetTxKbs = Math.max(0.0, (tx - lastNetTxBytes) / 1024.0 / dt);
            }
            lastNetRxBytes = rx;
            lastNetTxBytes = tx;
            lastNetSampleMs = nowMs;
        }

        String wifiIp = MonitorForegroundService.getWifiIpv4();
        if (wifiIp == null) wifiIp = "";
        int rssi = 0;
        try {
            WifiManager wm = (WifiManager) appCtx.getApplicationContext().getSystemService(Context.WIFI_SERVICE);
            if (wm != null) {
                WifiInfo wi = wm.getConnectionInfo();
                if (wi != null) rssi = wi.getRssi();
            }
        } catch (Exception ignored) {}

        String screenRes = "--";
        float hz = 60f;
        try {
            WindowManager win = (WindowManager) appCtx.getSystemService(Context.WINDOW_SERVICE);
            if (win != null) {
                Display d = win.getDefaultDisplay();
                DisplayMetrics dm = new DisplayMetrics();
                d.getRealMetrics(dm);
                screenRes = dm.widthPixels + "x" + dm.heightPixels;
                hz = d.getRefreshRate();
            }
        } catch (Exception ignored) {}

        String soc = Build.VERSION.SDK_INT >= 31 && Build.SOC_MODEL != null && !Build.SOC_MODEL.isEmpty()
                ? Build.SOC_MODEL
                : Build.HARDWARE;
        int cores = Runtime.getRuntime().availableProcessors();
        long uptimeSecs = SystemClock.elapsedRealtime() / 1000L;

        return String.format(Locale.US,
                "{\"model\":\"%s\",\"brand\":\"%s\",\"device\":\"%s\",\"androidVersion\":\"%s\",\"sdk\":%d,"
                        + "\"soc\":\"%s\",\"abi\":\"%s\",\"cpuCores\":%d,"
                        + "\"batteryPct\":%d,\"tempC\":%.1f,\"voltageMv\":%d,\"currentMa\":%.1f,\"watts\":%.2f,"
                        + "\"charging\":%b,\"chargeStatus\":\"%s\","
                        + "\"ramUsedMb\":%.1f,\"ramTotalMb\":%.1f,"
                        + "\"storageUsedGb\":%.2f,\"storageTotalGb\":%.2f,"
                        + "\"wifiIp\":\"%s\",\"wifiRssi\":%d,"
                        + "\"netRxKbs\":%.1f,\"netTxKbs\":%.1f,"
                        + "\"screenRes\":\"%s\",\"refreshHz\":%.1f,\"uptimeSecs\":%d}",
                escJson(Build.MODEL),
                escJson(Build.BRAND),
                escJson(Build.DEVICE),
                escJson(Build.VERSION.RELEASE),
                Build.VERSION.SDK_INT,
                escJson(soc),
                escJson(Build.SUPPORTED_ABIS.length > 0 ? Build.SUPPORTED_ABIS[0] : "arm64-v8a"),
                cores,
                level,
                tempC,
                voltageMv,
                currentMa,
                watts,
                charging,
                escJson(chargeStatus),
                ramUsedMb,
                ramTotalMb,
                storUsedGb,
                storTotalGb,
                escJson(wifiIp),
                rssi,
                lastNetRxKbs,
                lastNetTxKbs,
                escJson(screenRes),
                hz,
                uptimeSecs
        );
    }

    private String buildSharedFilesJson() {
        StringBuilder sb = new StringBuilder();
        sb.append('[');
        boolean first = true;

        // 1. Archivos recibidos/guardados en Descargas/MonitorCompanero
        if (Build.VERSION.SDK_INT >= 29) {
            String[] proj = {MediaStore.Downloads._ID, MediaStore.Downloads.DISPLAY_NAME, MediaStore.Downloads.SIZE, MediaStore.Downloads.DATE_MODIFIED};
            String sel = MediaStore.Downloads.RELATIVE_PATH + " LIKE ?";
            String[] args = {"%MonitorCompanero%"};
            try (Cursor c = appCtx.getContentResolver().query(
                    MediaStore.Downloads.EXTERNAL_CONTENT_URI, proj, sel, args, MediaStore.Downloads.DATE_MODIFIED + " DESC"
            )) {
                if (c != null) {
                    int count = 0;
                    while (c.moveToNext() && count < 40) {
                        long rowId = c.getLong(0);
                        String name = c.getString(1);
                        long sz = c.getLong(2);
                        long mod = c.getLong(3) * 1000L;
                        if (!first) sb.append(',');
                        first = false;
                        appendSharedItem(sb, "ms:" + rowId, name, sz, I18n.tr("Downloads", "Descargas"), mod);
                        count++;
                    }
                }
            } catch (Exception ignored) {}
        } else {
            File dir = new File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS), "MonitorCompanero");
            File[] files = dir.listFiles();
            if (files != null) {
                Arrays.sort(files, (a, b) -> Long.compare(b.lastModified(), a.lastModified()));
                for (int i = 0; i < Math.min(files.length, 40); i++) {
                    File f = files[i];
                    if (!f.isFile()) continue;
                    try {
                        if (!first) sb.append(',');
                        first = false;
                        appendSharedItem(sb, "dl:" + URLEncoder.encode(f.getName(), "UTF-8"), f.getName(), f.length(), I18n.tr("Downloads", "Descargas"), f.lastModified());
                    } catch (Exception ignored) {}
                }
            }
        }

        // 2. Apps instaladas de usuario (transferencia Wi-Fi: descargar APK directo al PC sin ADB)
        try {
            PackageManager pm = appCtx.getPackageManager();
            List<ApplicationInfo> apps = pm.getInstalledApplications(0);
            int apkCount = 0;
            for (ApplicationInfo ai : apps) {
                if ((ai.flags & ApplicationInfo.FLAG_SYSTEM) != 0) continue;
                if (ai.sourceDir == null) continue;
                File apk = new File(ai.sourceDir);
                if (!apk.exists()) continue;
                CharSequence lbl = pm.getApplicationLabel(ai);
                String name = (lbl != null ? lbl.toString() : ai.packageName) + ".apk";
                if (!first) sb.append(',');
                first = false;
                appendSharedItem(sb, "apk:" + ai.packageName, name, apk.length(), "App APK", apk.lastModified());
                apkCount++;
                if (apkCount >= 60) break;
            }
        } catch (Exception ignored) {}

        sb.append(']');
        return sb.toString();
    }

    private static void appendSharedItem(StringBuilder sb, String id, String name, long size, String category, long modMs) {
        sb.append("{\"id\":\"").append(escJson(id))
                .append("\",\"name\":\"").append(escJson(name))
                .append("\",\"size\":").append(size)
                .append(",\"category\":\"").append(escJson(category))
                .append("\",\"modifiedMs\":").append(modMs)
                .append('}');
    }

    // ==================== UTILIDADES ====================

    private void postPairCallback(PairCallback cb, boolean ok, String msg) {
        if (cb == null) return;
        mainHandler.post(() -> cb.onResult(ok, msg));
    }

    private String readClipboardSafe() {
        final String[] holder = {""};
        final Object latch = new Object();
        final boolean[] done = {false};
        mainHandler.post(() -> {
            try {
                ClipboardManager cm = (ClipboardManager) appCtx.getSystemService(Context.CLIPBOARD_SERVICE);
                if (cm != null && cm.hasPrimaryClip()) {
                    ClipData cd = cm.getPrimaryClip();
                    if (cd != null && cd.getItemCount() > 0) {
                        CharSequence cs = cd.getItemAt(0).coerceToText(appCtx);
                        if (cs != null) holder[0] = cs.toString();
                    }
                }
            } catch (Exception ignored) {}
            synchronized (latch) {
                done[0] = true;
                latch.notifyAll();
            }
        });
        synchronized (latch) {
            long end = System.currentTimeMillis() + 500;
            while (!done[0] && System.currentTimeMillis() < end) {
                try { latch.wait(200); } catch (InterruptedException ignored) { break; }
            }
        }
        return holder[0];
    }

    private String queryDisplayName(Uri uri) {
        try (Cursor c = appCtx.getContentResolver().query(uri, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                String n = c.getString(0);
                if (n != null && !n.trim().isEmpty()) return n.trim();
            }
        } catch (Exception ignored) {}
        String last = uri.getLastPathSegment();
        if (last != null && !last.isEmpty()) {
            int slash = last.lastIndexOf('/');
            return slash >= 0 ? last.substring(slash + 1) : last;
        }
        return "archivo_" + System.currentTimeMillis();
    }

    private long queryFileSize(Uri uri) {
        try (Cursor c = appCtx.getContentResolver().query(uri, new String[]{OpenableColumns.SIZE}, null, null, null)) {
            if (c != null && c.moveToFirst() && !c.isNull(0)) {
                long sz = c.getLong(0);
                if (sz > 0) return sz;
            }
        } catch (Exception ignored) {}
        try (android.content.res.AssetFileDescriptor afd = appCtx.getContentResolver().openAssetFileDescriptor(uri, "r")) {
            if (afd != null && afd.getLength() > 0) {
                return afd.getLength();
            }
        } catch (Exception ignored) {}
        return -1L;
    }

    private static long extractJsonLong(String json, String key, long fallback) {
        if (json == null) return fallback;
        String needle = "\"" + key + "\":";
        int idx = json.indexOf(needle);
        if (idx < 0) return fallback;
        int start = idx + needle.length();
        while (start < json.length() && json.charAt(start) == ' ') start++;
        int end = start;
        while (end < json.length() && Character.isDigit(json.charAt(end))) end++;
        if (end <= start) return fallback;
        try {
            return Long.parseLong(json.substring(start, end));
        } catch (Exception e) {
            return fallback;
        }
    }

    private static void sendSimpleResponse(BufferedOutputStream out, int code, String status, String contentType, String body) throws IOException {
        byte[] bytes = body.getBytes(StandardCharsets.UTF_8);
        String hdr = "HTTP/1.1 " + code + " " + status + "\r\n"
                + "Content-Type: " + contentType + "\r\n"
                + "Content-Length: " + bytes.length + "\r\n"
                + "Access-Control-Allow-Origin: *\r\n"
                + "Access-Control-Allow-Headers: *\r\n"
                + "Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n"
                + "Connection: close\r\n\r\n";
        out.write(hdr.getBytes(StandardCharsets.US_ASCII));
        out.write(bytes);
        out.flush();
    }

    private static String readAsciiLine(InputStream in) throws IOException {
        ByteArrayOutputStream baos = new ByteArrayOutputStream(128);
        int b;
        while ((b = in.read()) != -1) {
            if (b == '\n') break;
            if (b != '\r') baos.write(b);
            if (baos.size() > 8192) break;
        }
        if (b == -1 && baos.size() == 0) return null;
        return new String(baos.toByteArray(), StandardCharsets.ISO_8859_1);
    }

    private static String readBodyUtf8(InputStream in, long contentLength, int maxBytes) throws IOException {
        if (contentLength <= 0) return "";
        int toRead = (int) Math.min(contentLength, maxBytes);
        byte[] data = new byte[toRead];
        int off = 0;
        while (off < toRead) {
            int r = in.read(data, off, toRead - off);
            if (r <= 0) break;
            off += r;
        }
        return new String(data, 0, off, StandardCharsets.UTF_8);
    }

    private static void drainBody(InputStream in, long contentLength) throws IOException {
        if (contentLength <= 0) return;
        long rem = Math.min(contentLength, 65536);
        byte[] buf = new byte[4096];
        while (rem > 0) {
            int r = in.read(buf, 0, (int) Math.min(buf.length, rem));
            if (r <= 0) break;
            rem -= r;
        }
    }

    private static String readStreamShort(InputStream is) throws IOException {
        if (is == null) return "";
        ByteArrayOutputStream baos = new ByteArrayOutputStream();
        byte[] b = new byte[2048];
        int r;
        while ((r = is.read(b)) > 0 && baos.size() < 65536) {
            baos.write(b, 0, r);
        }
        return new String(baos.toByteArray(), StandardCharsets.UTF_8);
    }

    private static String extractQueryParam(String query, String key) {
        if (query == null || query.isEmpty()) return "";
        for (String pair : query.split("&")) {
            int eq = pair.indexOf('=');
            if (eq > 0 && pair.substring(0, eq).equals(key)) {
                try {
                    return URLDecoder.decode(pair.substring(eq + 1), "UTF-8");
                } catch (Exception e) {
                    return pair.substring(eq + 1);
                }
            }
        }
        return "";
    }

    private static String decodeHeader(String val, String fallback) {
        if (val == null || val.trim().isEmpty()) return fallback;
        try {
            return URLDecoder.decode(val.trim(), "UTF-8");
        } catch (Exception e) {
            return val.trim();
        }
    }

    private static String sanitizeFilename(String raw) {
        if (raw == null || raw.trim().isEmpty()) return "archivo_" + System.currentTimeMillis();
        String s = raw.replace('\\', '/');
        int idx = s.lastIndexOf('/');
        if (idx >= 0) s = s.substring(idx + 1);
        s = s.replaceAll("[<>:\"|?*\\x00-\\x1F]", "_").trim();
        return s.isEmpty() ? ("archivo_" + System.currentTimeMillis()) : s;
    }

    private static File uniqueFile(File dir, String name) {
        File f = new File(dir, name);
        if (!f.exists()) return f;
        int dot = name.lastIndexOf('.');
        String base = dot > 0 ? name.substring(0, dot) : name;
        String ext = dot > 0 ? name.substring(dot) : "";
        for (int i = 1; i < 1000; i++) {
            File cand = new File(dir, base + " (" + i + ")" + ext);
            if (!cand.exists()) return cand;
        }
        return new File(dir, base + "_" + System.currentTimeMillis() + ext);
    }

    private static String guessMime(String name) {
        String lower = name.toLowerCase(Locale.US);
        if (lower.endsWith(".jpg") || lower.endsWith(".jpeg")) return "image/jpeg";
        if (lower.endsWith(".png")) return "image/png";
        if (lower.endsWith(".webp")) return "image/webp";
        if (lower.endsWith(".mp4")) return "video/mp4";
        if (lower.endsWith(".mp3")) return "audio/mpeg";
        if (lower.endsWith(".pdf")) return "application/pdf";
        if (lower.endsWith(".apk")) return "application/vnd.android.package-archive";
        if (lower.endsWith(".zip")) return "application/zip";
        if (lower.endsWith(".txt")) return "text/plain";
        return "application/octet-stream";
    }

    private static String cleanBeaconField(String s) {
        if (s == null) return "";
        return s.replace("|", " ").replace("\n", " ").replace("\r", " ").trim();
    }

    private static String escJson(String s) {
        if (s == null) return "";
        return s.replace("\\", "\\\\")
                .replace("\"", "\\\"")
                .replace("\n", "\\n")
                .replace("\r", "\\r")
                .replace("\t", "\\t");
    }

    private static String extractJsonString(String json, String key) {
        if (json == null) return "";
        String needle = "\"" + key + "\":\"";
        int idx = json.indexOf(needle);
        if (idx < 0) return "";
        int start = idx + needle.length();
        int end = json.indexOf('"', start);
        if (end <= start) return "";
        return json.substring(start, end);
    }
}
