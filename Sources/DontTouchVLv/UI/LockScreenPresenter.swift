import AppKit
import SwiftUI

@MainActor
final class UnlockNotificationPresenter {
    private let settings: SettingsStore
    private var panel: NSPanel?
    private var closeTask: DispatchWorkItem?

    init(settings: SettingsStore) {
        self.settings = settings
    }

    func show() {
        closeTask?.cancel()
        panel?.close()

        let frame = NSScreen.main?.visibleFrame ?? .zero
        let size = NSSize(width: 250, height: 210)
        let origin = NSPoint(x: frame.midX - size.width / 2, y: frame.midY - size.height / 2)
        let panel = NSPanel(
            contentRect: NSRect(origin: origin, size: size),
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: false
        )
        panel.backgroundColor = .clear
        panel.isOpaque = false
        panel.hasShadow = false
        panel.ignoresMouseEvents = true
        panel.level = .screenSaver
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle]
        panel.contentView = NSHostingView(rootView: UnlockNotificationView(settings: settings))
        panel.alphaValue = 0
        panel.orderFrontRegardless()
        self.panel = panel

        NSAnimationContext.runAnimationGroup { context in
            context.duration = 0.12
            panel.animator().alphaValue = 1
        }

        let closeTask = DispatchWorkItem { [weak self, weak panel] in
            guard let panel else { return }
            NSAnimationContext.runAnimationGroup { context in
                context.duration = 0.22
                panel.animator().alphaValue = 0
            } completionHandler: {
                Task { @MainActor [weak self, weak panel] in
                    guard let self, let panel else { return }
                    panel.close()
                    if self.panel === panel {
                        self.panel = nil
                    }
                }
            }
        }
        self.closeTask = closeTask
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.9, execute: closeTask)
    }
}

private struct UnlockNotificationView: View {
    @ObservedObject var settings: SettingsStore

    var body: some View {
        VStack(spacing: 14) {
            Image(systemName: "checkmark")
                .font(.system(size: 52, weight: .black, design: .rounded))
                .foregroundStyle(.white)
                .frame(width: 95, height: 78)
                .overlay(RoundedRectangle(cornerRadius: 14).stroke(.white, lineWidth: 5))
            Text(settings.t(.unlockedTitle))
                .font(.system(size: 24, weight: .bold))
                .foregroundStyle(.white)
            Text(settings.t(.unlockedSubtitle))
                .font(.system(size: 14, weight: .medium))
                .foregroundStyle(.white.opacity(0.76))
        }
        .frame(width: 250, height: 210)
        .background(.black.opacity(0.78), in: RoundedRectangle(cornerRadius: 20, style: .continuous))
    }
}
