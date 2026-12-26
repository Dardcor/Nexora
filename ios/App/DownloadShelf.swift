import Combine
import Foundation
import WebKit

@MainActor
final class DownloadShelf: NSObject, ObservableObject, WKDownloadDelegate {
    struct Offer {
        let name: String
        let host: String
        let destination: (URL?) -> Void
    }

    @Published private(set) var offers: [Offer] = []
    var offer: Offer? { offers.first }
    @Published private(set) var files: [URL] = []
    @Published private(set) var status: String?
    private var active: [ObjectIdentifier: WKDownload] = [:]
    private var paths: [ObjectIdentifier: (partial: URL, final: URL)] = [:]

    func recover() {
        guard let directory = try? folder(),
              let entries = try? FileManager.default.contentsOfDirectory(at: directory, includingPropertiesForKeys: nil)
        else { return }
        for entry in entries where entry.lastPathComponent.hasPrefix(".partial-") {
            try? FileManager.default.removeItem(at: entry)
        }
    }

    func track(_ download: WKDownload) {
        active[ObjectIdentifier(download)] = download
        download.delegate = self
    }

    private func folder() throws -> URL {
        let fm = FileManager.default
        var directory = try fm.url(for: .applicationSupportDirectory, in: .userDomainMask,
                                   appropriateFor: nil, create: true)
            .appendingPathComponent("Nexora", isDirectory: true)
            .appendingPathComponent("Downloads", isDirectory: true)
        try fm.createDirectory(at: directory, withIntermediateDirectories: true)
        var values = URLResourceValues()
        values.isExcludedFromBackup = true
        try directory.setResourceValues(values)
        return directory
    }

    func refresh() {
        do {
            files = try FileManager.default.contentsOfDirectory(at: folder(),
                                                               includingPropertiesForKeys: [.isRegularFileKey],
                                                               options: [.skipsHiddenFiles])
                .filter { (try? $0.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile) == true }
                .sorted { $0.lastPathComponent.localizedStandardCompare($1.lastPathComponent) == .orderedAscending }
        } catch {
            status = "Folder unduhan tidak dapat dibuka."
        }
    }

    func answer(_ accepted: Bool) {
        guard !offers.isEmpty else { return }
        let current = offers.removeFirst()
        guard accepted else {
            current.destination(nil)
            return
        }
        do {
            let target = try folder().appendingPathComponent(current.name, isDirectory: false)
            current.destination(target)
        } catch {
            current.destination(nil)
            status = "Unduhan tidak dapat disimpan."
        }
    }

    func download(_ download: WKDownload, decideDestinationUsing response: URLResponse,
                  suggestedFilename: String, completionHandler: @escaping (URL?) -> Void) {
        let key = ObjectIdentifier(download)
        guard let host = response.url?.host else {
            active.removeValue(forKey: key)
            completionHandler(nil)
            return
        }
        let unsafe = CharacterSet.controlCharacters.union(CharacterSet(charactersIn: "/\\:"))
        let trimmed = suggestedFilename.components(separatedBy: unsafe).joined(separator: "_")
            .trimmingCharacters(in: CharacterSet.whitespacesAndNewlines.union(CharacterSet(charactersIn: ".")))
        let name = trimmed.isEmpty ? "unduhan" : String(trimmed.prefix(100))
        offers.append(Offer(name: name, host: host) { [weak self] target in
            guard let self, let target else {
                self?.active.removeValue(forKey: key)
                completionHandler(nil)
                return
            }
            let directory = target.deletingLastPathComponent()
            let partial = directory.appendingPathComponent(".partial-" + UUID().uuidString)
            self.paths[key] = (partial, target)
            self.status = "Mengunduh \(name)…"
            completionHandler(partial)
        })
    }

    func downloadDidFinish(_ download: WKDownload) {
        let key = ObjectIdentifier(download)
        active.removeValue(forKey: key)
        guard let record = paths.removeValue(forKey: key) else { return }
        do {
            let fm = FileManager.default
            let target: URL
            if fm.fileExists(atPath: record.final.path) {
                let directory = record.final.deletingLastPathComponent()
                let prefix = String(UUID().uuidString.prefix(8))
                target = directory.appendingPathComponent(prefix + "-" + record.final.lastPathComponent)
            } else {
                target = record.final
            }
            try fm.moveItem(at: record.partial, to: target)
            status = "Unduhan selesai."
            refresh()
        } catch {
            try? FileManager.default.removeItem(at: record.partial)
            status = "Berkas unduhan tidak dapat disimpan."
        }
    }

    func download(_ download: WKDownload, didFailWithError error: Error, resumeData: Data?) {
        let key = ObjectIdentifier(download)
        active.removeValue(forKey: key)
        if let record = paths.removeValue(forKey: key) {
            try? FileManager.default.removeItem(at: record.partial)
        }
        if (error as NSError).code != NSURLErrorCancelled {
            status = "Unduhan gagal. Coba kembali dari halaman sumber."
        }
    }
}
