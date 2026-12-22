import AppKit

enum AppSound: String, CaseIterable, Identifiable {
    case none
    case softChime
    case alert

    var id: String { rawValue }

    var resourceName: String? {
        switch self {
        case .none: nil
        case .softChime: "soft-chime"
        case .alert: "alert"
        }
    }
}

@MainActor
final class SoundController {
    private var activeSound: NSSound?

    func play(_ sound: AppSound) {
        guard let resourceName = sound.resourceName,
              let url = Bundle.main.url(forResource: resourceName, withExtension: "wav", subdirectory: "Sounds") ?? developmentURL(for: resourceName),
              let audio = NSSound(contentsOf: url, byReference: false) else {
            return
        }
        activeSound = audio
        audio.play()
    }

    private func developmentURL(for resourceName: String) -> URL? {
        let url = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
            .appendingPathComponent("Assets/Sounds/\(resourceName).wav")
        return FileManager.default.fileExists(atPath: url.path) ? url : nil
    }
}
