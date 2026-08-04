import Combine
import Foundation

enum ActivityEventKind: String, Codable {
    case key
    case primaryClick
    case secondaryClick
    case otherClick
    case scrollUp
    case scrollDown
    case unlockAccepted
    case lockStopped
}

struct ActivityEntry: Codable, Identifiable {
    let id: UUID
    let date: Date
    let kind: ActivityEventKind
    let detail: String?

    init(kind: ActivityEventKind, detail: String? = nil, date: Date = .now) {
        id = UUID()
        self.date = date
        self.kind = kind
        self.detail = detail
    }
}

struct ActivitySession: Codable, Identifiable {
    let id: UUID
    let startedAt: Date
    var endedAt: Date?
    var entries: [ActivityEntry]

    init(startedAt: Date = .now) {
        id = UUID()
        self.startedAt = startedAt
        entries = []
    }
}

struct ActivityEntryGroup: Identifiable {
    let id: UUID
    let date: Date
    let kind: ActivityEventKind
    let detail: String?
    var count: Int
}

extension ActivitySession {
    var groupedEntries: [ActivityEntryGroup] {
        entries.reduce(into: []) { groups, entry in
            if let lastIndex = groups.indices.last,
               groups[lastIndex].kind == entry.kind,
               groups[lastIndex].detail == entry.detail {
                groups[lastIndex].count += 1
            } else {
                groups.append(ActivityEntryGroup(
                    id: entry.id,
                    date: entry.date,
                    kind: entry.kind,
                    detail: entry.detail,
                    count: 1
                ))
            }
        }
    }
}

@MainActor
final class ActivityStore: ObservableObject {
    @Published private(set) var sessions: [ActivitySession] = []

    private var activeSession: ActivitySession?
    private let fileURL: URL

    init(fileManager: FileManager = .default) {
        let directory = fileManager.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent(AppBranding.displayName, isDirectory: true)
        fileURL = directory.appendingPathComponent("activity.json")
        load()
    }

    func beginSession() {
        activeSession = ActivitySession()
    }

    func record(kind: ActivityEventKind, detail: String? = nil) {
        guard activeSession != nil else { return }
        activeSession?.entries.append(ActivityEntry(kind: kind, detail: detail))
    }

    func removeRecentKeyEntries(count: Int) {
        guard count > 0, var session = activeSession else { return }
        var remaining = count
        var index = session.entries.count - 1
        while index >= 0, remaining > 0 {
            if session.entries[index].kind == .key {
                session.entries.remove(at: index)
                remaining -= 1
            }
            index -= 1
        }
        activeSession = session
    }

    func finishSession(with outcome: ActivityEventKind) {
        guard var session = activeSession else { return }
        session.entries.append(ActivityEntry(kind: outcome))
        session.endedAt = .now
        sessions.insert(session, at: 0)
        activeSession = nil
        save()
    }

    func clear() {
        sessions = []
        do {
            try FileManager.default.removeItem(at: fileURL)
        } catch {
            save()
        }
    }

    private func load() {
        guard let data = try? Data(contentsOf: fileURL),
              let savedSessions = try? JSONDecoder().decode([ActivitySession].self, from: data) else {
            return
        }
        sessions = savedSessions
    }

    private func save() {
        guard let data = try? JSONEncoder().encode(sessions) else { return }
        do {
            try FileManager.default.createDirectory(
                at: fileURL.deletingLastPathComponent(),
                withIntermediateDirectories: true
            )
            try data.write(to: fileURL, options: .atomic)
        } catch {
            return
        }
    }
}
