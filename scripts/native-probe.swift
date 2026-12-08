import AppKit
import ApplicationServices

// scripts/native.mjs reads the exit code: 0 passed, 1 failed, 2 bad arguments, 3 skipped input
// because the app was not frontmost. `--scene` prints the scene the probe expects.

// The keys (Rune `.key()`, read as AXIdentifier) and menu titles the probe depends on. A new screen edits them here.
enum ProbeKeys {
    static let scene = "workouts/full"
    static let table = "workouts-table" // focusable grid: Tab lands on it; arrows, End and Home move its rows
    static let rowPrefix = "workout-" // the table's AXRow keys; clicking one must focus that row
    static let titleBand = "title-band" // a `.window_drag()` band: a press on its blank drags the window
    static let header = "header" // its widest blank must be its `.window_drag()` spacer
    static let still = "sidebar" // holds no drag region: a press on its widest blank must not drag
    static let all = [table, titleBand, header, still]
    // The menu bar built from every screen's ACTIONS: each menu's title ("" for the app menu) and the items it must hold.
    static let menus: [(String, [String])] = [
        ("", ["Settings…"]),
        ("View", ["Workouts", "Reload Workouts"]),
    ]
}
let keyHint = "set ProbeKeys at the top of scripts/native-probe.swift to the screen's keys and menus"

if CommandLine.arguments.dropFirst().first == "--scene" { print(ProbeKeys.scene); exit(0) }
guard CommandLine.arguments.count > 1, let pid = Int32(CommandLine.arguments[1]) else { exit(2) }
guard AXIsProcessTrusted() else { print("Accessibility permission required"); exit(1) }
let app = AXUIElementCreateApplication(pid)
let systemWide = AXUIElementCreateSystemWide()
NSRunningApplication(processIdentifier: pid)?.activate(options: [.activateAllWindows])

func fail(_ message: String) -> Never { print("FAIL: \(message)"); exit(1) }
var skipped = false
func skip(_ step: String) { print("skipped: \(step), the app is not frontmost"); skipped = true }
func attr(_ e: AXUIElement, _ name: String) -> AnyObject? {
    var v: AnyObject?
    return AXUIElementCopyAttributeValue(e, name as CFString, &v) == .success ? v : nil
}
func frame(_ e: AXUIElement) -> CGRect? {
    guard let p = attr(e, kAXPositionAttribute), let s = attr(e, kAXSizeAttribute) else { return nil }
    var r = CGRect.zero
    AXValueGetValue(p as! AXValue, .cgPoint, &r.origin)
    AXValueGetValue(s as! AXValue, .cgSize, &r.size)
    return r
}
func point(_ e: AXUIElement) -> CGPoint? { frame(e)?.origin }
func identifier(_ e: AXUIElement) -> String? { (attr(e, "AXIdentifier") as? String).flatMap { $0.isEmpty ? nil : $0 } }
func children(_ e: AXUIElement) -> [AXUIElement] { (attr(e, kAXChildrenAttribute) as? [AXUIElement]) ?? [] }
func pump(_ seconds: TimeInterval) { RunLoop.current.run(until: Date().addingTimeInterval(seconds)) }
func poll<T>(seconds: TimeInterval = 2, _ body: () -> T?) -> T? {
    let deadline = Date().addingTimeInterval(seconds)
    while Date() < deadline { if let value = body() { return value }; pump(0.05) }
    return body()
}
func find(_ e: AXUIElement, id: String, depth: Int = 0) -> AXUIElement? {
    if identifier(e) == id { return e }
    return depth > 12 ? nil : children(e).lazy.compactMap { find($0, id: id, depth: depth + 1) }.first
}
func require(_ id: String) -> AXUIElement {
    guard let e = poll({ find(app, id: id) }) else { fail("the window has no element keyed \"\(id)\"; \(keyHint)") }
    return e
}
func tableRows(_ e: AXUIElement, depth: Int = 0) -> [AXUIElement] {
    if identifier(e)?.hasPrefix(ProbeKeys.rowPrefix) == true, attr(e, kAXRoleAttribute) as? String == kAXRowRole { return [e] }
    return depth < 6 ? children(e).flatMap { tableRows($0, depth: depth + 1) } : []
}
func owner(_ e: AXUIElement, depth: Int = 0) -> String? {
    if attr(e, kAXRoleAttribute) as? String == kAXWindowRole { return nil }
    if let id = identifier(e) { return id }
    guard depth < 16, let parent = attr(e, kAXParentAttribute) else { return nil }
    return owner(parent as! AXUIElement, depth: depth + 1)
}
func blanks(in e: AXUIElement) -> [CGPoint] {
    guard let r = frame(e) else { return [] }
    let wide = r.width >= r.height, end = wide ? r.maxX : r.maxY
    let spans = children(e).compactMap(frame).map { wide ? ($0.minX, $0.maxX) : ($0.minY, $0.maxY) }.sorted { $0.0 < $1.0 }
    var gaps: [(CGFloat, CGFloat)] = [], edge = wide ? r.minX : r.minY
    for (low, high) in spans + [(end, end)] {
        if min(low, end) - edge >= 4 { gaps.append((edge, min(low, end))) }
        edge = max(edge, high)
    }
    return gaps.sorted { $0.1 - $0.0 > $1.1 - $1.0 }.map { gap in
        wide ? CGPoint(x: (gap.0 + gap.1) / 2, y: r.midY) : CGPoint(x: r.midX, y: (gap.0 + gap.1) / 2)
    }
}
func appIsFrontmost() -> Bool { NSWorkspace.shared.frontmostApplication?.processIdentifier == pid }
func mouse(_ type: CGEventType, _ at: CGPoint) {
    CGEvent(mouseEventSource: CGEventSource(stateID: .hidSystemState), mouseType: type, mouseCursorPosition: at, mouseButton: .left)?.post(tap: .cghidEventTap)
}
func key(_ code: CGKeyCode, _ flags: CGEventFlags = []) {
    if !appIsFrontmost() {
        NSRunningApplication(processIdentifier: pid)?.activate(options: [.activateAllWindows])
        AXUIElementSetAttributeValue(app, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
        pump(0.2)
    }
    guard appIsFrontmost() else {
        print("FAIL: foreground focus lost to", NSWorkspace.shared.frontmostApplication?.localizedName ?? "unknown")
        exit(1)
    }
    let src = CGEventSource(stateID: .hidSystemState)
    for down in [true, false] {
        let event = CGEvent(keyboardEventSource: src, virtualKey: code, keyDown: down)
        event?.flags = flags
        event?.postToPid(pid)
        pump(0.04)
    }
}

_ = attr(app, kAXWindowsAttribute)
_ = find(app, id: ProbeKeys.table)
pump(0.5)
guard let window = poll(seconds: 5, { (attr(app, kAXWindowsAttribute) as? [AXUIElement])?.first }) else { fail("no window") }
AXUIElementPerformAction(window, kAXRaiseAction as CFString)
AXUIElementSetAttributeValue(app, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
pump(0.5)
guard appIsFrontmost() else { print("FAIL: could not activate app for native input"); exit(1) }
guard let origin = point(window) else { print("no origin"); exit(1) }
print("window origin:", origin, "size:", frame(window)?.size ?? .zero)
var absent = ProbeKeys.all
_ = poll { () -> Bool? in absent = absent.filter { find(app, id: $0) == nil }; return absent.isEmpty ? true : nil }
guard absent.isEmpty else { fail("the window has no element keyed \(absent); \(keyHint)") }

print("\n== menu bar ==")
func title(_ e: AXUIElement) -> String { attr(e, kAXTitleAttribute) as? String ?? "" }
guard let bar = attr(app, kAXMenuBarAttribute).map({ $0 as! AXUIElement }), children(bar).count > 1 else { fail("the app has no menu bar") }
for (menu, expected) in ProbeKeys.menus {
    // The app menu carries the process's name, so it is found by place: right after the Apple menu.
    guard let item = menu.isEmpty ? children(bar)[1] : children(bar).first(where: { title($0) == menu }) else {
        fail("the menu bar has no \(menu) menu; \(keyHint)")
    }
    let titles = children(item).flatMap(children).map(title)
    let missing = expected.filter { !titles.contains($0) }
    guard missing.isEmpty else { fail("the \(title(item)) menu lacks \(missing); it holds \(titles); \(keyHint)") }
    print("\(title(item)): \(expected.joined(separator: ", "))")
}

func relative(_ p: CGPoint) -> String {
    let o = point(window) ?? .zero
    return "x=\(Int(p.x - o.x)) y=\(Int(p.y - o.y))"
}
func reach(_ p: CGPoint) -> String {
    var e: AXUIElement?, owning: pid_t = 0, actions: CFArray?
    guard AXUIElementCopyElementAtPosition(systemWide, Float(p.x), Float(p.y), &e) == .success, let e else { return "nothing" }
    if let id = owner(e) { return id }
    AXUIElementGetPid(e, &owning)
    AXUIElementCopyActionNames(e, &actions)
    let pressable = ((actions as? [String]) ?? []).contains(kAXPressAction)
    return owning == pid && !pressable ? "(chrome)" : attr(e, kAXRoleAttribute) as? String ?? "unknown"
}
func reaching(_ ids: [String], _ points: [CGPoint]) -> CGPoint? { points.first { ids.contains(reach($0)) } }
func blankPoint(_ id: String) -> CGPoint {
    let points = blanks(in: require(id))
    // why: Rune stretches AppKit's titlebar container over the top of the content, and a hit test
    // there can answer with the window instead; blanks() already keep clear of every child.
    if let p = reaching([id, "(chrome)"], points) { return p }
    fail("no blank on \"\(id)\" reaches it: \(points.map { "\(relative($0)) reached \(reach($0))" })")
}
func rowPoint(in table: AXUIElement, besides skip: String) -> (String, CGPoint) {
    let rows = tableRows(table).filter { identifier($0) != skip }
    guard !rows.isEmpty else { fail("\"\(ProbeKeys.table)\" has no AXRow keyed \"\(ProbeKeys.rowPrefix)…\" besides \(skip); \(keyHint)") }
    for row in rows {
        let points = (children(row) + [row]).compactMap(frame).map { CGPoint(x: $0.midX, y: $0.midY) }
        if let id = identifier(row), let p = reaching([id], points) { return (id, p) }
    }
    fail("no point on a \"\(ProbeKeys.rowPrefix)…\" row reaches the row; a pin or another element covers each one")
}

print("\n== traffic lights (points relative to window) ==")
for (name, attribute) in [("close", kAXCloseButtonAttribute), ("minimize", kAXMinimizeButtonAttribute), ("zoom", kAXZoomButtonAttribute)] {
    guard let raw = attr(window, attribute) else { fail("\(name): missing") }
    let button = raw as! AXUIElement, f = frame(button) ?? .zero
    guard f.width > 0, f.height > 0, attr(button, kAXEnabledAttribute) as? Bool == true else { fail("disabled traffic light") }
    print("\(name): x=\(f.minX - origin.x) y=\(f.minY - origin.y) w=\(f.width) h=\(f.height) enabled=\(attr(button, kAXEnabledAttribute) as? Bool ?? false)")
}

print("\n== accessibility notifications ==")
var seen: [String: Int] = [:]
let callback: AXObserverCallback = { _, element, name, _ in
    let key = name as String
    seen[key, default: 0] += 1
    if seen[key] ?? 0 <= 3 {
        var title: AnyObject?
        AXUIElementCopyAttributeValue(element, kAXTitleAttribute as CFString, &title)
        var role: AnyObject?
        AXUIElementCopyAttributeValue(element, kAXRoleAttribute as CFString, &role)
        print("  \(key): role=\(role as? String ?? "?") title=\(title as? String ?? "?")")
    }
}
var observer: AXObserver?
AXObserverCreate(pid, callback, &observer)
if let observer {
    for n in [kAXFocusedUIElementChangedNotification, kAXSelectedRowsChangedNotification, kAXValueChangedNotification, kAXSelectedTextChangedNotification, kAXSelectedChildrenChangedNotification, "AXActiveElementChanged"] {
        let status = AXObserverAddNotification(observer, app, n as CFString, nil)
        if status != .success { print("  could not observe \(n): \(status.rawValue)") }
    }
    CFRunLoopAddSource(CFRunLoopGetCurrent(), AXObserverGetRunLoopSource(observer), .defaultMode)
}

print("\n== keyboard selection in the table ==")
let table = require(ProbeKeys.table)
print("table role:", attr(table, kAXRoleAttribute) as? String ?? "?", "selected rows:", (attr(table, "AXSelectedRows") as? [AXUIElement])?.count ?? -1)
func focusedRow() -> String? {
    guard let focus = attr(app, kAXFocusedUIElementAttribute).map({ $0 as! AXUIElement }) else { return nil }
    return attr(focus, kAXRoleAttribute) as? String == kAXRowRole ? identifier(focus) : nil
}
func waitForRow(differentFrom previous: [String] = []) -> String? {
    poll(seconds: 5) { focusedRow().flatMap { previous.contains($0) ? nil : $0 } }
}
key(48) // tab lands on the table
pump(0.3)
for _ in 0..<3 { key(125); pump(0.1) } // down
guard let middle = waitForRow() else { fail("arrows did not focus a row") }
key(119) // end
guard let last = waitForRow(differentFrom: [middle]) else { fail("End did not move focus to another row") }
key(115) // home
guard let first = waitForRow(differentFrom: [middle, last]) else { fail("Home did not move focus to the first row") }
print("keyboard focus: \(middle) -> End \(last) -> Home \(first)")
key(53) // escape clears the selection
pump(0.2)
let (rowKey, rowTarget) = rowPoint(in: table, besides: first)
if appIsFrontmost() {
    for type in [CGEventType.leftMouseDown, .leftMouseUp] { mouse(type, rowTarget); pump(0.1) }
    guard let clicked = waitForRow(differentFrom: [first]) else { fail("clicking row \(rowKey) did not focus it") }
    guard clicked == rowKey else { fail("clicking row \(rowKey) focused \(clicked)") }
    print("clicked row focus: \(clicked) at \(relative(rowTarget))")
    // why: a press soon after this click would count as a double-click, and AppKit zooms the window on a double-click in a drag region.
    pump(NSEvent.doubleClickInterval + 0.2)
} else {
    skip("clicking a row")
}

print("\n== window drag from the sidebar and header blanks ==")
func drag(from start: CGPoint, by delta: CGPoint) -> CGPoint {
    let before = point(window) ?? .zero
    mouse(.mouseMoved, start); pump(0.1)
    mouse(.leftMouseDown, start); pump(0.1)
    for step in 1...8 {
        let t = CGFloat(step) / 8
        mouse(.leftMouseDragged, CGPoint(x: start.x + delta.x * t, y: start.y + delta.y * t)); pump(0.02)
    }
    mouse(.leftMouseUp, CGPoint(x: start.x + delta.x, y: start.y + delta.y)); pump(0.4)
    let after = point(window) ?? .zero
    return CGPoint(x: after.x - before.x, y: after.y - before.y)
}
for (name, id, delta, drags) in [
    ("sidebar title band", ProbeKeys.titleBand, CGPoint(x: 40, y: 20), true),
    ("header blank", ProbeKeys.header, CGPoint(x: -40, y: -20), true),
    ("unmarked sidebar blank", ProbeKeys.still, CGPoint(x: 30, y: 10), false),
] {
    guard appIsFrontmost() else { skip(name); continue }
    let start = blankPoint(id), at = relative(start)
    let moved = drag(from: start, by: delta)
    print("\(name) (\(id) at \(at)):", moved)
    guard (moved != .zero) == drags else { fail("a press on the blank of \"\(id)\" \(drags ? "did not drag" : "dragged") the window") }
}

pump(0.3)
print("\nnotification counts:", seen)
guard (seen[kAXFocusedUIElementChangedNotification] ?? 0) > 0 else {
    print("FAIL: missing accessibility notifications"); exit(1)
}
// why: the measured screen has no text field yet; text editing, dead keys and copy and paste return to this probe when it does.
print("Manual checks remaining: VoiceOver speech, CJK input method composition, and text editing in Settings")
exit(skipped ? 3 : 0)
