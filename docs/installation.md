# Install and run

## Requirements

- macOS 13 Ventura or later
- Xcode command-line tools, or Xcode
- Accessibility permission for the packaged app

## Build

From repository root:

```bash
swift build
./scripts/package-app.sh
open "dist/Dont Touch vlv.app"
```

The package script builds release mode, regenerates `Assets/AppIcon.icns` and bundled local WAV sounds, creates `dist/Dont Touch vlv.app`, then applies an ad-hoc signature. This signature is suitable for local use only; it is not Developer ID notarization.

## Optional login item

In **General**, enable **Start Dont Touch vlv at login**. The app uses macOS `SMAppService.mainApp`; if macOS rejects the change, the localized error remains visible and no preference is silently changed.

## Grant Accessibility access

1. Open Dont Touch vlv.
2. Open **General** settings.
3. Select **Open Accessibility Settings**.
4. Enable Dont Touch vlv in **Privacy & Security → Accessibility**.
5. Return to the app. The status should read that access is enabled.

Without this permission the app deliberately refuses to start a lock, because an invisible lock alone would not reliably block every input path.
