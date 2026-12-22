# Use Dont Touch vlv

## First lock

1. Open **Security**.
2. Keep default passcode `vlv`, or enter and confirm a new 3–32-character sequence of letters and numbers. Capitals and accents do not matter.
3. Select **Lock Now**.
4. Your display remains normal. Mouse and keyboard input are blocked invisibly.
5. Type the passcode as a sequence. It is not shown on screen.
6. Dont Touch vlv restores input and shows a short center-screen confirmation.

The sequence may be typed with no active text field. Each captured key is blocked from the active application while locked.

## Automatic and shortcut locks

- Default global shortcut: `Option + Command + L`. Change, clear, or restore it in **Security**. A shortcut is not registered while input is locked.
- **Automatically lock after inactivity** is enabled by default after 5 minutes. Choose 1–60 minutes. The app reads real macOS session idle time and checks every 10 seconds.
- **Schedule** tab: turn on the schedule to allow automatic inactivity lock and keep-awake only on selected days and between a start and end time (for example Monday to Friday, 8:00–20:00). An end time earlier than the start continues into the next morning. **Lock Now** and the global shortcut always work, and an active lock is never ended by the schedule. The menu bar menu shows the time left until the schedule starts or ends.
- Choose local **None**, **Soft chime**, or **Alert** sounds separately for lock and unlock.

## Activity

**Activity** lists each lock and what was pressed during it. The correct code is never saved. The file stays in `~/Library/Application Support/Dont Touch vlv`, and only your user can read it.

## Keep awake

**General → Keep Mac awake while Dont Touch vlv is running** is enabled by default. It uses macOS power assertions to prevent user-idle system and display sleep; it never moves the mouse or sends keys. Disable it when battery life matters. Inspect active assertions with:

```bash
pmset -g assertions
```

## Safety notes

- Test a new passcode before depending on it.
- Keep the sequence memorable; there is no passcode recovery.
- This app is a focused input lock. It is not a substitute for macOS user accounts, FileVault, or Screen Lock.
- Quitting the app stops the input lock. Keep the app running while locked.
- The app does not lock while a password field is active, because macOS hides the keys and your code could not be read.
