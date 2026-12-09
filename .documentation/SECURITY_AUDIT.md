# AutoSpicetify — Security Audit & Remediation Report

## Scope
All Rust crates (`autospicetify-core`, `spicetify-launcher`, `autospicetify-app`, `autospicetify-uninstaller`, `autospicetify-installer`), embedded HTML/JS/CSS UI, GitHub Pages site, and `install.ps1` / `install.sh` scripts.

## Threat Model & Controls Implemented

| Category | Attack Vector | Mitigation Implemented | Status |
| :--- | :--- | :--- | :--- |
| **Supply Chain / MITM** | Tampered Spicetify CLI or Marketplace archives | Strict HTTPS (`rustls`) + explicit `ALLOWED_HOSTS` allowlist + **SHA-256 verification** using GitHub Releases `digest` metadata | Mitigated |
| **Zip-Slip Traversal** | Malicious archive entry (`../../Windows/System32/...`) | `safe_archive_subpath()` + `zip::ZipEntry::enclosed_name()` rejecting parent/root/prefix path components | Mitigated |
| **Command Injection** | Unsanitized theme/extension names passed to shell | Zero `cmd.exe /c` or `sh -c` calls; direct `Command::new` with argument arrays + `validate_item_name()` + PowerShell env-var binding (`$env:ASP_LNK`) | Mitigated |
| **Cross-Site Scripting (XSS)** | Malicious theme or extension filename rendered in WebView DOM | Strict WebView CSP (`default-src 'none'`), `textContent` assignment & `aspEscapeHtml()` escaping | Mitigated |
| **Privilege Escalation / UAC** | Over-privileged runtime processes | Only Installer and Uninstaller request `requireAdministrator`; daily `Spicetify.exe` and `AutoSpicetify.exe` run as standard `asInvoker` | Mitigated |
| **Hardcoded Secrets** | Embedded tokens/keys | Zero API keys, zero credentials, zero secret storage anywhere in repo | Verified |
| **Open Redirect / Arbitrary URL** | Untrusted URL opened via `open_url` IPC | Explicit domain prefix allowlist (`spicetify.app`, `github.com/spicetify/cli`, `spotify.com/legal`, `autospicetify.pinou007.fr`) | Mitigated |
