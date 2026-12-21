#if canImport(SwiftUI)
import RadarBridge
import SwiftUI

public struct RootView: View {
    @EnvironmentObject private var store: RadarStore
    @State private var showingSettings = false

    public init() {}

    public var body: some View {
        TabView {
            OverviewView()
                .tabItem { Label("Overview", systemImage: "gauge.with.dots.needle.33percent") }
            OpportunitiesView()
                .tabItem { Label("Jobs", systemImage: "briefcase") }
            MatchesView()
                .tabItem { Label("Matches", systemImage: "target") }
            ProposalsView()
                .tabItem { Label("Proposals", systemImage: "doc.text") }
            SubmissionsView()
                .tabItem { Label("Outbox", systemImage: "tray.and.arrow.up") }
        }
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button { showingSettings = true } label: {
                    Image(systemName: "gearshape")
                }
                .accessibilityLabel("Settings")
            }
        }
        .sheet(isPresented: $showingSettings) {
            SettingsView()
        }
        .task { store.send(.appStarted) }
    }
}

/// Shared loading / empty / error presentation for list screens.
struct LoadStateView: View {
    let state: LoadState
    let isEmpty: Bool
    let emptyTitle: String
    let emptyMessage: String

    var body: some View {
        switch state {
        case .idle, .loading:
            ProgressView()
        case .failed(let message):
            ContentUnavailableView("Could not load", systemImage: "wifi.exclamationmark", description: Text(message))
        case .loaded:
            if isEmpty {
                ContentUnavailableView(emptyTitle, systemImage: "tray", description: Text(emptyMessage))
            }
        }
    }
}
#endif
