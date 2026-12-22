# Performance: 1.1.1 and 2.0.0

Measured on December 22, 2026, on an Apple M2 with macOS 27.0.1 and one 1920 × 1080 display. Both apps are release builds with the same settings and activity (about 360 sessions). They ran in alternation, except for the idle CPU, which was measured in both at once.

| | 1.1.1 | 2.0.0 | Better |
| --- | ---: | ---: | :-: |
| From the shortcut to input locked | 10.3 ms | 10.3 ms | Same |
| From the last key of the code to input free | 29 ms | 0.6 ms | 2.0.0 |
| CPU time to start and lock 10 times | 0.71 and 0.73 s | 0.49 and 0.51 s | 2.0.0 |
| CPU time to block 900 keys and 60 scrolls | 0.07 and 0.08 s | 0.07 and 0.07 s | Same |
| Memory in the background | 16 MB | 13 MB | 2.0.0 |
| Memory after 10 locks | 27 MB | 18 to 19 MB | 2.0.0 |
| CPU while idle, 50 seconds | under 0.01 s | under 0.01 s | Same |
| Time to start | 93 ms | 86 ms | 2.0.0, slightly |
| Time to start and show Preferences | 298 ms | 359 ms | 1.1.1 |
| Memory with Preferences open | 35 MB | 76 MB | 1.1.1 |
| App | 1.3 MB | 9.2 MB | 1.1.1 |
| ZIP | 0.5 MB | 2.9 MB | 1.1.1 |

## What got worse

Preferences are now a web view. That explains the larger app, the extra 60 ms, and the extra memory while they are open. They run in their own process, so macOS takes that memory back when the window closes. The background app was at 16 MB after that.

## Method

- Lock and unlock: 2 rounds of 10 for each version, with synthetic key events. The table has the medians. The time ends when macOS lists the event tap of the app as active, or no longer does. Lock times went from 9.4 to 17.3 ms. Unlock times went from 0.2 to 1.2 ms in 2.0.0, and from 20 to 34 ms in 1.1.1.
- Start: median of 12 starts for each version, after one that does not count, until macOS reports that the app finished launching. For Preferences, until the window is on screen.
- Memory: physical footprint, one or two measurements. With Preferences open, 2.0.0 adds up the background app (13 MB), the window (33 MB), and three WebKit helpers (30 MB).
- Start, memory, and idle CPU were measured on a build a few fixes before the final one. Those fixes do not touch the parts measured.
- Not measured: battery use, Intel Macs, and other versions of macOS.
