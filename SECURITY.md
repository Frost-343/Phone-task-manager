# Security Policy

## Scope

Phone Task Manager interacts with Android devices over **USB/Wi-Fi ADB** and a **local Wi-Fi LAN HTTP/UDP bridge** between the Windows desktop app and the Android companion app:

- **HTTP servers:** TCP ports `8765` (Android companion) and `8766` (Windows desktop)
- **Discovery radar:** UDP port `45678`

Please use the direct Wi-Fi transfer mode only on trusted local networks.

## Supported Versions

| Component | Version | Supported |
| :--- | :--- | :---: |
| Desktop App (`version_nativa_rust`) | `0.7.x-beta` | ✅ |
| Android Companion (`android-companion`) | `0.4.x-beta` | ✅ |
| Legacy C#/WPF (`version_nativa_csharp`) | Legacy | ❌ |

## Reporting a Vulnerability

If you discover a security issue (for example, unauthorized file access, path traversal, command injection, or unintended exposure on the local network):

1. **Do not** open a public issue with exploit details.
2. Report it privately using **GitHub Security Advisories** (**Security → Report a vulnerability**) on this repository.
3. Include a clear description, affected component/version, steps to reproduce, and potential impact.

We will acknowledge your report as soon as possible and coordinate a fix before public disclosure.
