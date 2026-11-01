# Troubleshooting

## “Accessibility access is required”

Open **General → Open Accessibility Settings**, enable Dont Touch vlv, quit and reopen the packaged app if macOS does not refresh permission immediately.

## Login item could not be updated

Toggle **General → Start Dont Touch vlv at login** again. macOS can require user approval or reject a login-item change. The setting remains disabled unless `SMAppService.mainApp` completes successfully.

## Shortcut or idle lock did not start a lock

Verify Accessibility access first. Check the configured shortcut in **Security** and ensure it is not cleared. Idle lock uses session input time, is paused while already locked, and has a 10-second check interval; set it to 1 minute for a practical test.

## Keep-awake state

With **Keep Mac awake while Dont Touch vlv is running** enabled, run `pmset -g assertions` and look for Dont Touch vlv. Disable the setting or quit the app to release assertions.

## Sound is silent

Choose **Soft chime** or **Alert** for the relevant event in **Security**. `None` is the default. Packaged builds include local WAV files; no macOS system sound name is required.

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

Type the exact passcode. The factory passcode is `vlv`. If input remains locked after a crash, quit Dont Touch vlv from another macOS session or restart the Mac; v1.1.1 does not persist a lock across app termination.
