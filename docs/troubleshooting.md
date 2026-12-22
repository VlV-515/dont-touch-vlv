# Troubleshooting

## “Accessibility access is required”

Open **General → Open Accessibility Settings**, enable Dont Touch vlv. If it is already on and the app still asks, remove it from the list with **−** and add it again: macOS ties the permission to each build, so an update can leave an entry that no longer works.

## Login item could not be updated

Turn on **General → Start Dont Touch vlv at login** again. If macOS asks for approval, allow the app in **System Settings → General → Login Items**.

## Shortcut or idle lock did not start a lock

Verify Accessibility access first. Check the configured shortcut in **Security** and ensure it is not cleared. Idle lock uses session input time, is paused while already locked, and has a 10-second check interval; set it to 1 minute for a practical test.

## “Input was not locked”

A password field is active in some app, so macOS hides the keys and your code could not unlock. Leave that field and lock again.

## Keep-awake state

With **Keep Mac awake while Dont Touch vlv is running** enabled, run `pmset -g assertions` and look for Dont Touch vlv. Disable the setting or quit the app to release assertions.

## Sound is silent

Choose **Soft chime** or **Alert** for the relevant event in **Security**. `None` is the default. The app includes its sounds.

## The package does not build

Check `cargo --version` and `node --version`. Install Rust with rustup and the tools of Xcode with `xcode-select --install`, then run `npm ci` and `./scripts/package-app.sh` again.

## App was not available after locking

Type the exact passcode. The factory passcode is `vlv`. If you forgot it, restart the Mac: a lock does not survive the end of the app.
