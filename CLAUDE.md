# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Run

```bash
cargo build                          # debug build
cargo build --release                # release build
./lbrowser.sh                        # run (forces X11 backend for Wayland compatibility)
GDK_BACKEND=x11 ./target/debug/lbrowser  # run debug build directly
```

There are no tests in this project.

## Architecture

LBrowser is a GTK3/WebKit2GTK browser in Rust that detects and launches legacy Java applets and JNLP applications that modern browsers no longer support.

### Data flow

1. User navigates to a page → WebKit loads it
2. On `LoadEvent::Finished`, `detector.js` is injected via `run_javascript`
3. `detector.js` scans the DOM for `<applet>`, `<object>` (Java classids), `<embed>` (Java MIME), and `<a href="*.jnlp">` elements
4. If Java content is found, the script sends results by navigating a hidden iframe to `lbrowser://<percent-encoded JSON>`; `pageUrl` (i.e. `window.location.href`) is included in the payload
5. The `lbrowser://` URI scheme handler (registered on `WebContext`) decodes the JSON and calls `Browser::handle_ipc_message()`
6. `BrowserState::detected_applets` is populated and `current_url` is updated from the IPC payload; the "Run Java" button is enabled
7. User clicks "Run Java" → `AppletLauncher` generates a temp HTML file and spawns `appletviewer`

### Module responsibilities

- **`main.rs`** — GTK app entry, UI construction, all signal wiring, URI scheme handler, `normalize_url`
- **`browser.rs`** — `Browser` struct (owns state + launcher + handler), IPC message dispatcher
- **`java_detector.rs`** — Rust types mirroring `detector.js` output (`DetectedApplet`, `JnlpLink`, `JavaDetectionResult`); embeds `assets/detector.js` via `include_str!`
- **`applet_launcher.rs`** — generates a temp `.html` file with `<applet>` tag and spawns `appletviewer`; writes a `grant AllPermission` policy file to `~/.config/lbrowser/all_permissions.policy` when `full_trust = true`; kills child processes on `Drop`
- **`jnlp_handler.rs`** — spawns `javaws` for JNLP files/URLs; parses JNLP XML with `quick-xml`; kills children on `Drop`
- **`config.rs`** — TOML config at `~/.config/lbrowser/config.toml`; discovers `java`/`appletviewer`/`javaws` via `java_home` config field → `$JAVA_HOME` → `PATH`

### Key design notes

- **IPC**: JS→Rust communication uses a hidden iframe navigated to `lbrowser://<json>` (not `window.webkit.messageHandlers`, which would require JSC bindings). The URI scheme is registered on the `WebContext` in `main.rs`.
- **TLS**: Certificate errors are globally ignored (`TLSErrorsPolicy::Ignore`) for compatibility with legacy servers.
- **Security**: `full_trust = true` in config passes `-nosecurity` to `javaws` and `-J-Djava.security.policy=<path>` (pointing at the generated policy file) to `appletviewer`.
- **JNLP not wired to button**: `detected_jnlp_links` is populated by the detector and stored in `BrowserState`, but the "Run Java" button only launches `detected_applets[0]` via `appletviewer`. JNLP launching via `JnlpHandler` exists but is not connected to any UI action.
- **URL normalization**: Duplicate implementations exist in `main.rs` (`normalize_url` + `urlencoding`) and `browser.rs` (`Browser::normalize_url` + `mod urlencoding`). The one in `main.rs` is what the UI actually uses.
- **Temp files**: `AppletLauncher` leaks the `NamedTempFile` via `std::mem::forget` intentionally, so the file persists while `appletviewer` runs.
- **Launch errors**: Failures in `launch_applet` surface as a GTK `MessageDialog` in the UI (not just stderr).

### Runtime requirements

Java applets require `appletviewer` (Java 8 JDK). JNLP requires `javaws` (IcedTea-Web or Java 8). On Arch: `yay -S jdk8-openjdk icedtea-web`.

`appletviewer` is **not** on PATH by default. Set `java_home` in `~/.config/lbrowser/config.toml` to point at the Java 8 JDK:

```toml
java_home = "/usr/lib/jvm/java-8-openjdk"
```
