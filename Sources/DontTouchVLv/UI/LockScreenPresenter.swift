import AppKit
import SwiftUI

@MainActor
final class LockScreenPresenter {
    private let settings: SettingsStore
    private var panels: [NSPanel] = []

    init(settings: SettingsStore) {
        self.settings = settings
    }

    func show() {
        hide()
        panels = NSScreen.screens.map { screen in
            let panel = NSPanel(
                contentRect: screen.frame,
                styleMask: [.borderless, .nonactivatingPanel],
                backing: .buffered,
                defer: false,
                screen: screen
            )
            panel.level = .screenSaver
            panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary]
            panel.backgroundColor = .clear
            panel.isOpaque = false
            panel.hasShadow = false
            panel.hidesOnDeactivate = false
            panel.ignoresMouseEvents = true
            panel.contentView = NSHostingView(rootView: LockScreenView(settings: settings))
            panel.setFrame(screen.frame, display: true)
            panel.orderFrontRegardless()
            return panel
        }
    }

    func hide() {
        panels.forEach { $0.close() }
        panels = []
    }
}

private struct LockScreenView: View {
    @ObservedObject var settings: SettingsStore

    var body: some View {
        ZStack {
            LinearGradient(
                colors: [Color(red: 0.025, green: 0.035, blue: 0.09), Color(red: 0.10, green: 0.04, blue: 0.20)],
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            )
            .ignoresSafeArea()

            VStack(spacing: 18) {
                ZStack {
                    RoundedRectangle(cornerRadius: 24)
                        .fill(.white.opacity(0.12))
                        .frame(width: 94, height: 94)
                    Image(systemName: "hand.raised.fill")
                        .font(.system(size: 43, weight: .bold))
                        .foregroundStyle(.white)
                }

                Text(settings.t(.lockedTitle))
                    .font(.system(size: 27, weight: .bold, design: .rounded))
                    .foregroundStyle(.white)

                Text(settings.t(.lockedSubtitle))
                    .font(.system(size: 16, weight: .medium))
                    .foregroundStyle(.white.opacity(0.78))
            }
            .frame(width: 310, height: 260)
            .background(.black.opacity(0.44), in: RoundedRectangle(cornerRadius: 28, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: 28, style: .continuous)
                    .stroke(.white.opacity(0.13), lineWidth: 1)
            )
            .shadow(color: .black.opacity(0.45), radius: 30, y: 15)
        }
    }
}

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
