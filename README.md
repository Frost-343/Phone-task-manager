# Phone task manager

Suite multiplataforma para monitorear, administrar y transferir archivos entre tu PC con **Windows** y tu teléfono **Android** (vía USB, Wi-Fi ADB o Wi-Fi Directo sin Opciones de Desarrollador).

## Estructura del repositorio

```text
Phone-task-manager/
├── version_nativa_rust/      # App de escritorio nativa (Rust + egui/eframe · Beta 0.7.0)
├── android-companion/        # App compañera Android (Java + Rust JNI · Beta 0.4.0)
├── version_nativa_csharp/    # Versión C#/WPF anterior + recursos embebidos (app.ico, runtime_tools.zip)
├── docs/                     # Guías y documentación de usuario
│   └── GUIA_CONECTAR_TELEFONO.txt
├── releases/                 # (Local, ignorada en Git) Binarios .exe/.apk listos para GitHub Releases
├── _backups/                 # (Local, ignorada en Git) Respaldos comprimidos (.rar)
├── adb/                      # (Local, ignorada en Git) Binarios ADB en tiempo de ejecución
└── scrcpy/                   # (Local, ignorada en Git) Binarios scrcpy en tiempo de ejecución
```

> **Nota importante:** No muevas ni elimines `version_nativa_csharp/app.ico` ni `version_nativa_csharp/runtime_tools.zip`; `version_nativa_rust` los referencia en tiempo de compilación (`app.rc`, `build.rs` y `src/runtime_tools.rs`).

## Compilar

### 1. App de escritorio (Windows · Rust)
Requisitos: Rust (`stable-x86_64-pc-windows-gnu`) y MSYS2/MinGW (`windres`).

```bat
cd version_nativa_rust
compilar_rust.bat
```

### 2. App compañera (Android · Java + Rust JNI)
Requisitos: JDK 11+, Android SDK (`build-tools 35.0.0`, `platforms/android-34`), Cargo y (opcional) Android NDK.

```powershell
cd android-companion
.\build_apk.ps1
```

## Releases

Los binarios compilados (`Phone task manager.exe` y `MonitorCompanero_Beta_*.apk`) se guardan localmente en `releases/` y **no** se versionan en Git. Para publicarlos, súbelos como adjuntos en la sección **Releases** de tu repositorio en GitHub.

## Documentación

- [Guía para conectar el teléfono](docs/GUIA_CONECTAR_TELEFONO.txt)
