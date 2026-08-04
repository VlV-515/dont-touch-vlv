# Troubleshooting

## “Accessibility access is required”

Open **General → Open Accessibility Settings**, enable Dont Touch vlv, quit and reopen the packaged app if macOS does not refresh permission immediately.

## The package does not build

Run `swift --version`. Install Xcode or command-line tools, then accept any pending Xcode license in Terminal before retrying:

```bash
sudo xcodebuild -license
```

Do not use an `ng serve` workflow: this is a native Swift package. Validate with `swift build`.

## Icon is missing from packaged app

Regenerate and package again:

```bash
python3 scripts/generate-app-icon.py
./scripts/package-app.sh
```

## App was not available after locking

Type the exact passcode. The factory passcode is `vlv`. If input remains locked after a crash, quit Dont Touch vlv from another macOS session or restart the Mac; v0.1.0 does not persist a lock across app termination.
