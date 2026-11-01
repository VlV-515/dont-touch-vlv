# Use Dont Touch vlv

## First lock

1. Open **Security**.
2. Keep default passcode `vlv`, or enter and confirm a new 3–32-character sequence of letters and numbers.
3. Select **Lock Now**.
4. Your display remains normal. Mouse and keyboard input are blocked invisibly.
5. Type the passcode as a sequence. It is not shown on screen.
6. Dont Touch vlv restores input and shows a short center-screen confirmation.

The sequence may be typed with no active text field. Each captured key is blocked from the active application while locked.

## Automatic and shortcut locks

- Default global shortcut: `Option + Command + L`. Change, clear, or restore it in **Security**. A shortcut is not registered while input is locked.
- **Automatically lock after inactivity** is enabled by default after 5 minutes. Choose 1–60 minutes. The app reads real macOS session idle time and checks every 10 seconds.
- **Schedule** tab: turn on the schedule to allow automatic inactivity lock and keep-awake only on selected days and between a start and end time (for example Monday to Friday, 8:00–20:00). An end time earlier than the start continues into the next morning. **Lock Now** and the global shortcut always work, and an active lock is never ended by the schedule. The menu bar menu shows "Schedule not active" when the schedule is off, or the time left until it starts or ends when it is on.
- Choose local **None**, **Soft chime**, or **Alert** sounds separately for lock and unlock.

## Keep awake

**General → Keep Mac awake while Dont Touch vlv is running** is enabled by default. It uses macOS power assertions to prevent user-idle system and display sleep; it never moves the mouse or sends keys. Disable it when battery life matters. Inspect active assertions with:

```bash
pmset -g assertions
```

## Safety notes

- Test a new passcode before depending on it.
- Keep the sequence memorable; v1.1.1 does not include passcode recovery.
- This app is a focused input lock. It is not a substitute for macOS user accounts, FileVault, or Screen Lock.
- Quitting the app stops the input lock. Keep the app running while locked.
