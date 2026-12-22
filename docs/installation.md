# Install and run

## Requirements

- macOS 13 Ventura or later
- To build: a current stable Rust, Node.js 22, and the Xcode command-line tools
- Accessibility permission for the packaged app

## Build

From repository root:

```bash
npm ci
./scripts/package-app.sh
open "dist/Dont Touch vlv.app"
```

The package script builds both executables in release mode, creates `dist/Dont Touch vlv.app`, then applies an ad-hoc signature. This signature is suitable for local use only; it is not Developer ID notarization.

## Optional login item

In **General**, enable **Start Dont Touch vlv at login**. The app uses macOS `SMAppService.mainApp`; if macOS rejects the change, the app says so and turns the setting off. macOS may also ask you to allow it in **System Settings → General → Login Items**.

## Grant Accessibility access

1. Open Dont Touch vlv.
2. Open **General** settings.
3. Select **Open Accessibility Settings**.
4. Enable Dont Touch vlv in **Privacy & Security → Accessibility**.
5. Return to the app. The status should read that access is enabled.

Without this permission the app deliberately refuses to start a lock, because an invisible lock alone would not reliably block every input path.
