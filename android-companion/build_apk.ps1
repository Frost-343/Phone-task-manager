$ErrorActionPreference = "Stop"

$ProjectDir = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $ProjectDir

# 1. Locate JDK
$JavaBin = (Get-Command javac -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
if (-not $JavaBin) {
    throw "No se encontró javac en PATH."
}
$JavaHome = Split-Path -Parent (Split-Path -Parent $JavaBin)
$Keytool = Join-Path $JavaHome "bin\keytool.exe"
$env:JAVA_HOME = $JavaHome

# 2. Locate Cargo / Rust
$CargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if (Test-Path $CargoBin) {
    $env:PATH = "$CargoBin;$env:PATH"
}
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "No se encontró cargo en PATH ni en $CargoBin."
}

# 3. Locate Android SDK / Build-Tools / NDK
$SdkRoot = $env:ANDROID_HOME
if (-not $SdkRoot) { $SdkRoot = $env:ANDROID_SDK_ROOT }
if (-not $SdkRoot) { $SdkRoot = Join-Path $env:LOCALAPPDATA "Android\Sdk" }
if (-not (Test-Path $SdkRoot)) {
    throw "No se encontró Android SDK en $SdkRoot."
}

$BuildToolsDir = Get-ChildItem (Join-Path $SdkRoot "build-tools") -Directory | Sort-Object Name -Descending | Select-Object -First 1
if (-not $BuildToolsDir) { throw "No se encontró build-tools en $SdkRoot." }
$BuildTools = $BuildToolsDir.FullName

$NdkRoot = Join-Path $SdkRoot "ndk"
$NdkDir = if (Test-Path $NdkRoot) {
    Get-ChildItem $NdkRoot -Directory -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1
} else {
    $null
}

$PlatformJar = Join-Path $SdkRoot "platforms\android-34\android.jar"
if (-not (Test-Path $PlatformJar)) {
    throw "No se encontró $PlatformJar."
}

$Aapt2 = Join-Path $BuildTools "aapt2.exe"
$D8 = Join-Path $BuildTools "d8.bat"
$ZipAlign = Join-Path $BuildTools "zipalign.exe"
$ApkSigner = Join-Path $BuildTools "apksigner.bat"

# 4. Build or reuse Rust JNI shared libraries
Write-Host "=== [1/5] Preparando núcleo Rust (libmonitor_core.so) ===" -ForegroundColor Cyan

$Targets = @(
    @{ Triple = "aarch64-linux-android"; Abi = "arm64-v8a" },
    @{ Triple = "armv7-linux-androideabi"; Abi = "armeabi-v7a" },
    @{ Triple = "x86_64-linux-android"; Abi = "x86_64" }
)

$RustDir = Join-Path $ProjectDir "rust"
$JniLibsDir = Join-Path $ProjectDir "build\jniLibs"

if ($NdkDir) {
    $NdkBin = Join-Path $NdkDir.FullName "toolchains\llvm\prebuilt\windows-x86_64\bin"
    $env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = Join-Path $NdkBin "aarch64-linux-android26-clang.cmd"
    $env:CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER = Join-Path $NdkBin "armv7a-linux-androideabi26-clang.cmd"
    $env:CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER = Join-Path $NdkBin "x86_64-linux-android26-clang.cmd"
    $LlvmAr = Join-Path $NdkBin "llvm-ar.exe"
    $env:AR_aarch64_linux_android = $LlvmAr
    $env:AR_armv7_linux_androideabi = $LlvmAr
    $env:AR_x86_64_linux_android = $LlvmAr

    if (Test-Path $JniLibsDir) { Remove-Item $JniLibsDir -Recurse -Force }
    New-Item -ItemType Directory -Path $JniLibsDir -Force | Out-Null

    Push-Location $RustDir
    try {
        foreach ($t in $Targets) {
            Write-Host " -> Compilando para $($t.Triple) ($($t.Abi))..."
            & cargo build --release --target $t.Triple
            if ($LASTEXITCODE -ne 0) { throw "Error compilando Rust para $($t.Triple)" }

            $SoSrc = Join-Path $RustDir "target\$($t.Triple)\release\libmonitor_core.so"
            $AbiDir = Join-Path $JniLibsDir $t.Abi
            New-Item -ItemType Directory -Path $AbiDir -Force | Out-Null
            Copy-Item $SoSrc (Join-Path $AbiDir "libmonitor_core.so") -Force
        }
    } finally {
        Pop-Location
    }
} else {
    Write-Host " -> Android NDK no detectado; reutilizando binarios precompilados de rust/target..." -ForegroundColor Yellow
    New-Item -ItemType Directory -Path $JniLibsDir -Force | Out-Null
    foreach ($t in $Targets) {
        $SoTarget = Join-Path $RustDir "target\$($t.Triple)\release\libmonitor_core.so"
        $AbiDir = Join-Path $JniLibsDir $t.Abi
        $SoCached = Join-Path $AbiDir "libmonitor_core.so"
        New-Item -ItemType Directory -Path $AbiDir -Force | Out-Null
        if (Test-Path $SoTarget) {
            Copy-Item $SoTarget $SoCached -Force
        } elseif (-not (Test-Path $SoCached)) {
            throw "No se encontró NDK ni binario precompilado para $($t.Abi) en $SoTarget."
        }
    }
}

# 5. Prepare build directories
$BuildDir = Join-Path $ProjectDir "build"
$GenDir = Join-Path $BuildDir "gen"
$ClassesDir = Join-Path $BuildDir "classes"
$DexDir = Join-Path $BuildDir "dex"
$DistDir = Join-Path $ProjectDir "dist"

foreach ($d in @($GenDir, $ClassesDir, $DexDir)) {
    if (Test-Path $d) { Remove-Item $d -Recurse -Force }
    New-Item -ItemType Directory -Path $d -Force | Out-Null
}
New-Item -ItemType Directory -Path $DistDir -Force | Out-Null

# 6. Compile & link Android resources
Write-Host "=== [2/5] Compilando recursos Android (aapt2) ===" -ForegroundColor Cyan
$ResZip = Join-Path $BuildDir "res.zip"
$BaseApk = Join-Path $BuildDir "base.apk"
if (Test-Path $ResZip) { Remove-Item $ResZip -Force }
if (Test-Path $BaseApk) { Remove-Item $BaseApk -Force }

& $Aapt2 compile --dir (Join-Path $ProjectDir "res") -o $ResZip
if ($LASTEXITCODE -ne 0) { throw "Error en aapt2 compile" }

& $Aapt2 link -o $BaseApk --manifest (Join-Path $ProjectDir "AndroidManifest.xml") -I $PlatformJar --java $GenDir $ResZip --auto-add-overlay
if ($LASTEXITCODE -ne 0) { throw "Error en aapt2 link" }

# 7. Compile Java sources
Write-Host "=== [3/5] Compilando código Java (javac) ===" -ForegroundColor Cyan
$JavaFiles = @(
    Get-ChildItem (Join-Path $ProjectDir "src") -Recurse -Filter "*.java" | Select-Object -ExpandProperty FullName
    Get-ChildItem $GenDir -Recurse -Filter "*.java" | Select-Object -ExpandProperty FullName
)
& javac --release 11 -encoding UTF-8 -classpath $PlatformJar -d $ClassesDir @JavaFiles
if ($LASTEXITCODE -ne 0) { throw "Error en javac" }

# 8. Dex classes
Write-Host "=== [4/5] Generando classes.dex (d8) ===" -ForegroundColor Cyan
$ClassFiles = Get-ChildItem $ClassesDir -Recurse -Filter "*.class" | Select-Object -ExpandProperty FullName
& $D8 --min-api 26 --lib $PlatformJar --output $DexDir @ClassFiles
if ($LASTEXITCODE -ne 0) { throw "Error en d8" }

# 9. Package DEX + Rust .so libraries, zipalign & sign
Write-Host "=== [5/5] Empaquetando, alineando y firmando APK ===" -ForegroundColor Cyan
$UnalignedApk = Join-Path $BuildDir "unaligned.apk"
$AlignedApk = Join-Path $BuildDir "aligned.apk"
$FinalApk = Join-Path $DistDir "MonitorCompanero.apk"

Copy-Item $BaseApk $UnalignedApk -Force

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::Open($UnalignedApk, [System.IO.Compression.ZipArchiveMode]::Update)
try {
    [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
        $zip,
        (Join-Path $DexDir "classes.dex"),
        "classes.dex",
        [System.IO.Compression.CompressionLevel]::Optimal
    ) | Out-Null

    foreach ($t in $Targets) {
        $SoPath = Join-Path $JniLibsDir "$($t.Abi)\libmonitor_core.so"
        $EntryName = "lib/$($t.Abi)/libmonitor_core.so"
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
            $zip,
            $SoPath,
            $EntryName,
            [System.IO.Compression.CompressionLevel]::NoCompression
        ) | Out-Null
    }
} finally {
    $zip.Dispose()
}

& $ZipAlign -f -p 4 $UnalignedApk $AlignedApk
if ($LASTEXITCODE -ne 0) { throw "Error en zipalign" }

$Keystore = Join-Path $ProjectDir "debug.keystore"
if (-not (Test-Path $Keystore)) {
    & $Keytool -genkeypair -v -keystore $Keystore -storepass android -alias androiddebugkey -keypass android -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=MonitorCompanero,O=MonitorTelefono,C=ES"
    if ($LASTEXITCODE -ne 0) { throw "Error generando debug.keystore" }
}

& $ApkSigner sign --v1-signing-enabled true --v2-signing-enabled true --v3-signing-enabled true --ks $Keystore --ks-pass pass:android --key-pass pass:android --out $FinalApk $AlignedApk
if ($LASTEXITCODE -ne 0) { throw "Error firmando APK" }

& $ApkSigner verify $FinalApk
if ($LASTEXITCODE -ne 0) { throw "Error verificando firma del APK" }

$ReleasesDir = Join-Path (Split-Path -Parent $ProjectDir) "releases"
New-Item -ItemType Directory -Path $ReleasesDir -Force | Out-Null
$ReleaseApk = Join-Path $ReleasesDir "MonitorCompanero_Beta_0.5.0.apk"
Copy-Item $FinalApk $ReleaseApk -Force

Write-Host ""
Write-Host "APK compilado exitosamente: $FinalApk" -ForegroundColor Green
Write-Host "Copia en releases: $ReleaseApk" -ForegroundColor Green
Get-Item $FinalApk | Select-Object Name, Length, LastWriteTime
