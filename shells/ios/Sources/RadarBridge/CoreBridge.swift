import Foundation

/// Events the shell forwards to the core. Mirrors the Crux Event enum;
/// replaced by generated types when crates/radar-ffi lands.
public enum CoreEvent: Equatable, Sendable {
    case appStarted
    case refreshOverview
    case refreshOpportunities
    case refreshMatches
    case refreshProposals
    case refreshSubmissions
    case approveProposal(id: String)
    case rejectProposal(id: String)
    case queueSubmission(opportunityId: String)
    case cancelSubmission(id: String)
    case saveSettings(serverURL: String)
    /// Shell saved/deleted the Keychain token; re-read presence only,
    /// never triggers a data refresh.
    case tokenChanged
    case httpResponse(id: String, status: Int, body: Data)
    case httpFailed(id: String, message: String)
}

/// An HTTP request the core asks the shell to perform (Crux effect).
/// The shell executes it verbatim and reports back via CoreEvent;
/// it never decides URLs, payloads, or retry policy.
public struct HttpEffect: Equatable, Sendable {
    public let id: String
    public let method: String
    public let url: String
    public let headers: [String: String]
    public let body: Data?
    public init(id: String, method: String, url: String, headers: [String: String], body: Data?) {
        self.id = id; self.method = method; self.url = url
        self.headers = headers; self.body = body
    }
}

/// Boundary between the SwiftUI shell and the Rust core.
///
/// The real implementation wraps the generated Crux/uniffi bindings from
/// crates/radar-ffi (public API only). Until core lands that skeleton,
/// StubCoreBridge stands in so the shell builds and renders.
public protocol RadarCoreBridge: AnyObject {
    var viewModel: AppViewModel { get }
    /// Called on the main queue whenever viewModel changes.
    var onChange: (() -> Void)? { get set }
    func send(_ event: CoreEvent)
}

/// Placeholder core: keeps settings, marks lists loading-then-empty,
/// and performs no network or business decisions. Delete once the
/// generated bindings are wired in (see README, Switching to radar-ffi).
public final class StubCoreBridge: RadarCoreBridge {
    public private(set) var viewModel: AppViewModel
    public var onChange: (() -> Void)?
    private let tokenStore: TokenStore

    public init(tokenStore: TokenStore, serverURL: String = "http://127.0.0.1:8000") {
        self.tokenStore = tokenStore
        self.viewModel = AppViewModel(
            settings: SettingsViewModel(serverURL: serverURL, hasToken: tokenStore.loadToken() != nil))
    }

    public func send(_ event: CoreEvent) {
        switch event {
        case .appStarted:
            // Stub has no data to fetch; mark every tab loaded so none
            // sits in the idle/loading spinner until pull-to-refresh.
            viewModel.overview.state = .loaded
            viewModel.opportunitiesState = .loaded
            viewModel.matchesState = .loaded
            viewModel.proposalsState = .loaded
            viewModel.submissionsState = .loaded
        case .refreshOverview:
            viewModel.overview.state = .loaded
        case .refreshOpportunities:
            viewModel.opportunitiesState = .loaded
        case .refreshMatches:
            viewModel.matchesState = .loaded
        case .refreshProposals:
            viewModel.proposalsState = .loaded
        case .refreshSubmissions:
            viewModel.submissionsState = .loaded
        case .saveSettings(let url):
            if let normalized = Self.normalizedServerURL(url) {
                viewModel.settings.serverURL = normalized
            } // blank/invalid input keeps the previous URL
        case .tokenChanged:
            break // hasToken re-read below; no tab state changes
        case .approveProposal, .rejectProposal, .queueSubmission,
             .cancelSubmission, .httpResponse, .httpFailed:
            break // core owns these transitions; stub has no state to change
        }
        viewModel.settings.hasToken = tokenStore.loadToken() != nil
        onChange?()
    }

    /// Trimmed http(s) URL with a host and no trailing slash, or nil.
    static func normalizedServerURL(_ raw: String) -> String? {
        var value = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        while value.hasSuffix("/") { value.removeLast() }
        guard let parts = URLComponents(string: value),
              let scheme = parts.scheme?.lowercased(),
              scheme == "http" || scheme == "https",
              parts.host != nil,
              parts.user == nil, parts.password == nil,
              parts.query == nil, parts.fragment == nil else { return nil }
        return value
    }
}
