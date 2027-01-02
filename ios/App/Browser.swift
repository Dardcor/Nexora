import Foundation
import SwiftUI
import WebKit

struct SavedPage: Decodable, Identifiable {
    let url: String
    let title: String
    private(set) var id = UUID()
    private enum CodingKeys: String, CodingKey { case url, title }
}

private struct SavedTab: Codable {
    let id: UUID
    let url: String
    let title: String
    let active: Bool
}

private struct Reply: Decodable {
    let engine: String?
    let items: [SavedPage]?
    let url: String?
    let tabs: [SavedTab]?
}

private enum LocalStore {
    enum Failure: Error { case rejected }

    static func open() throws -> Reply {
        let files = FileManager.default
        var directory = try files.url(for: .applicationSupportDirectory, in: .userDomainMask,
                                      appropriateFor: nil, create: true)
            .appendingPathComponent("Nexora", isDirectory: true)
        try files.createDirectory(at: directory, withIntermediateDirectories: true)
        var values = URLResourceValues()
        values.isExcludedFromBackup = true
        try directory.setResourceValues(values)
        return try call(["op": "open", "directory": directory.path])
    }

    static func call(_ request: [String: Any]) throws -> Reply {
        let data = try JSONSerialization.data(withJSONObject: request)
        return try String(decoding: data, as: UTF8.self).withCString { ptr in
            guard let result = nexora_ios_request(ptr) else { throw Failure.rejected }
            defer { nexora_ios_release(result) }
            let json = String(cString: result)
            return try JSONDecoder().decode(Reply.self, from: Data(json.utf8))
        }
    }
}

@MainActor
final class BrowserTab: NSObject, ObservableObject, WKNavigationDelegate, WKUIDelegate {
    let id: UUID
    let isPrivate: Bool
    var onVisit: ((BrowserTab) -> Void)?
    var onDownload: ((WKDownload) -> Void)?
    var onOpenPopup: ((WKWebView, Bool) -> Void)?
    var onClosePopup: ((BrowserTab) -> Void)?
    @Published var address: String
    @Published var title: String
    @Published var loading = false
    @Published var started = false
    @Published var error: String?
    @Published var canGoBack = false
    @Published var canGoForward = false

    let web: WKWebView

    init(store: WKWebsiteDataStore, privateMode: Bool, id: UUID = UUID(), address: String = "", title: String = "", webView: WKWebView? = nil) {
        self.id = id
        self.address = address
        self.title = title
        self.isPrivate = privateMode
        if let webView {
            self.web = webView
        } else {
            let config = WKWebViewConfiguration()
            config.websiteDataStore = store
            self.web = WKWebView(frame: .zero, configuration: config)
        }
        self.started = webView != nil
        super.init()
        self.web.navigationDelegate = self
        self.web.uiDelegate = self
        self.web.allowsBackForwardNavigationGestures = true
        self.web.isFindInteractionEnabled = true
    }

    private func allowed(_ url: URL) -> Bool {
        guard let scheme = url.scheme?.lowercased() else { return false }
        return ["http", "https"].contains(scheme) && url.host != nil && url.user == nil && url.password == nil
    }

    func load(_ target: String) {
        guard let url = URL(string: target), allowed(url) else {
            error = "Alamat tidak didukung."
            return
        }
        started = true
        error = nil
        web.load(URLRequest(url: url))
    }

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                 decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        guard let url = action.request.url, allowed(url) else {
            if action.targetFrame == nil, action.request.url?.absoluteString == "about:blank" {
                decisionHandler(.allow)
            } else {
                decisionHandler(.cancel)
            }
            return
        }
        if action.shouldPerformDownload {
            decisionHandler(.download)
            return
        }
        if action.targetFrame == nil {
            decisionHandler(.allow)
            return
        }
        decisionHandler(.allow)
    }

    func webView(_ webView: WKWebView, createWebViewWith configuration: WKWebViewConfiguration,
                 for navigationAction: WKNavigationAction, windowFeatures: WKWindowFeatures) -> WKWebView? {
        guard navigationAction.targetFrame == nil,
              let url = navigationAction.request.url,
              url.absoluteString == "about:blank" || allowed(url) else { return nil }
        let popup = WKWebView(frame: .zero, configuration: configuration)
        onOpenPopup?(popup, isPrivate)
        return popup
    }

    func webViewDidClose(_ webView: WKWebView) {
        if webView === self.web { onClosePopup?(self) }
    }

    func webView(_ webView: WKWebView, decidePolicyFor response: WKNavigationResponse,
                 decisionHandler: @escaping (WKNavigationResponsePolicy) -> Void) {
        guard let url = response.response.url, allowed(url) else {
            decisionHandler(.cancel)
            return
        }
        let disposition = (response.response as? HTTPURLResponse)?
            .value(forHTTPHeaderField: "Content-Disposition")?
            .split(separator: ";", maxSplits: 1).first?
            .trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let isDownload = !response.canShowMIMEType || disposition == "attachment"
        decisionHandler(isDownload ? .download : .allow)
    }

    func webView(_ webView: WKWebView, navigationAction: WKNavigationAction, didBecome download: WKDownload) {
        loading = false
        onDownload?(download)
    }

    func webView(_ webView: WKWebView, navigationResponse: WKNavigationResponse, didBecome download: WKDownload) {
        loading = false
        onDownload?(download)
    }

    func webView(_ webView: WKWebView, didStartProvisionalNavigation navigation: WKNavigation!) {
        loading = true
        error = nil
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        loading = false
        canGoBack = webView.canGoBack
        canGoForward = webView.canGoForward
        guard let url = webView.url, allowed(url) else { return }
        address = url.absoluteString
        title = webView.title ?? address
        if !isPrivate { onVisit?(self) }
    }

    private func failed(_ failure: Error) {
        loading = false
        guard (failure as NSError).code != NSURLErrorCancelled else { return }
        error = failure.localizedDescription
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        failed(error)
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        failed(error)
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        loading = false
        error = "Halaman berhenti. Muat ulang untuk melanjutkan."
    }
}

@MainActor
final class Browser: ObservableObject {
    private let regular = WKWebsiteDataStore.default()
    private var ephemeral = WKWebsiteDataStore.nonPersistent()
    let downloads = DownloadShelf()
    @Published var tabs: [BrowserTab] = []
    @Published var active: BrowserTab
    @Published var bookmarks: [SavedPage] = []
    @Published var history: [SavedPage] = []
    @Published var engine = "google"
    @Published var alert: String?
    @Published var clearingSites = false
    private var ready = false

    init() {
        active = BrowserTab(store: regular, privateMode: false)
        tabs = [active]
        do {
            let reply = try LocalStore.open()
            engine = reply.engine ?? engine
            if let saved = reply.tabs, !saved.isEmpty {
                tabs = saved.map { BrowserTab(store: regular, privateMode: false, id: $0.id,
                                               address: $0.url, title: $0.title) }
                active = tabs[saved.firstIndex(where: { $0.active }) ?? 0]
            }
            ready = true
            bookmarks = try LocalStore.call(["op": "bookmarks"]).items ?? []
        } catch {
            alert = "Penyimpanan lokal tidak tersedia. Tutup dan buka kembali Nexora."
        }
        tabs.forEach { observe($0) }
        if !active.address.isEmpty { active.load(active.address) }
        downloads.recover()
    }

    private func observe(_ tab: BrowserTab) {
        tab.onDownload = { [weak self] download in
            self?.downloads.track(download)
        }
        tab.onVisit = { [weak self] visited in
            guard let self, self.tabs.contains(where: { $0 === visited }) else { return }
            _ = self.request(["op": "visit", "url": visited.address, "title": visited.title])
            self.save()
        }
        tab.onOpenPopup = { [weak self] webView, privateMode in
            guard let self else { return }
            let created = BrowserTab(store: privateMode ? self.ephemeral : self.regular,
                                     privateMode: privateMode, webView: webView)
            self.observe(created)
            created.onClosePopup = { [weak self] popup in self?.close(popup) }
            self.tabs.append(created)
            self.select(created)
        }
    }

    private func request(_ payload: [String: Any]) -> Reply? {
        do {
            guard ready else { throw LocalStore.Failure.rejected }
            return try LocalStore.call(payload)
        } catch {
            alert = (payload["op"] as? String == "resolve" && ready)
                ? "Periksa alamat atau kata pencarian."
                : "Nexora tidak dapat membaca atau menyimpan data lokal."
            return nil
        }
    }

    private func save() {
        let records: [[String: Any]] = tabs.filter { !$0.isPrivate }.map { tab in
            ["id": tab.id.uuidString, "url": tab.address, "title": tab.title, "active": tab === active]
        }
        _ = request(["op": "save_tabs", "tabs": records])
    }

    func add(privateMode: Bool) {
        let tab = BrowserTab(store: privateMode ? ephemeral : regular, privateMode: privateMode)
        observe(tab)
        tabs.append(tab)
        select(tab)
    }

    func select(_ tab: BrowserTab) {
        active = tab
        if !tab.started && !tab.address.isEmpty { tab.load(tab.address) }
        if !active.isPrivate { save() }
    }

    func close(_ tab: BrowserTab) {
        guard let index = tabs.firstIndex(where: { $0 === tab }) else { return }
        tab.onVisit = nil
        tab.onDownload = nil
        tab.onOpenPopup = nil
        tab.onClosePopup = nil
        if tab.started { tab.web.stopLoading() }
        tabs.remove(at: index)
        if tab.isPrivate && !tabs.contains(where: { $0.isPrivate }) {
            ephemeral = WKWebsiteDataStore.nonPersistent()
        }
        if tabs.isEmpty { add(privateMode: false) }
        else if active === tab { active = tabs[min(index, tabs.count - 1)] }
        if !tab.isPrivate { save() }
    }

    func submit(_ input: String) {
        if let url = request(["op": "resolve", "input": input])?.url { active.load(url) }
    }

    func setEngine(_ name: String) {
        if let chosen = request(["op": "engine", "name": name])?.engine { engine = chosen }
    }

    func toggleBookmark(_ page: SavedPage) {
        if let items = request(["op": "toggle", "title": page.title, "url": page.url])?.items {
            bookmarks = items
        }
    }

    func loadHistory() {
        history = request(["op": "history"])?.items ?? []
    }

    func clearHistory(hours: Int) {
        if request(["op": "clear_history", "hours": hours]) != nil { loadHistory() }
    }

    func clearSiteData(privateMode: Bool) {
        guard !clearingSites else { return }
        clearingSites = true
        for tab in tabs where tab.isPrivate == privateMode && tab.started {
            tab.web.stopLoading()
        }
        let store = privateMode ? ephemeral : regular
        store.removeData(ofTypes: WKWebsiteDataStore.allWebsiteDataTypes(),
                         modifiedSince: Date(timeIntervalSince1970: 0)) { [weak self] in
            Task { @MainActor in
                guard let self else { return }
                let selected = self.active.id
                if privateMode { self.ephemeral = WKWebsiteDataStore.nonPersistent() }
                let replacementStore = privateMode ? self.ephemeral : self.regular
                self.tabs = self.tabs.map { tab in
                    guard tab.isPrivate == privateMode else { return tab }
                    let replacement = BrowserTab(store: replacementStore, privateMode: privateMode,
                                                 id: tab.id, address: tab.address, title: tab.title)
                    self.observe(replacement)
                    return replacement
                }
                if let active = self.tabs.first(where: { $0.id == selected }) {
                    self.active = active
                }
                self.clearingSites = false
                self.alert = "Data situs telah dibersihkan. Buka kembali halaman untuk melanjutkan."
            }
        }
    }
}
