import AppKit
struct Rng { var s: UInt64
  mutating func below(_ l: UInt64) -> UInt64 { s = s &+ 0x9E3779B97F4A7C15; var z = s
    z = (z ^ (z >> 30)) &* 0xBF58476D1CE4E5B9; z = (z ^ (z >> 27)) &* 0x94D049BB133111EB; return (z ^ (z >> 31)) % l } }
MainActor.assumeIsolated {
setvbuf(stdout, nil, _IOFBF, 1 << 16)
let count = Int(CommandLine.arguments[1])!
var rng = Rng(s: 42)
let st = SettingsStore()
for c in 0..<count {
  st.scheduleEnabled = rng.below(10) > 0
  var d = Set<Int>(); for i in 1...7 { if rng.below(2) == 1 { d.insert(i) } }
  st.scheduleDays = d
  st.scheduleStartMinutes = Int(rng.below(1440)); st.scheduleEndMinutes = Int(rng.below(1440))
  let date = Date(timeIntervalSince1970: Double(1735689600 + rng.below(126230400)))
  let n = st.nextScheduleTransition(after: date).map { Int($0.timeIntervalSince1970) } ?? 0
  print("schedule \(c) \(st.isWithinSchedule(at: date)) \(n)")
}
let letters = Array("abcde12")
let act = ActivityStore(); let lc = LockController(settings: st, soundController: SoundController(), activityStore: act)
st.lockSound = .none; st.unlockSound = .none
func code(_ ch: Character) -> Int64 { (0..<47).first { let e = CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode($0), keyDown: true)!; return KeyCodeTranslator.character(for: e) == ch }! }
for c in 0..<count {
  var pass = ""; for _ in 0..<(3 + rng.below(4)) { pass.append(letters[Int(rng.below(7))]) }
  st.updatePasscode(pass)
  let keys = pass.map(code) + [24]
  lc.isLocked = true; lc.typedPasscode = ""; act.beginSession()
  var un = -1
  for step in 0..<400 {
    let e = CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(keys[Int(rng.below(UInt64(keys.count)))]), keyDown: true)!; e.flags = []
    lc.recordKey(KeyCodeTranslator.description(for: e), character: KeyCodeTranslator.character(for: e))
    if !lc.isLocked { un = step; break }
  }
  if lc.isLocked { act.finishSession(with: .lockStopped); lc.isLocked = false }
  let g = act.sessions[0].groupedEntries.map { "\($0.detail ?? "-")x\($0.count)" }.joined(separator: ",")
  print("lock \(c) \(pass) \(un) \(g)")
}
let F: [CGEventFlags] = [.maskControl, .maskAlternate, .maskShift, .maskCommand, .maskSecondaryFn]
let M: [UInt32] = [4096, 2048, 512, 256]
for k in 0..<140 where !(82...92).contains(k) {
  for b in 0..<32 { let e = CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(k), keyDown: true)!
    e.flags = CGEventFlags((0..<5).filter { b & (1 << $0) != 0 }.map { F[$0] }); print("key \(k) \(b) \(KeyCodeTranslator.description(for: e))") }
  for b in 0..<16 { let m = (0..<4).filter { b & (1 << $0) != 0 }.reduce(UInt32(0)) { $0 | M[$1] }
    print("shortcut \(k) \(b) \(HotKeyShortcut(keyCode: UInt32(k), modifiers: m).displayString)") }
}
for s in ["abc", "ABC", "a c", "ab", "ñandú", "Ünico1", "a-b", "", "123", "ａｂｃ", "дом"] {
  let c = SettingsStore.sanitize(s); print("code \"\(s)\" \(SettingsStore.isValidPasscode(s)) \(c.isEmpty ? "vlv" : c)") }
for l in AppLanguage.allCases { st.language = l; for k in LocalizedKey.allCases { print("text \(l.rawValue) \(k) \(st.t(k))") } }
}
