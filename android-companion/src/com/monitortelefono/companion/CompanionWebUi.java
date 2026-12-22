package com.monitortelefono.companion;

public final class CompanionWebUi {

    private CompanionWebUi() {}

    public static String buildHtml(String deviceName, String ip, int port, String pin) {
        String safeName = escHtml(deviceName == null ? "Android" : deviceName);
        String safeIp = escHtml(ip == null ? "0.0.0.0" : ip);
        String safePin = escHtml(pin == null ? "0000" : pin);
        return "<!DOCTYPE html>\n"
                + (I18n.isSpanish() ? "<html lang=\"es\">\n" : "<html lang=\"en\">\n")
                + "<head>\n"
                + "<meta charset=\"UTF-8\">\n"
                + "<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n"
                + I18n.tr("<title>Phone Task Manager Companion · Web Transfer</title>\n", "<title>Phone Task Manager Companion · Transferencia Web</title>\n")
                + "<style>\n"
                + "*{box-sizing:border-box;margin:0;padding:0}\n"
                + "body{background:#090E1A;color:#F1F5FF;font-family:-apple-system,Segoe UI,Roboto,sans-serif;min-height:100vh;padding:20px}\n"
                + ".wrap{max-width:960px;margin:0 auto;display:flex;flex-direction:column;gap:16px}\n"
                + ".hero{background:linear-gradient(135deg,#13213D,#1B2C52);border:1px solid #2A3F6E;border-radius:20px;padding:20px;display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:12px}\n"
                + ".hero h1{font-size:22px;background:linear-gradient(90deg,#00E5A0,#38BDF8);-webkit-background-clip:text;-webkit-text-fill-color:transparent}\n"
                + ".sub{color:#9BB0DC;font-size:13px;margin-top:4px}\n"
                + ".pill{background:#0D172B;border:1px solid #2A4374;padding:8px 14px;border-radius:99px;font-size:13px;font-weight:600;color:#7EE8FA}\n"
                + ".grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:16px}\n"
                + ".card{background:#111B30;border:1px solid #22345A;border-radius:18px;padding:18px}\n"
                + ".card h2{font-size:15px;margin-bottom:12px;color:#E2ECFF;display:flex;justify-content:space-between;align-items:center}\n"
                + ".drop{border:2px dashed #00D084;background:rgba(0,208,132,0.07);border-radius:16px;padding:30px 16px;text-align:center;cursor:pointer;transition:.2s}\n"
                + ".drop.over{background:rgba(0,208,132,0.18);transform:scale(1.01)}\n"
                + ".btn{background:linear-gradient(135deg,#00D084,#0EA5E9);border:none;color:#fff;font-weight:700;padding:10px 16px;border-radius:12px;cursor:pointer;font-size:13px}\n"
                + ".btn.alt{background:linear-gradient(135deg,#6366F1,#A855F7)}\n"
                + ".btn.sm{padding:6px 12px;font-size:12px;border-radius:10px}\n"
                + ".prog{height:12px;background:#0A1120;border-radius:99px;overflow:hidden;margin-top:12px}\n"
                + ".prog-fill{height:100%;width:0;background:linear-gradient(90deg,#00D084,#38BDF8);transition:width .1s}\n"
                + ".stat{font-size:12px;color:#9BB0DC;margin-top:8px}\n"
                + ".row{display:flex;gap:8px;margin-top:10px}\n"
                + "input[type=text]{flex:1;background:#0A1120;border:1px solid #2A3F6E;border-radius:10px;padding:10px 12px;color:#fff;font-size:13px}\n"
                + ".list{display:flex;flex-direction:column;gap:8px;max-height:360px;overflow-y:auto}\n"
                + ".item{background:#0C1426;border:1px solid #1E3156;border-radius:12px;padding:10px 12px;display:flex;justify-content:space-between;align-items:center;gap:10px}\n"
                + ".item .meta{min-width:0;flex:1}\n"
                + ".item .name{font-size:13px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}\n"
                + ".item .sz{font-size:11px;color:#8EA2CC;margin-top:2px}\n"
                + ".dl{background:#2563EB;color:#fff;text-decoration:none;padding:6px 12px;border-radius:10px;font-size:12px;font-weight:700;white-space:nowrap}\n"
                + "</style>\n"
                + "</head>\n"
                + "<body>\n"
                + "<div class=\"wrap\">\n"
                + "  <div class=\"hero\">\n"
                + "    <div>\n"
                + I18n.tr("      <h1>⇄ Phone Task Manager Companion · Web Transfer</h1>\n", "      <h1>⇄ Phone Task Manager Companion · Transferencia Web</h1>\n")
                + "      <div class=\"sub\">" + safeName + " · " + safeIp + ":" + port + " · PIN " + safePin + I18n.tr(" · No Developer Options</div>\n", " · Sin Opciones de Desarrollador</div>\n")
                + "    </div>\n"
                + I18n.tr("    <div class=\"pill\" id=\"telPill\">Loading telemetry...</div>\n", "    <div class=\"pill\" id=\"telPill\">Cargando telemetría...</div>\n")
                + "  </div>\n"
                + "  <div class=\"grid\">\n"
                + "    <div class=\"card\">\n"
                + I18n.tr("      <h2>↑ Send files to mobile</h2>\n", "      <h2>↑ Enviar archivos al móvil</h2>\n")
                + "      <div class=\"drop\" id=\"dropZone\">\n"
                + "        <div style=\"font-size:32px;margin-bottom:8px\">📂</div>\n"
                + I18n.tr("        <div style=\"font-weight:700;margin-bottom:6px\">Drag files here or click</div>\n", "        <div style=\"font-weight:700;margin-bottom:6px\">Arrastra archivos aquí o haz clic</div>\n")
                + I18n.tr("        <div class=\"sub\">Saved directly to Downloads/MonitorCompanero</div>\n", "        <div class=\"sub\">Se guardan directo en Descargas/MonitorCompanero</div>\n")
                + "        <input type=\"file\" id=\"fileInput\" multiple style=\"display:none\">\n"
                + "      </div>\n"
                + "      <div class=\"prog\"><div class=\"prog-fill\" id=\"progFill\"></div></div>\n"
                + I18n.tr("      <div class=\"stat\" id=\"upStat\">Ready to transfer at maximum Wi-Fi speed.</div>\n", "      <div class=\"stat\" id=\"upStat\">Listo para transferir a máxima velocidad Wi-Fi.</div>\n")
                + "      <div class=\"row\" style=\"margin-top:16px\">\n"
                + I18n.tr("        <input type=\"text\" id=\"clipInput\" placeholder=\"Text or URL for the mobile...\">\n", "        <input type=\"text\" id=\"clipInput\" placeholder=\"Texto o enlace URL para el móvil...\">\n")
                + I18n.tr("        <button class=\"btn sm\" onclick=\"sendClip()\">📋 Copy</button>\n", "        <button class=\"btn sm\" onclick=\"sendClip()\">📋 Copiar</button>\n")
                + I18n.tr("        <button class=\"btn alt sm\" onclick=\"openUrl()\">🌐 Open</button>\n", "        <button class=\"btn alt sm\" onclick=\"openUrl()\">🌐 Abrir</button>\n")
                + "      </div>\n"
                + "    </div>\n"
                + "    <div class=\"card\">\n"
                + I18n.tr("      <h2>↓ Files and APKs from the mobile <button class=\"btn sm\" onclick=\"loadFiles()\">↻</button></h2>\n", "      <h2>↓ Archivos y APKs del móvil <button class=\"btn sm\" onclick=\"loadFiles()\">↻</button></h2>\n")
                + I18n.tr("      <div class=\"list\" id=\"fileList\"><div class=\"sub\">Loading files...</div></div>\n", "      <div class=\"list\" id=\"fileList\"><div class=\"sub\">Cargando archivos...</div></div>\n")
                + "    </div>\n"
                + "  </div>\n"
                + "</div>\n"
                + "<script>\n"
                + "const dz=document.getElementById('dropZone'),fi=document.getElementById('fileInput');\n"
                + "dz.onclick=()=>fi.click();\n"
                + "dz.ondragover=e=>{e.preventDefault();dz.classList.add('over')};\n"
                + "dz.ondragleave=()=>dz.classList.remove('over');\n"
                + "dz.ondrop=e=>{e.preventDefault();dz.classList.remove('over');uploadQueue(e.dataTransfer.files)};\n"
                + "fi.onchange=()=>uploadQueue(fi.files);\n"
                + "function fmtSz(b){if(b<1024)return b+' B';if(b<1048576)return(b/1024).toFixed(1)+' KB';if(b<1073741824)return(b/1048576).toFixed(2)+' MB';return(b/1073741824).toFixed(2)+' GB'}\n"
                + "async function uploadQueue(files){\n"
                + "  if(!files||!files.length)return;\n"
                + "  for(let i=0;i<files.length;i++){\n"
                + "    await uploadOne(files[i],i+1,files.length);\n"
                + "  }\n"
                + "  loadFiles();\n"
                + "}\n"
                + "function uploadOne(file,idx,tot){\n"
                + "  return new Promise(res=>{\n"
                + "    const xhr=new XMLHttpRequest(),t0=Date.now();\n"
                + "    xhr.open('POST','/api/upload',true);\n"
                + "    xhr.setRequestHeader('X-File-Name',encodeURIComponent(file.name));\n"
                + "    xhr.setRequestHeader('X-File-Size',String(file.size));\n"
                + I18n.tr("    xhr.setRequestHeader('X-Pc-Name','Web Browser');\n", "    xhr.setRequestHeader('X-Pc-Name','Navegador Web');\n")
                + "    xhr.upload.onprogress=e=>{\n"
                + "      if(e.lengthComputable){\n"
                + "        const pct=Math.round((e.loaded/e.total)*100);\n"
                + "        const sec=Math.max(0.05,(Date.now()-t0)/1000);\n"
                + "        const mbps=(e.loaded/1048576/sec).toFixed(1);\n"
                + "        document.getElementById('progFill').style.width=pct+'%';\n"
                + "        document.getElementById('upStat').textContent='['+idx+'/'+tot+'] '+file.name+' · '+pct+'% ('+mbps+' MB/s)';\n"
                + "      }\n"
                + "    };\n"
                + I18n.tr("    xhr.onload=()=>{document.getElementById('progFill').style.width='100%';document.getElementById('upStat').textContent=xhr.status===200?('✅ Sent: '+file.name):('❌ HTTP Error '+xhr.status);res()};\n", "    xhr.onload=()=>{document.getElementById('progFill').style.width='100%';document.getElementById('upStat').textContent=xhr.status===200?('✅ Enviado: '+file.name):('❌ Error HTTP '+xhr.status);res()};\n")
                + I18n.tr("    xhr.onerror=()=>{document.getElementById('upStat').textContent='❌ Network error sending '+file.name;res()};\n", "    xhr.onerror=()=>{document.getElementById('upStat').textContent='❌ Error de red enviando '+file.name;res()};\n")
                + "    xhr.send(file);\n"
                + "  });\n"
                + "}\n"
                + "async function sendClip(){\n"
                + "  const v=document.getElementById('clipInput').value.trim();if(!v)return;\n"
                + "  await fetch('/api/clipboard',{method:'POST',body:v});\n"
                + I18n.tr("  document.getElementById('upStat').textContent='📋 Text copied to the mobile.';\n", "  document.getElementById('upStat').textContent='📋 Texto copiado al móvil.';\n")
                + "}\n"
                + "async function openUrl(){\n"
                + "  const v=document.getElementById('clipInput').value.trim();if(!v)return;\n"
                + "  await fetch('/api/open-url',{method:'POST',body:v});\n"
                + I18n.tr("  document.getElementById('upStat').textContent='🌐 Link opened on the mobile.';\n", "  document.getElementById('upStat').textContent='🌐 Enlace abierto en el móvil.';\n")
                + "}\n"
                + "async function loadTel(){\n"
                + "  try{\n"
                + "    const r=await fetch('/api/telemetry');const d=await r.json();\n"
                + "    document.getElementById('telPill').textContent='🔋 '+d.batteryPct+'% · 🌡 '+d.tempC.toFixed(1)+'°C · RAM '+Math.round(d.ramUsedMb)+'/'+Math.round(d.ramTotalMb)+' MB';\n"
                + "  }catch(e){}\n"
                + "}\n"
                + "async function loadFiles(){\n"
                + "  try{\n"
                + "    const r=await fetch('/api/shared');const arr=await r.json();\n"
                + "    const el=document.getElementById('fileList');el.innerHTML='';\n"
                + I18n.tr("    if(!arr.length){el.innerHTML='<div class=\"sub\">No shared files yet.</div>';return}\n", "    if(!arr.length){el.innerHTML='<div class=\"sub\">Aún no hay archivos compartidos.</div>';return}\n")
                + "    arr.forEach(it=>{\n"
                + "      const d=document.createElement('div');d.className='item';\n"
                + "      d.innerHTML='<div class=\"meta\"><div class=\"name\">'+it.name.replace(/</g,'&lt;')+'</div><div class=\"sz\">'+it.category+' · '+fmtSz(it.size)+'</div></div><a class=\"dl\" href=\"/api/download?id='+encodeURIComponent(it.id)+'\">" + I18n.tr("↓ Download", "↓ Bajar") + "</a>';\n"
                + "      el.appendChild(d);\n"
                + "    });\n"
                + "  }catch(e){}\n"
                + "}\n"
                + "loadTel();loadFiles();setInterval(loadTel,3500);\n"
                + "</script>\n"
                + "</body>\n"
                + "</html>";
    }

    private static String escHtml(String s) {
        return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace("\"", "&quot;");
    }
}
