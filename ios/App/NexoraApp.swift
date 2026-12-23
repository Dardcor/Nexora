import Foundation
import SwiftUI
import UIKit
import WebKit

@main
struct NexoraApp: App {
    @StateObject private var browser = Browser()

    var body: some Scene {
        WindowGroup {
            BrowserView(tab: browser.active, downloads: browser.downloads)
                .id(browser.active.id)
                .environmentObject(browser)
                .alert("Nexora", isPresented: Binding(
                    get: { browser.alert != nil },
                    set: { if !$0 { browser.alert = nil } }
                )) { Button("Tutup", role: .cancel) {} }
                message: { Text(browser.alert ?? "") }
        }
    }
}

private struct WebPage: UIViewRepresentable {
    let view: WKWebView
    func makeUIView(context: Context) -> WKWebView { view }
    func updateUIView(_ uiView: WKWebView, context: Context) {}
}

private enum Panel: String, Identifiable {
    case tabs = "Tab"
    case history = "Riwayat"
    case bookmarks = "Bookmark"
    case downloads = "Unduhan"
    var id: String { rawValue }
}

private struct BrowserView: View {
    @EnvironmentObject private var browser: Browser
    @ObservedObject var tab: BrowserTab
    @ObservedObject var downloads: DownloadShelf
    @State private var panel: Panel?
    @State private var confirmClearSites = false
    @State private var input = ""
    @FocusState private var editing: Bool
    @Environment(\.horizontalSizeClass) private var width

    private func toolbarLabel(_ name: String, icon: String) -> some View {
        Label(name, systemImage: icon)
            .labelStyle(.iconOnly)
            .frame(minWidth: 44, minHeight: 44)
            .contentShape(Rectangle())
    }

    var body: some View {
        VStack(spacing: 0) {
            if width == .regular {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack {
                        ForEach(browser.tabs, id: \.id) { item in
                            Button {
                                browser.select(item)
                            } label: {
                                Label(item.title.isEmpty ? "Tab baru" : item.title,
                                      systemImage: item.isPrivate ? "eye.slash" : "globe")
                                    .lineLimit(1).frame(maxWidth: 200).padding(10)
                                    .background(item === tab ? Color.accentColor.opacity(0.15) : .clear,
                                                in: RoundedRectangle(cornerRadius: 10))
                            }
                        }
                    }.padding(.horizontal)
                }
            }
            HStack {
                Image(systemName: tab.isPrivate ? "eye.slash.fill" : "globe")
                    .accessibilityLabel(tab.isPrivate ? "Tab privat" : "Alamat")
                TextField("Cari atau ketik alamat", text: $input)
                    .focused($editing)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .keyboardType(.webSearch)
                    .submitLabel(.go)
                    .onSubmit { editing = false; browser.submit(input) }
                if editing {
                    Button("Batal") { editing = false; input = tab.address }
                } else if !tab.address.isEmpty {
                    Button {
                        browser.toggleBookmark(SavedPage(url: tab.address, title: tab.title))
                    } label: {
                        Image(systemName: browser.bookmarks.contains(where: { $0.url == tab.address }) ? "star.fill" : "star")
                    }.accessibilityLabel("Ubah bookmark")
                        .disabled(tab.isPrivate)
                }
            }
            .padding(.horizontal, 14).frame(minHeight: 46)
            .background(.quaternary, in: Capsule())
            .padding(.horizontal).padding(.vertical, 6)

            if tab.loading { ProgressView().progressViewStyle(.linear) }
            if let error = tab.error {
                Text(error).font(.footnote).foregroundStyle(.red).padding(.horizontal)
            }

            if tab.started {
                WebPage(view: tab.web)
            } else {
                VStack(spacing: 16) {
                    Image(systemName: tab.isPrivate ? "eye.slash" : "globe")
                        .font(.system(size: 48)).foregroundStyle(.tint)
                    Text(tab.isPrivate ? "Tab privat" : "Nexora").font(.largeTitle.bold())
                    if !tab.address.isEmpty {
                        Text(tab.title).lineLimit(2)
                        Button("Lanjutkan halaman") { tab.load(tab.address) }
                            .buttonStyle(.borderedProminent)
                    } else {
                        Text(tab.isPrivate
                             ? "Riwayat tab ini tidak disimpan. Tutup semua tab privat untuk mengakhiri sesi."
                             : "Masukkan alamat atau kata pencarian di atas.")
                            .foregroundStyle(.secondary)
                    }
                }
                .padding().multilineTextAlignment(.center)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            Divider()
            HStack(spacing: 0) {
                Button { tab.web.goBack() } label: { toolbarLabel("Kembali", icon: "chevron.left") }
                    .disabled(!tab.canGoBack)
                    .frame(maxWidth: .infinity)
                Button { tab.web.goForward() } label: { toolbarLabel("Maju", icon: "chevron.right") }
                    .disabled(!tab.canGoForward)
                    .frame(maxWidth: .infinity)
                Button {
                    if tab.loading { tab.web.stopLoading(); tab.loading = false }
                    else { tab.web.reload() }
                } label: { toolbarLabel(tab.loading ? "Hentikan" : "Muat ulang", icon: tab.loading ? "xmark" : "arrow.clockwise") }
                    .disabled(!tab.started)
                    .frame(maxWidth: .infinity)
                Button { browser.add(privateMode: tab.isPrivate) } label: { toolbarLabel("Tab baru", icon: "plus") }
                    .frame(maxWidth: .infinity)
                Button { panel = .tabs } label: {
                    Text("\(browser.tabs.count)").font(.system(size: 15, weight: .semibold))
                        .padding(5).overlay(RoundedRectangle(cornerRadius: 6).stroke())
                        .frame(minWidth: 44, minHeight: 44).contentShape(Rectangle())
                }
                .accessibilityLabel("Daftar tab")
                .accessibilityValue("\(browser.tabs.count)")
                .frame(maxWidth: .infinity)
                Menu {
                    Button("Tab baru", systemImage: "plus") { browser.add(privateMode: false) }
                    Button("Tab privat", systemImage: "eye.slash") { browser.add(privateMode: true) }
                    Button("Cari di halaman", systemImage: "magnifyingglass") {
                        tab.web.findInteraction?.presentFindNavigator(showingReplace: false)
                    }.disabled(!tab.started)
                    if let url = URL(string: tab.address), ["http", "https"].contains(url.scheme?.lowercased() ?? "") {
                        ShareLink(item: url) { Label("Bagikan tautan", systemImage: "square.and.arrow.up") }
                    }
                    Button("Bookmark", systemImage: "star") { panel = .bookmarks }
                    Button("Riwayat", systemImage: "clock") { browser.loadHistory(); panel = .history }
                    Button("Unduhan", systemImage: "arrow.down.to.line") {
                        downloads.refresh()
                        panel = .downloads
                    }
                    if let releases = URL(string: "https://github.com/Dardcor/Nexora/releases") {
                        Link(destination: releases) { Label("Rilis Nexora", systemImage: "arrow.up.right.square") }
                    }
                    Picker("Mesin pencari", selection: Binding(get: { browser.engine }, set: browser.setEngine)) {
                        Text("Google").tag("google")
                        Text("DuckDuckGo").tag("duckduckgo")
                        Text("Bing").tag("bing")
                        Text("Brave").tag("brave")
                    }
                    Button("Hapus data situs", systemImage: "trash", role: .destructive) {
                        confirmClearSites = true
                    }
                    Button("Tutup tab", systemImage: "xmark", role: .destructive) { browser.close(tab) }
                } label: { toolbarLabel("Menu", icon: "ellipsis") }
                .frame(maxWidth: .infinity)
                .confirmationDialog("Hapus data situs?", isPresented: $confirmClearSites, titleVisibility: .visible) {
                    Button("Hapus data", role: .destructive) { browser.clearSiteData(privateMode: tab.isPrivate) }
                } message: {
                    Text(tab.isPrivate
                         ? "Sesi situs privat akan dihapus. Profil biasa tetap utuh."
                         : "Cookie, cache, dan sesi situs pada profil biasa akan dihapus. Bookmark dan riwayat tetap ada.")
                }
            }
            .font(.system(size: 19, weight: .medium))
            .padding(.horizontal, 8).frame(minHeight: 52)
        }
        .disabled(browser.clearingSites)
        .onAppear { input = tab.address }
        .onChange(of: tab.address) { _, value in if !editing { input = value } }
        .sheet(item: $panel) { selected in
            if selected == .downloads { DownloadsView(downloads: downloads) }
            else { LibraryView(panel: selected) }
        }
        .confirmationDialog("Simpan unduhan?", isPresented: Binding(
            get: { downloads.offer != nil },
            set: { if !$0 { downloads.answer(false) } }
        ), titleVisibility: .visible, presenting: downloads.offer) { _ in
            Button("Simpan") { downloads.answer(true) }
            Button("Batal", role: .cancel) { downloads.answer(false) }
        } message: { offer in
            Text("\(offer.name) dari \(offer.host)")
        }
    }
}

private struct DownloadsView: View {
    @Environment(\.dismiss) private var dismiss
    @ObservedObject var downloads: DownloadShelf

    var body: some View {
        NavigationStack {
            List {
                if let status = downloads.status {
                    Text(status).foregroundStyle(.secondary)
                }
                if downloads.files.isEmpty {
                    ContentUnavailableView("Belum ada unduhan", systemImage: "arrow.down.to.line")
                }
                ForEach(downloads.files, id: \.self) { file in
                    ShareLink(item: file) {
                        Label(file.lastPathComponent, systemImage: "doc")
                    }
                }
            }
            .navigationTitle("Unduhan")
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Selesai") { dismiss() }
                }
            }
        }
    }
}

private struct LibraryView: View {
    @Environment(\.dismiss) private var dismiss
    @EnvironmentObject private var browser: Browser
    @State private var confirmClear = false
    let panel: Panel

    var body: some View {
        NavigationStack {
            Group {
                if panel == .tabs {
                    List {
                        ForEach(browser.tabs, id: \.id) { tab in
                            HStack {
                                Button {
                                    dismiss()
                                    browser.select(tab)
                                } label: {
                                    Label(tab.title.isEmpty ? "Tab baru" : tab.title,
                                          systemImage: tab.isPrivate ? "eye.slash" : "globe").lineLimit(2)
                                }
                                Spacer()
                                Button {
                                    browser.close(tab)
                                } label: { Label("Tutup tab", systemImage: "xmark").labelStyle(.iconOnly) }
                            }.buttonStyle(.borderless)
                        }
                    }
                } else {
                    let items = panel == .history ? browser.history : browser.bookmarks
                    if items.isEmpty {
                        ContentUnavailableView("Belum ada entri", systemImage: panel == .history ? "clock" : "star")
                    } else {
                        List(items) { item in
                            Button {
                                dismiss()
                                browser.active.load(item.url)
                            } label: {
                                VStack(alignment: .leading) {
                                    Text(item.title).lineLimit(1)
                                    Text(item.url).font(.caption).foregroundStyle(.secondary).lineLimit(1)
                                }
                            }
                            .swipeActions {
                                if panel == .bookmarks {
                                    Button("Hapus", role: .destructive) { browser.toggleBookmark(item) }
                                }
                            }
                        }
                    }
                }
            }
            .navigationTitle(panel.rawValue)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Selesai") { dismiss() } }
                if panel == .history && !browser.history.isEmpty {
                    ToolbarItem(placement: .cancellationAction) {
                        Button("Hapus") { confirmClear = true }
                            .confirmationDialog("Hapus riwayat?", isPresented: $confirmClear) {
                                Button("Satu jam terakhir", role: .destructive) { browser.clearHistory(hours: 1) }
                                Button("Semua waktu", role: .destructive) { browser.clearHistory(hours: 0) }
                            }
                    }
                }
            }
        }
    }
}
